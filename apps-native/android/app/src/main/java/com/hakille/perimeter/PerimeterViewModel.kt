package com.hakille.perimeter

import android.app.Application
import android.content.Context
import android.os.Handler
import android.os.Looper
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import java.security.SecureRandom

/**
 * État partagé de PERIMETER — même modèle que iOS/macOS (`PerimeterModel.swift`)
 * et Windows. Tout est local : aucune donnée ne quitte l'appareil.
 *
 * Câblage BLE (v1 pilote Paris) : activer PERIMETER démarre réellement
 * l'émission via [PerimeterBleManager] (+ maintien en vie
 * [PerimeterBleService]), désactiver coupe la radio. L'état affiché ne dit
 * « Signal émis » que lorsque la pile Bluetooth a confirmé l'émission
 * (`onStartSuccess`) — jamais « protégé » : PERIMETER est une demande
 * que les capteurs proches choisissent d'honorer ou non, pas une
 * garantie, et l'effet est sur la scène entière, pas sur une personne.
 * Permission refusée, Bluetooth coupé ou erreur d'annonce sont affichés
 * tels quels, jamais masqués.
 *
 * Rotation : `ephemeralId` tourne toutes les 15 minutes, à chaque
 * activation et à chaque changement de drapeaux (SPEC-V2.md §2.4), avec
 * ré-émission immédiate de la nouvelle charge. L'expiration émise
 * (`now + 1 h`) est la même dans l'annonce et dans le JSON servi en GATT.
 *
 * Mode scène : le scan remonte les drapeaux agrégés vus à proximité ;
 * [sceneProtected] applique le flou de scène à la caméra simulée, et
 * [sceneHonourEffects] alimente l'indicateur d'honneur (transparence :
 * l'app déclare qu'elle flouterait la scène, et pour quel drapeau).
 *
 * État honnête : l'émission de l'APK debug a été vérifiée sur le Pixel 9
 * d'Amadou le 2026-12-14 ; la détection entre deux appareils n'est pas
 * encore testée. Le pont UniFFI `perimeter-core` (signature Ed25519)
 * reste à brancher, le JSON servi en GATT est donc non signé
 * (« non vérifiable », SPEC-V2.md §2.5).
 */
class PerimeterViewModel(application: Application) : AndroidViewModel(application) {

    private val prefs = application.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val secureRandom = SecureRandom()
    private val mainHandler = Handler(Looper.getMainLooper())
    private val bleManager = PerimeterBleManager(application)

    var isActive by mutableStateOf(prefs.getBoolean(KEY_ACTIVE, false))
        private set

    var noFace by mutableStateOf(prefs.getBoolean(KEY_NO_FACE, true))
        private set
    var noVoice by mutableStateOf(prefs.getBoolean(KEY_NO_VOICE, true))
        private set
    var noIdentify by mutableStateOf(prefs.getBoolean(KEY_NO_IDENTIFY, true))
        private set
    var noRetain by mutableStateOf(prefs.getBoolean(KEY_NO_RETAIN, true))
        private set

    /** Exception explicite, 1 h, jamais activée par défaut. */
    var doctorAllowed by mutableStateOf(prefs.getBoolean(KEY_DOCTOR, false))
        private set

    /** Identifiant éphémère 32 bits (tournant toutes les 15 minutes, jamais persisté). */
    var ephemeralId: UInt by mutableStateOf(secureRandom.nextInt().toUInt())
        private set

    var ephemeralRotatedAtUnix: Long by mutableStateOf(nowUnix())
        private set

    /** Expiration du signal courant, émise dans l'annonce et le JSON GATT. */
    var expiresAtUnix: Long by mutableStateOf(nowUnix() + PerimeterBle.SIGNAL_LIFETIME_SECS)
        private set

    /** État radio réel remonté par la pile Bluetooth. */
    var bleState by mutableStateOf<PerimeterBleManager.State>(PerimeterBleManager.State.Off)
        private set

    /** Le service de maintien en vie tourne-t-il (arrière-plan) ? */
    var keepAliveRunning by mutableStateOf(false)
        private set

    /** Drapeaux agrégés vus à proximité (mode scène), ou `null`. */
    var sceneFlags by mutableStateOf<Int?>(null)
        private set

    var sceneSeenAtUnix by mutableStateOf(0L)
        private set

    /** Horloge d'affichage, rafraîchie par le ticker pour expirer la scène. */
    private var tickUnix by mutableStateOf(nowUnix())

    /** Identifiant pseudonyme dérivé de l'`ephemeralId` courant — jamais un nom. */
    val subject: String
        get() = "ephemeral-android-${ephemeralId.toString(16).padStart(8, '0')}"

    val isAdvertising: Boolean
        get() = bleState == PerimeterBleManager.State.Advertising

