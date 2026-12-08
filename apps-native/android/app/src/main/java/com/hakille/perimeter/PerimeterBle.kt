package com.hakille.perimeter

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothManager
import android.bluetooth.le.AdvertiseCallback
import android.bluetooth.le.AdvertiseData
import android.bluetooth.le.AdvertiseSettings
import android.bluetooth.le.BluetoothLeAdvertiser
import android.bluetooth.le.BluetoothLeScanner
import android.bluetooth.le.ScanCallback
import android.bluetooth.le.ScanFilter
import android.bluetooth.le.ScanResult
import android.bluetooth.le.ScanSettings
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.os.ParcelUuid
import androidx.core.content.ContextCompat
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.UUID

/**
 * PERIMETER-2 — diffusion BLE et cadrage GATT sur Android (SPEC-V2.md §2, SPEC-GATT.md).
 *
 * État : **câblage protocole v0.6.0, NON TESTÉ sur un vrai téléphone Android.**
 * Ce fichier vise Android Studio (minSdk 26, targetSdk 35) mais n'a jamais
 * tourné sur matériel physique : la radio, les permissions d'exécution Android 12+
 * (`BLUETOOTH_ADVERTISE` / `BLUETOOTH_SCAN` / `BLUETOOTH_CONNECT`), la portée et
 * la lecture GATT restent à valider sur deux téléphones réels
 * (voir `docs/guides/TEST-PHONE.md`).
 *
 * BUDGET 31 OCTETS (BLE legacy) :
 * - Paquet primaire `AdvertiseData` : 3 octets de drapeaux BLE (ajoutés par Android)
 *   + 28 octets de `ServiceData` (1 o longueur + 1 o type 0x21 + 16 o UUID 128-bit
 *   + 10 o charge utile PERIMETER-2) = **31 octets exacts**.
 * - `scanResponse` : porte l'UUID de service `...0001` (18 octets), ce qui évite
 *   `ADVERTISE_FAILED_DATA_TOO_LARGE` tout en restant filtrable par les scanners.
 * - `.setConnectable(true)` : requis pour permettre la lecture GATT sans appairage
 *   de la caractéristique signal `...0002` (SPEC-GATT.md §2–3).
 *
 * UUIDs PROVISOIRES (SPEC-V2.md §2.1, SPEC-GATT.md §2.1) : non attribués par le
 * Bluetooth SIG, à valider avant standardisation.
 */
object PerimeterBle {
    /** UUID de service PERIMETER-2 (provisoire). */
    val SERVICE_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000001")
    /** Caractéristique GATT « signal complet » en lecture seule (SPEC-GATT.md §2.1). */
    val GATT_SIGNAL_CHAR_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000002")
    /** Caractéristique GATT « reçu v2 » en lecture seule (SPEC-GATT.md §2.1). */
    val GATT_RECEIPT_CHAR_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000003")

    /** Version de l'annonce BLE (octet 0). Toute autre valeur = ignorée. */
    const val ADVERTISEMENT_VERSION: Byte = 0x02
    /** Taille exacte de la charge utile BLE (SPEC-V2.md §2.2). */
    const val PAYLOAD_LENGTH = 10
    /** Taille maximale d'une charge GATT (2 octets u16 LE + JSON UTF-8). */
    const val GATT_MAX_PAYLOAD_BYTES = 512
    /** Durée maximale d'une session GATT en secondes (SPEC-GATT.md §3). */
    const val GATT_SESSION_TIMEOUT_SECS = 5L
    /** Durée de rotation de l'`ephemeral_id` en secondes (15 minutes). */
    const val EPHEMERAL_ID_ROTATION_SECS = 900L

    /**
     * Construit la charge utile BLE de 10 octets, ordre fixe :
     * `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
     * Identique à `BleAdvertisement::encode` dans `perimeter-core`.
     */
    fun payload(
        noFace: Boolean, noVoice: Boolean, noIdentify: Boolean, noRetain: Boolean,
        expiresAt: UInt, ephemeralId: UInt
    ): ByteArray {
        val flags = (if (noFace) 0x01 else 0) or (if (noVoice) 0x02 else 0) or
            (if (noIdentify) 0x04 else 0) or (if (noRetain) 0x08 else 0)
        return ByteBuffer.allocate(PAYLOAD_LENGTH)
            .order(ByteOrder.LITTLE_ENDIAN)
            .put(ADVERTISEMENT_VERSION)
            .put(flags.toByte())
            .putInt(expiresAt.toInt())
            .putInt(ephemeralId.toInt())
            .array()
    }

