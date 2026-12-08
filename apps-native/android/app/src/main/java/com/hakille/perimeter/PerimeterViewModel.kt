package com.hakille.perimeter

import android.app.Application
import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import java.security.SecureRandom

/**
 * État partagé de PERIMETER — même modèle que iOS/macOS (`PerimeterModel.swift`)
 * et Windows. Tout est local : aucune donnée ne quitte l'appareil.
 *
 * Persistance locale via `SharedPreferences` (`"perimeter.v1"`) pour les
 * réglages utilisateur ; `ephemeralId` est généré par `SecureRandom` et tourne
 * toutes les 15 minutes (`PerimeterBle.EPHEMERAL_ID_ROTATION_SECS`, SPEC-V2 §2.4).
 *
 * État : non testé sur appareil Android réel ; le pont UniFFI `perimeter-core`
 * (signature Ed25519 / vérification Rust) reste à brancher (voir `BRIDGE.md`).
 */
class PerimeterViewModel(application: Application) : AndroidViewModel(application) {

    private val prefs = application.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
    private val secureRandom = SecureRandom()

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

    /** Identifiant pseudonyme dérivé de l'`ephemeralId` courant — jamais un nom. */
    val subject: String
        get() = "ephemeral-android-${ephemeralId.toString(16).padStart(8, '0')}"

    val statusText: String
        get() = if (isActive) "Protégé" else "Non protégé"

    /** Reçu local. Démo simulée : 2 / 2 / 0 si actif, 2 / 0 / 2 sinon. */
    val receipt: Triple<Int, Int, Int>
        get() = if (isActive) Triple(2, 2, 0) else Triple(2, 0, 2)

    /**
     * Le JSON exact émis (PERIMETER-1, SPEC.md §3) avec expiration dynamique
     * (`now + 3600`). Signature absente tant que le pont UniFFI `perimeter-core`
     * n'est pas branché : un signal non signé est accepté mais « non vérifiable ».
     */
    val signalJson: String
        get() {
            val now = nowUnix()
            val expiresAt = now + SIGNAL_LIFETIME_SECS
            val allowJson = if (doctorAllowed) {
                """[{"scope": "doctor", "until": $expiresAt}]"""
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
                  "expires_at": $expiresAt,
                  "issued_at": $now,
                  "signature": null
                }
            """.trimIndent()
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

    fun toggleActive() {
        rotateEphemeralIdIfNeeded()
        isActive = !isActive
        save()
    }

    fun setFlag(flag: String, value: Boolean) {
        when (flag) {
            "no-face" -> noFace = value
            "no-voice" -> noVoice = value
            "no-identify" -> noIdentify = value
            "no-retain" -> noRetain = value
        }
        save()
    }

    fun toggleDoctor() {
        doctorAllowed = !doctorAllowed
        save()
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
        private const val SIGNAL_LIFETIME_SECS = 3600L
    }
}