    /**
     * État d'émission seulement — jamais « protégé » : émettre est une
     * demande, seuls les capteurs qui choisissent d'honorer floutent la
     * scène, et rien ici ne le garantit.
     */
    val statusText: String
        get() = when {
            isAdvertising -> "Signal émis — demande active"
            isActive -> "Activé — pas d'émission"
            else -> "Aucun signal émis"
        }

    /** Raison lisible quand PERIMETER est activé sans émettre, sinon `null`. */
    val bleProblemText: String?
        get() = when (val state = bleState) {
            PerimeterBleManager.State.PermissionMissing ->
                "Permission Bluetooth manquante : autorise « Appareils à proximité » pour émettre."
            PerimeterBleManager.State.BluetoothOff ->
                "Bluetooth coupé : active-le, l'émission repartira toute seule."
            PerimeterBleManager.State.Unsupported ->
                "Ce téléphone ne peut pas émettre en BLE (advertising non supporté)."
            is PerimeterBleManager.State.AdvertiseError ->
                "Émission refusée par Android : ${PerimeterBleManager.advertiseErrorLabel(state.errorCode)}."
            PerimeterBleManager.State.Starting -> "Démarrage de l'émission…"
            PerimeterBleManager.State.Off ->
                if (isActive) "Émission arrêtée." else null
            PerimeterBleManager.State.Advertising -> null
        }

    /** Mode scène : un signal « no-face » frais demande le flou de la scène. */
    val sceneProtected: Boolean
        get() = ScenePresence.isSceneProtected(sceneFlags, sceneSeenAtUnix, tickUnix)

    /**
     * Drapeaux agrégés encore frais vus à proximité, ou `null` si aucun
     * signal n'est présent. Alimente l'indicateur d'honneur.
     */
    val sceneFlagsFresh: Int?
        get() = ScenePresence.freshFlags(sceneFlags, sceneSeenAtUnix, tickUnix)

    /** Effets que cette app honorerait, drapeau par drapeau (transparence). */
    val sceneHonourEffects: List<String>
        get() = sceneFlagsFresh?.let { ScenePresence.honourEffects(it) } ?: emptyList()

    /** Le scan mode scène tourne-t-il réellement (permission + radio) ? */
    val isScanning: Boolean
        get() = bleManager.isScanning

    /** Permission de scan accordée ? Sans elle, aucune détection possible. */
    val hasScanPermission: Boolean
        get() = bleManager.hasScanPermission()

    /** Reçu local. Démo simulée : 2 / 2 / 0 si actif, 2 / 0 / 2 sinon. */
    val receipt: Triple<Int, Int, Int>
        get() = if (isActive) Triple(2, 2, 0) else Triple(2, 0, 2)

    /**
     * Le JSON exact émis (PERIMETER-1, SPEC.md §3), servi en GATT sur
     * `...0002`. Signature absente tant que le pont UniFFI n'est pas
     * branché : signal non signé, accepté mais « non vérifiable ».
     */
    val signalJson: String
        get() {
            val issuedAt = expiresAtUnix - PerimeterBle.SIGNAL_LIFETIME_SECS
            val allowJson = if (doctorAllowed) {
                """[{"scope": "doctor", "until": $expiresAtUnix}]"""
            } else {
                "[]"
            }
            return """
                {
                  "version": "PERIMETER-1",
                  "subject": "$subject",
                  "flags": {
                    "no-face": $noFace,
                    "no-voice": $noVoice,
                    "no-identify": $noIdentify,
                    "no-retain": $noRetain
                  },
                  "allow": $allowJson,
                  "expires_at": $expiresAtUnix,
                  "issued_at": $issuedAt,
                  "signature": null
                }
            """.trimIndent()
        }

    private val ticker = object : Runnable {
        override fun run() {
            val now = nowUnix()
            tickUnix = now
            if (isActive && now - ephemeralRotatedAtUnix >= PerimeterBle.EPHEMERAL_ID_ROTATION_SECS) {
                rotateAndReemit(now)
            }
            if (isActive || sceneFlags != null) {
                mainHandler.postDelayed(this, TICK_MS)
            }
        }
    }

    init {
        bleManager.onStateChanged = { state ->
            mainHandler.post { bleState = state }
        }
        bleManager.onSceneSeen = { flags, seenAt ->
            mainHandler.post {
                sceneFlags = flags
                sceneSeenAtUnix = seenAt
                tickUnix = nowUnix()
                ensureTicker()
            }
        }
        PerimeterBleService.onStopRequested = {
            mainHandler.post { applyActive(false) }
        }
        // Reprise honnête : si PERIMETER était activé et que la permission
        // est déjà accordée, on ré-émet ; sinon l'écran dit pourquoi ça
        // n'émet pas. Aucune émission sans ouverture de l'app.
        if (isActive) {
            if (bleManager.hasAdvertisePermission()) {
                startEmission()
            } else {
                bleState = PerimeterBleManager.State.PermissionMissing
            }
        }
    }

