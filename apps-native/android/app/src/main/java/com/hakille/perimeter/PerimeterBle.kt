package com.hakille.perimeter

import android.Manifest
import android.annotation.SuppressLint
import android.bluetooth.BluetoothAdapter
import android.bluetooth.BluetoothDevice
import android.bluetooth.BluetoothGatt
import android.bluetooth.BluetoothGattCharacteristic
import android.bluetooth.BluetoothGattServer
import android.bluetooth.BluetoothGattServerCallback
import android.bluetooth.BluetoothGattService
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
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.os.Build
import android.os.ParcelUuid
import androidx.core.content.ContextCompat

/**
 * Radio BLE Android PERIMETER-2 : émission, scan « mode scène » et serveur
 * GATT signal. Le codec pur vit dans `PerimeterBleCodec.kt`.
 *
 * État honnête : l'émission de l'APK debug a été vérifiée sur le
 * Pixel 9 d'Amadou le 2026-12-14 (capture). La détection entre deux
 * appareils (scan mode scène), la portée et la lecture GATT restent
 * non testées (voir `pilot-paris/BLE-TEST-PROTOCOL.md`, partie C).
 *
 * Format émis (voir `PerimeterBleCodec.kt` pour le détail octet par octet) :
 * paquet primaire de 31 octets exacts (drapeaux Android 3 o + service data
 * 128 bits 28 o dont charge utile 10 o), réponse de scan de 18 octets
 * portant l'UUID de service. Ni nom, ni puissance TX.
 *
 * Rôles, tous optionnels selon les permissions accordées :
 * - `BLUETOOTH_ADVERTISE` : émission de l'annonce (le rôle principal).
 * - `BLUETOOTH_SCAN` : scan filtré PERIMETER → réaction mode scène
 *   (flou de la scène entière, jamais d'une personne, `ScenePresence`)
 *   et indicateur d'honneur : l'app déclare qu'elle flouterait la
 *   scène et pour quel drapeau.
 * - `BLUETOOTH_CONNECT` : serveur GATT lecture seule `...0002` servant le
 *   signal JSON courant (SPEC-GATT.md §2–4), sans appairage. La
 *   caractéristique reçu `...0003` n'est **pas** servie en v1.
 * Refuser SCAN ou CONNECT n'empêche pas d'émettre.
 */
class PerimeterBleManager(context: Context) {

    /** État radio remonté à l'UI. `Advertising` n'est vrai qu'après `onStartSuccess`. */
    sealed interface State {
        data object Off : State
        data object Starting : State
        data object Advertising : State
        data object PermissionMissing : State
        data object BluetoothOff : State
        data object Unsupported : State
        data class AdvertiseError(val errorCode: Int) : State
    }

    private val appContext = context.applicationContext
    private val bluetoothManager =
        appContext.getSystemService(Context.BLUETOOTH_SERVICE) as? BluetoothManager

    /** Accesseurs dynamiques : fonctionnent même si le Bluetooth est activé après le lancement. */
    private val adapter: BluetoothAdapter?
        get() = bluetoothManager?.adapter
    private val advertiser: BluetoothLeAdvertiser?
        get() = adapter?.bluetoothLeAdvertiser
    private val scanner: BluetoothLeScanner?
        get() = adapter?.bluetoothLeScanner

    /** Appelé sur le fil de la pile Bluetooth : l'appelant repasse sur le fil principal. */
    var onStateChanged: ((State) -> Unit)? = null
    /** Drapeaux agrégés de la scène + instant de vue (mode scène). Jamais d'`ephemeral_id`. */
    var onSceneSeen: ((flags: Int, seenAtUnix: Long) -> Unit)? = null

    var state: State = State.Off
        private set

    var isGattServing: Boolean = false
        private set
    var isScanning: Boolean = false
        private set

    private var wantedPayload: ByteArray? = null
    private var signalJsonSupplier: (() -> String?)? = null
    private var gattServer: BluetoothGattServer? = null
    private var receiverRegistered = false
    private var sceneFlags: Int? = null
    private var sceneSeenAtUnix: Long = 0L

