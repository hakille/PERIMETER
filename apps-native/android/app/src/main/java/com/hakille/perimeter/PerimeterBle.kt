package com.hakille.perimeter

import android.bluetooth.BluetoothAdapter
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
import android.os.ParcelUuid
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.UUID

/**
 * PERIMETER-2 — diffusion BLE (SPEC-V2.md §2).
 *
 * État : **câblage, non testé sur un vrai appareil.**
 * Ce fichier compile dans Android Studio (API 26+, cible 35) mais
 * n'a jamais tourné sur un téléphone : la radio, les permissions
 * d'exécution (Android 12+ : BLUETOOTH_ADVERTISE / BLUETOOTH_SCAN /
 * BLUETOOTH_CONNECT) et la portée restent à tester sur appareil réel.
 * Aucune donnée personnelle n'est émise : la charge utile fait
 * 10 octets (version, 4 bits de drapeaux, expiration, identifiant
 * éphémère tournant toutes les 15 minutes) — jamais de nom, de
 * photo, ni d'adresse MAC statique.
 *
 * UUID de service PROVISOIRE (SPEC-V2.md §2.1) : non attribué par
 * le Bluetooth SIG, à valider avant standardisation.
 */
object PerimeterBle {
    /** UUID de service PERIMETER-2 (provisoire). */
    val SERVICE_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000001")
    /** Version de l'annonce (octet 0). Toute autre valeur = ignorée. */
    const val ADVERTISEMENT_VERSION: Byte = 0x02
    /** Taille exacte de la charge utile (SPEC-V2.md §2.2). */
    const val PAYLOAD_LENGTH = 10

    /**
     * Construit la charge utile de 10 octets, ordre fixe :
     * `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
     * `flags` : bit 0 = no-face, bit 1 = no-voice, bit 2 = no-identify,
     * bit 3 = no-retain. Identique à `BleAdvertisement::encode`
     * dans `perimeter-core` — les deux doivent rester synchronisés
     * (voir le test Rust `ble_encode_decode_round_trip`).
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

    /** Données décodées d'une annonce, ou `null` si invalide. */
    data class Decoded(val flags: Int, val expiresAt: UInt, val ephemeralId: UInt)

    /** Décode une charge utile. `null` si : taille ≠ 10,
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
}

/**
 * Émetteur / scanner BLE. À brancher sur `PerimeterViewModel` en v0.2.1 :
 * `startAdvertising` quand PERIMETER est activé, `stop` quand il est
 * désactivé (radio arrêtée = rien n'est émis).
 *
 * TODO (appareil réel requis) :
 * 1. Demander les permissions d'exécution Android 12+ avant tout
 *    usage, avec une explication en français (« pour diffuser ton
 *    signal "ne me capte pas" aux caméras proches »).
 * 2. Vérifier que l'annonce est visible par un second téléphone à
 *    2–3 mètres, en puissance faible (`ADVERTISE_TX_POWER_LOW`).
 * 3. Vérifier la rotation de l'`ephemeralId` toutes les 15 min.
 * 4. Ajouter la lecture GATT du signal complet signé (SPEC-V2 §2.5).
 * 5. Oublier chaque identifiant éphémère en fin de session
 *    (jamais journalisé, jamais envoyé).
 */
class PerimeterBleManager(context: Context) {

    private val bluetoothManager =
        context.getSystemService(Context.BLUETOOTH_SERVICE) as BluetoothManager
    private val adapter: BluetoothAdapter? = bluetoothManager.adapter
    private val advertiser: BluetoothLeAdvertiser? = adapter?.bluetoothLeAdvertiser
    private val scanner: BluetoothLeScanner? = adapter?.bluetoothLeScanner

    /** Drapeaux du dernier signal vu (rôle caméra), ou `null`. */
    var lastSeenFlags: Int? = null
        private set

    var isAdvertising: Boolean = false
        private set

    private val advertiseCallback = object : AdvertiseCallback() {
        override fun onStartSuccess(settingsInEffect: AdvertiseSettings) {
            isAdvertising = true
        }

        override fun onStartFailure(errorCode: Int) {
            // TODO : remonter un état lisible (« Bluetooth indisponible »)
            // au lieu d'échouer silencieusement.
            isAdvertising = false
        }
    }

    private val scanCallback = object : ScanCallback() {
        override fun onScanResult(callbackType: Int, result: ScanResult) {
            val record = result.scanRecord ?: return
            val payload = record.getServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID))
                ?: return
            val decoded = PerimeterBle.decode(payload) ?: return
            // Règle d'or (SPEC.md §4) : en cas de doute, on respecte le
            // drapeau le plus protecteur. Ici on ne fait que mémoriser
            // les drapeaux vus ; le floutage est décidé par la caméra.
            lastSeenFlags = decoded.flags
        }
    }

    /**
     * Démarre l'annonce avec la charge utile PERIMETER-2, et le scan
     * (rôle caméra) en parallèle. Ne rien émettre si le Bluetooth est
     * coupé ou si l'annonceur n'est pas disponible sur l'appareil.
     */
    fun startAdvertising(payload: ByteArray) {
        val advertiser = advertiser ?: return
        val settings = AdvertiseSettings.Builder()
            .setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_LOW_LATENCY)
            .setTxPowerLevel(AdvertiseSettings.ADVERTISE_TX_POWER_LOW)
            .setConnectable(false)
            .build()
        val data = AdvertiseData.Builder()
            .addServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
            .addServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID), payload)
            .setIncludeDeviceName(false)
            .build()
        advertiser.startAdvertising(settings, data, advertiseCallback)

        val filter = ScanFilter.Builder()
            .setServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
            .build()
        val scanSettings = ScanSettings.Builder()
            .setScanMode(ScanSettings.SCAN_MODE_LOW_POWER)
            .build()
        scanner?.startScan(listOf(filter), scanSettings, scanCallback)
    }

    fun stop() {
        advertiser?.stopAdvertising(advertiseCallback)
        scanner?.stopScan(scanCallback)
        isAdvertising = false
    }
}