    /** Permissions runtime encore manquantes (vide sur Android ≤ 11). */
    fun missingRuntimePermissions(): Array<String> =
        PerimeterBleManager.runtimePermissions().filter { permission ->
            when (permission) {
                android.Manifest.permission.BLUETOOTH_ADVERTISE -> !bleManager.hasAdvertisePermission()
                android.Manifest.permission.BLUETOOTH_SCAN -> !bleManager.hasScanPermission()
                else -> !bleManager.hasConnectPermission()
            }
        }.toTypedArray()

    /**
     * Résultat de la demande système. Émettre exige `BLUETOOTH_ADVERTISE` ;
     * SCAN (mode scène) et CONNECT (GATT) sont optionnels.
     */
    fun onPermissionResult(granted: Map<String, Boolean>) {
        val advertiseGranted = bleManager.hasAdvertisePermission() ||
            granted[android.Manifest.permission.BLUETOOTH_ADVERTISE] == true
        if (advertiseGranted) {
            applyActive(true)
        } else {
            bleState = PerimeterBleManager.State.PermissionMissing
        }
    }

    fun toggleActive() {
        applyActive(!isActive)
    }

    fun applyActive(active: Boolean) {
        if (active) {
            isActive = true
            save()
            startEmission()
        } else {
            isActive = false
            save()
            bleManager.stop()
            PerimeterBleService.stop(getApplication())
            keepAliveRunning = false
            sceneFlags = null
        }
    }

    private fun startEmission() {
        val now = nowUnix()
        forceRotateEphemeralId(now)
        expiresAtUnix = now + PerimeterBle.SIGNAL_LIFETIME_SECS
        bleManager.start(currentPayload()) { signalJson }
        keepAliveRunning = PerimeterBleService.start(getApplication())
        ensureTicker()
    }

    private fun rotateAndReemit(now: Long) {
        forceRotateEphemeralId(now)
        expiresAtUnix = now + PerimeterBle.SIGNAL_LIFETIME_SECS
        bleManager.updatePayload(currentPayload())
    }

    private fun currentPayload(): ByteArray = PerimeterBle.payload(
        noFace, noVoice, noIdentify, noRetain,
        expiresAtUnix.toUInt(), ephemeralId
    )

    private fun ensureTicker() {
        mainHandler.removeCallbacks(ticker)
        mainHandler.postDelayed(ticker, TICK_MS)
    }

    fun rotateEphemeralIdIfNeeded(now: Long = nowUnix()) {
        if (now - ephemeralRotatedAtUnix >= PerimeterBle.EPHEMERAL_ID_ROTATION_SECS) {
            forceRotateEphemeralId(now)
        }
    }

    fun forceRotateEphemeralId(now: Long = nowUnix()) {
        ephemeralId = secureRandom.nextInt().toUInt()
        ephemeralRotatedAtUnix = now
    }

    fun setFlag(flag: String, value: Boolean) {
        when (flag) {
            "no-face" -> noFace = value
            "no-voice" -> noVoice = value
            "no-identify" -> noIdentify = value
            "no-retain" -> noRetain = value
        }
        save()
        // Changement de drapeaux = rotation + ré-émission (SPEC-V2.md §2.4).
        if (isActive) rotateAndReemit(nowUnix())
    }

    fun toggleDoctor() {
        doctorAllowed = !doctorAllowed
        save()
    }

    override fun onCleared() {
        mainHandler.removeCallbacks(ticker)
        bleManager.stop()
        PerimeterBleService.stop(getApplication())
        PerimeterBleService.onStopRequested = null
        super.onCleared()
    }

    private fun save() {
        prefs.edit()
            .putBoolean(KEY_ACTIVE, isActive)
            .putBoolean(KEY_NO_FACE, noFace)
            .putBoolean(KEY_NO_VOICE, noVoice)
            .putBoolean(KEY_NO_IDENTIFY, noIdentify)
            .putBoolean(KEY_NO_RETAIN, noRetain)
            .putBoolean(KEY_DOCTOR, doctorAllowed)
            .apply()
    }

    private fun nowUnix(): Long = System.currentTimeMillis() / 1000L

    companion object {
        private const val PREFS_NAME = "perimeter.v1"
        private const val KEY_ACTIVE = "active"
        private const val KEY_NO_FACE = "noFace"
        private const val KEY_NO_VOICE = "noVoice"
        private const val KEY_NO_IDENTIFY = "noIdentify"
        private const val KEY_NO_RETAIN = "noRetain"
        private const val KEY_DOCTOR = "doctor"
        private const val TICK_MS = 5_000L
    }
}