    /** Données décodées d'une annonce BLE, ou `null` si invalide. */
    data class Decoded(val flags: Int, val expiresAt: UInt, val ephemeralId: UInt)

    /** Décode une charge utile BLE de 10 octets. `null` si : taille ≠ 10,
     *  version ≠ 0x02, ou bit réservé (4–7) à 1. */
    fun decode(bytes: ByteArray): Decoded? {
        if (bytes.size != PAYLOAD_LENGTH) return null
        if (bytes[0] != ADVERTISEMENT_VERSION) return null
        if (bytes[1].toInt() and 0xF0 != 0) return null
        val buf = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        buf.get() // version
        val flags = buf.get().toInt() and 0xFF
        val expires = buf.int.toUInt()
        val ephemeral = buf.int.toUInt()
        return Decoded(flags, expires, ephemeral)
    }

    /** `true` si l'annonce est expirée à l'instant `nowUnix` (secondes Unix). */
    fun isExpired(expiresAt: UInt, nowUnix: Long = System.currentTimeMillis() / 1000L): Boolean {
        return nowUnix > expiresAt.toLong()
    }

    /**
     * Encode un JSON (signal ou reçu) au format GATT (SPEC-GATT.md §2.2) :
     * `[0..2]` longueur u16 petit-boutiste + `[2..]` JSON UTF-8, max 512 octets.
     * Retourne `null` si vide ou > `GATT_MAX_PAYLOAD_BYTES`.
     */
    fun encodeGattPayload(json: String): ByteArray? {
        val utf8 = json.toByteArray(Charsets.UTF_8)
        if (utf8.isEmpty() || utf8.size + 2 > GATT_MAX_PAYLOAD_BYTES) return null
        return ByteBuffer.allocate(utf8.size + 2)
            .order(ByteOrder.LITTLE_ENDIAN)
            .putShort(utf8.size.toShort())
            .put(utf8)
            .array()
    }

    /**
     * Décode une charge GATT `[u16 LE len][UTF-8 JSON]`.
     * Rejette les charges < 2 octets, > 512 octets ou tronquées.
     */
    fun decodeGattPayload(bytes: ByteArray): String? {
        if (bytes.size < 2) return null
        val declared = (bytes[0].toInt() and 0xFF) or ((bytes[1].toInt() and 0xFF) shl 8)
        if (declared <= 0 || declared + 2 > GATT_MAX_PAYLOAD_BYTES) return null
        if (bytes.size != declared + 2) return null
        return try {
            String(bytes, 2, declared, Charsets.UTF_8)
        } catch (_: Exception) {
            null
        }
    }
}

/**
 * Émetteur / scanner BLE Android — **NON TESTÉ sur téléphone physique.**
 *
 * TODO (téléphone Android réel requis) :
 * 1. Demander les permissions d'exécution Android 12+ (`BLUETOOTH_ADVERTISE`,
 *    `BLUETOOTH_SCAN`, `BLUETOOTH_CONNECT`) avant d'appeler `startAdvertising`,
 *    avec explication claire en français.
 * 2. Mesurer la portée à 2–3 m (`ADVERTISE_TX_POWER_LOW`, `ADVERTISE_MODE_BALANCED`)
 *    et vérifier qu'aucun `ADVERTISE_FAILED_DATA_TOO_LARGE` ne survient.
 * 3. Brancher `BluetoothGattServer` pour servir la caractéristique Read `...0002`
 *    (SPEC-GATT.md §2–4) sans appairage.
 * 4. Oublier chaque identifiant éphémère en fin de session (jamais journalisé).
 */
class PerimeterBleManager(context: Context) {

    private val appContext = context.applicationContext
    private val bluetoothManager =
        appContext.getSystemService(Context.BLUETOOTH_SERVICE) as BluetoothManager