    private fun setState(newState: State) {
        state = newState
        onStateChanged?.invoke(newState)
    }

    fun hasAdvertisePermission(): Boolean = hasPermission(Manifest.permission.BLUETOOTH_ADVERTISE)
    fun hasScanPermission(): Boolean = hasPermission(Manifest.permission.BLUETOOTH_SCAN)
    fun hasConnectPermission(): Boolean = hasPermission(Manifest.permission.BLUETOOTH_CONNECT)

    private fun hasPermission(permission: String): Boolean =
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            ContextCompat.checkSelfPermission(appContext, permission) ==
                PackageManager.PERMISSION_GRANTED
        } else {
            true // API ≤ 30 : permissions Bluetooth accordées à l'installation.
        }

    private val bluetoothStateReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action != BluetoothAdapter.ACTION_STATE_CHANGED) return
            when (intent.getIntExtra(BluetoothAdapter.EXTRA_STATE, BluetoothAdapter.ERROR)) {
                BluetoothAdapter.STATE_ON -> if (wantedPayload != null) startRadio()
                BluetoothAdapter.STATE_OFF -> {
                    isScanning = false
                    isGattServing = false
                    if (wantedPayload != null) setState(State.BluetoothOff)
                }
            }
        }
    }

    private val advertiseCallback = object : AdvertiseCallback() {
        override fun onStartSuccess(settingsInEffect: AdvertiseSettings) {
            setState(State.Advertising)
        }

        override fun onStartFailure(errorCode: Int) {
            // Jamais d'échec silencieux : le code remonte à l'écran.
            setState(State.AdvertiseError(errorCode))
        }
    }

    private val scanCallback = object : ScanCallback() {
        override fun onScanResult(callbackType: Int, result: ScanResult) {
            val payload = result.scanRecord
                ?.getServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID)) ?: return
            val decoded = PerimeterBle.decode(payload) ?: return
            val now = System.currentTimeMillis() / 1000L
            if (PerimeterBle.isExpired(decoded.expiresAt, now)) return
            // Mode scène : on ne garde que les drapeaux agrégés, jamais
            // l'ephemeral_id ni l'adresse de l'appareil vu.
            sceneFlags = ScenePresence.mergeFlags(sceneFlags, sceneSeenAtUnix, decoded.flags, now)
            sceneSeenAtUnix = now
            onSceneSeen?.invoke(sceneFlags ?: decoded.flags, now)
        }

        override fun onScanFailed(errorCode: Int) {
            isScanning = false
        }
    }

    private val gattCallback = object : BluetoothGattServerCallback() {
        @SuppressLint("MissingPermission")
        override fun onCharacteristicReadRequest(
            device: BluetoothDevice, requestId: Int, offset: Int,
            characteristic: BluetoothGattCharacteristic
        ) {
            val server = gattServer ?: return
            if (characteristic.uuid != PerimeterBle.GATT_SIGNAL_CHAR_UUID) {
                server.sendResponse(device, requestId, BluetoothGatt.GATT_FAILURE, 0, null)
                return
            }
            val bytes = signalJsonSupplier?.invoke()
                ?.let { PerimeterBle.encodeGattPayload(it) }
            if (bytes == null) {
                server.sendResponse(device, requestId, BluetoothGatt.GATT_FAILURE, 0, null)
                return
            }
            if (offset > bytes.size) {
                server.sendResponse(
                    device, requestId, BluetoothGatt.GATT_INVALID_OFFSET, offset, null
                )
                return
            }
            // Lecture longue : la pile BLE fragmente selon le MTU négocié,
            // on sert la tranche demandée (SPEC-GATT.md §6).
            server.sendResponse(
                device, requestId, BluetoothGatt.GATT_SUCCESS, offset,
                bytes.copyOfRange(offset, bytes.size)
            )
        }
    }

    /**
     * Démarre (ou redémarre avec une nouvelle charge) l'émission, le scan
     * mode scène et le serveur GATT, selon les permissions accordées.
     * [signalJsonSupplier] fournit le JSON courant lu en GATT : il doit
     * correspondre à l'annonce en cours (même `ephemeral_id`).
     */
    fun start(payload: ByteArray, signalJsonSupplier: () -> String?) {
        require(payload.size == PerimeterBle.PAYLOAD_LENGTH) { "charge utile de 10 octets requise" }
        wantedPayload = payload.copyOf()
        this.signalJsonSupplier = signalJsonSupplier
        registerBluetoothReceiver()
        startRadio()
    }

    /** Nouvelle charge (rotation d'`ephemeral_id`, changement de drapeaux) : ré-émet. */
    fun updatePayload(payload: ByteArray) {
        val supplier = signalJsonSupplier ?: return
        start(payload, supplier)
    }

    /** Arrêt complet : radio coupée, serveur GATT fermé, scène oubliée. */
    @SuppressLint("MissingPermission")
    fun stop() {
        wantedPayload = null
        signalJsonSupplier = null
        sceneFlags = null
        if (hasAdvertisePermission()) advertiser?.stopAdvertising(advertiseCallback)
        if (hasScanPermission()) scanner?.stopScan(scanCallback)
        isScanning = false
        closeGattServer()
        unregisterBluetoothReceiver()
        setState(State.Off)
    }

    @SuppressLint("MissingPermission")
    private fun startRadio() {
        val payload = wantedPayload ?: return
        val currentAdapter = adapter
        if (currentAdapter == null) {
            setState(State.Unsupported)
            return
        }
        if (!hasAdvertisePermission()) {
            setState(State.PermissionMissing)
            return
        }
        if (!currentAdapter.isEnabled) {
            setState(State.BluetoothOff)
            return
        }
        val currentAdvertiser = advertiser
        if (currentAdvertiser == null || !currentAdapter.isMultipleAdvertisementSupported) {
            setState(State.Unsupported)
            return
        }

        setState(State.Starting)
        // Même callback réutilisé : arrêter avant de relancer, sinon
        // ADVERTISE_FAILED_ALREADY_STARTED (code 3) à chaque rotation.
        currentAdvertiser.stopAdvertising(advertiseCallback)

        val settings = AdvertiseSettings.Builder()
            .setAdvertiseMode(AdvertiseSettings.ADVERTISE_MODE_BALANCED) // ~250 ms (spec : 200–500 ms)
            .setTxPowerLevel(AdvertiseSettings.ADVERTISE_TX_POWER_LOW) // portée : quelques mètres
            .setConnectable(true) // lecture GATT sans appairage (SPEC-GATT.md §3)
            .setTimeout(0)
            .build()

        // Primaire : 3 o drapeaux (Android) + 28 o service data = 31 o exacts.
        val primaryData = AdvertiseData.Builder()
            .addServiceData(ParcelUuid(PerimeterBle.SERVICE_UUID), payload)
            .setIncludeDeviceName(false)
            .setIncludeTxPowerLevel(false)
            .build()

        // Réponse de scan : UUID de service seul (18 o), filtrable par les scanners.
        val scanResponse = AdvertiseData.Builder()
            .addServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
            .setIncludeDeviceName(false)
            .setIncludeTxPowerLevel(false)
            .build()

        currentAdvertiser.startAdvertising(settings, primaryData, scanResponse, advertiseCallback)

        startScanIfPermitted()
        startGattServerIfPermitted()
    }

    @SuppressLint("MissingPermission")
    private fun startScanIfPermitted() {
        if (isScanning || !hasScanPermission()) return
        val currentScanner = scanner ?: return
        // Deux filtres en OU : UUID de service (réponse de scan) et début de
        // service data version 0x02 (paquet primaire) — l'un suffit.
        val uuidFilter = ScanFilter.Builder()
            .setServiceUuid(ParcelUuid(PerimeterBle.SERVICE_UUID))
            .build()
        val dataFilter = ScanFilter.Builder()
            .setServiceData(
                ParcelUuid(PerimeterBle.SERVICE_UUID),
                byteArrayOf(PerimeterBle.ADVERTISEMENT_VERSION),
                byteArrayOf(0xFF.toByte())
            )
            .build()
        val scanSettings = ScanSettings.Builder()
            .setScanMode(ScanSettings.SCAN_MODE_BALANCED) // latence scène vs batterie : à mesurer
            .setCallbackType(ScanSettings.CALLBACK_TYPE_ALL_MATCHES)
            .setMatchMode(ScanSettings.MATCH_MODE_AGGRESSIVE)
            .setReportDelay(0)
            .build()
        currentScanner.startScan(listOf(uuidFilter, dataFilter), scanSettings, scanCallback)
        isScanning = true
    }

    @SuppressLint("MissingPermission")
    private fun startGattServerIfPermitted() {
        if (gattServer != null || !hasConnectPermission()) return
        val manager = bluetoothManager ?: return
        val server = manager.openGattServer(appContext, gattCallback) ?: return
        val service = BluetoothGattService(
            PerimeterBle.SERVICE_UUID, BluetoothGattService.SERVICE_TYPE_PRIMARY
        )
        val signalCharacteristic = BluetoothGattCharacteristic(
            PerimeterBle.GATT_SIGNAL_CHAR_UUID,
            BluetoothGattCharacteristic.PROPERTY_READ,
            BluetoothGattCharacteristic.PERMISSION_READ
        )
        service.addCharacteristic(signalCharacteristic)
        // Caractéristique reçu ...0003 : non servie en v1 (voir en-tête).
        isGattServing = server.addService(service)
        gattServer = server
    }

    @SuppressLint("MissingPermission")
    private fun closeGattServer() {
        gattServer?.close()
        gattServer = null
        isGattServing = false
    }

    private fun registerBluetoothReceiver() {
        if (receiverRegistered) return
        appContext.registerReceiver(
            bluetoothStateReceiver,
            IntentFilter(BluetoothAdapter.ACTION_STATE_CHANGED)
        )
        receiverRegistered = true
    }

    private fun unregisterBluetoothReceiver() {
        if (!receiverRegistered) return
        try {
            appContext.unregisterReceiver(bluetoothStateReceiver)
        } catch (_: IllegalArgumentException) {
            // Déjà désenregistré : rien à faire.
        }
        receiverRegistered = false
    }

    companion object {
        /**
         * Permissions runtime à demander sur Android 12+ (API 31+).
         * Vide avant : accordées à l'installation (manifeste, maxSdk 30).
         */
        fun runtimePermissions(): Array<String> =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                arrayOf(
                    Manifest.permission.BLUETOOTH_ADVERTISE,
                    Manifest.permission.BLUETOOTH_SCAN,
                    Manifest.permission.BLUETOOTH_CONNECT
                )
            } else {
                emptyArray()
            }

        /** Libellé français d'un code `AdvertiseCallback.ADVERTISE_FAILED_*`. */
        fun advertiseErrorLabel(errorCode: Int): String = when (errorCode) {
            AdvertiseCallback.ADVERTISE_FAILED_DATA_TOO_LARGE ->
                "annonce trop grande (code 1) — ne devrait pas arriver avec 31 octets"
            AdvertiseCallback.ADVERTISE_FAILED_TOO_MANY_ADVERTISERS ->
                "trop d'émetteurs BLE actifs sur le téléphone (code 2)"
            AdvertiseCallback.ADVERTISE_FAILED_ALREADY_STARTED ->
                "émission déjà démarrée (code 3)"
            AdvertiseCallback.ADVERTISE_FAILED_INTERNAL_ERROR ->
                "erreur interne Bluetooth (code 4)"
            AdvertiseCallback.ADVERTISE_FAILED_FEATURE_UNSUPPORTED ->
                "émission BLE non supportée par ce téléphone (code 5)"
            else -> "erreur d'émission inconnue (code $errorCode)"
        }
    }
}