    /** Accesseurs dynamiques : fonctionnent même si le Bluetooth est activé après le lancement. */
    private val advertiser: BluetoothLeAdvertiser?
        get() = bluetoothManager.adapter?.bluetoothLeAdvertiser

    private val scanner: BluetoothLeScanner?
        get() = bluetoothManager.adapter?.bluetoothLeScanner

    /** Drapeaux du dernier signal valide (non expiré) vu, ou `null`. */
    var lastSeenFlags: Int? = null
        private set

    var isAdvertising: Boolean = false
        private set

    var lastAdvertiseError: Int? = null
        private set

    private fun hasAdvertisePermission(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            ContextCompat.checkSelfPermission(
                appContext,
                Manifest.permission.BLUETOOTH_ADVERTISE
            ) == PackageManager.PERMISSION_GRANTED
        } else {
            true
        }
    }

    private fun hasScanPermission(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            ContextCompat.checkSelfPermission(
                appContext,
                Manifest.permission.BLUETOOTH_SCAN
            ) == PackageManager.PERMISSION_GRANTED
        } else {
            true
        }
    }

    private val advertiseCallback = object : AdvertiseCallback() {
        override fun onStartSuccess(settingsInEffect: AdvertiseSettings) {
            isAdvertising = true
            lastAdvertiseError = null
        }

        override fun onStartFailure(errorCode: Int) {
            isAdvertising = false
            lastAdvertiseError = errorCode
        }
    }

    private val scanCallback = object : ScanCallback() {
        override fun onScanResult(callbackType: Int, result: ScanResult) {
            val record = result.scanRecord ?: return
            val payload = record.getServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID))
                ?: return
            val decoded = PerimeterBle.decode(payload) ?: return
            if (PerimeterBle.isExpired(decoded.expiresAt)) return
            // Règle d'or (SPEC.md §4) : en cas de doute, on respecte le drapeau
            // le plus protecteur. L'ephemeralId n'est jamais stocké ni journalisé.
            lastSeenFlags = decoded.flags
        }
    }

    /**
     * Démarre l'annonce BLE PERIMETER-2 (31 o primaires + scanResponse avec
     * UUID de service) et le scan en parallèle si les permissions Android 12+
     * sont accordées et que le Bluetooth est actif.
     */
    @SuppressLint("MissingPermission")
    fun startAdvertising(payload: ByteArray) {
        if (payload.size != PerimeterBle.PAYLOAD_LENGTH) return

        val currentAdvertiser = advertiser
        if (currentAdvertiser != null && hasAdvertisePermission()) {
            val settings = AdvertiseSettings.Builder()
                .setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_BALANCED)
                .setTxPowerLevel(AdvertiseSettings.ADVERTISE_TX_POWER_LOW)
                .setConnectable(true)
                .build()

            // Paquet primaire : 3 B flags + 28 B ServiceData (UUID 128-bit + 10 B) = 31 B exact.
            val primaryData = AdvertiseData.Builder()
                .addServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID), payload)
                .setIncludeDeviceName(false)
                .setIncludeTxPowerLevel(false)
                .build()

            // Réponse de scan : porte l'UUID de service (18 B) sans dépasser les 31 B primaires.
            val scanResponse = AdvertiseData.Builder()
                .addServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
                .setIncludeDeviceName(false)
                .setIncludeTxPowerLevel(false)
                .build()

            currentAdvertiser.startAdvertising(settings, primaryData, scanResponse, advertiseCallback)
        }

        val currentScanner = scanner
        if (currentScanner != null && hasScanPermission()) {
            val filter = ScanFilter.Builder()
                .setServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
                .build()
            val scanSettings = ScanSettings.Builder()
                .setScanMode(ScanSettings.SCAN_MODE_LOW_POWER)
                .build()
            currentScanner.startScan(listOf(filter), scanSettings, scanCallback)
        }
    }

    @SuppressLint("MissingPermission")
    fun stop() {
        if (hasAdvertisePermission()) {
            advertiser?.stopAdvertising(advertiseCallback)
        }
        if (hasScanPermission()) {
            scanner?.stopScan(scanCallback)
        }
        isAdvertising = false
    }
}
