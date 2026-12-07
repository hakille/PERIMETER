package com.hakille.perimeter

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModel

/**
 * État partagé de PERIMETER — le même modèle que iOS/macOS
 * (PerimeterModel.swift) et que la démo Web. Tout est local :
 * aucune donnée ne quitte l'appareil. En v0.1, la persistance
 * passe par SharedPreferences (clé "perimeter.v1") ; la diffusion
 * BLE et la signature HMAC (perimeter-core Rust) arrivent en v0.2.
 *
 * Les 4 drapeaux : no-face, no-voice, no-identify, no-retain
 * (SPEC.md §4). Le reçu : vues / respectées / stockées (§9).
 */
class PerimeterViewModel : ViewModel() {

    var isActive by mutableStateOf(false)
        private set

    var noFace by mutableStateOf(true)
        private set
    var noVoice by mutableStateOf(true)
        private set
    var noIdentify by mutableStateOf(true)
        private set
    var noRetain by mutableStateOf(true)
        private set

    /** Exception explicite, 1 h, jamais activée par défaut. */
    var doctorAllowed by mutableStateOf(false)
        private set

    /** Identifiant éphémère et pseudonyme — jamais un nom, jamais une photo. */
    val subject: String = "ephemeral-android-${(1000..9999).random()}"

    val statusText: String
        get() = if (isActive) "Protégé" else "Non protégé"

    /** Reçu local. Démo simulée : 2 / 2 / 0 si actif, 2 / 0 / 2 sinon. */
    val receipt: Triple<Int, Int, Int>
        get() = if (isActive) Triple(2, 2, 0) else Triple(2, 0, 2)

    /** Le JSON exact émis (PERIMETER-1, SPEC.md §3). Signature absente
     *  en v0.1 démo : signal non signé = accepté mais non vérifiable. */
    val signalJson: String
        get() = """
            {
              "version": "PERIMETER-1",
              "subject": "$subject",
              "flags": {
                "no-face": $noFace,
                "no-voice": $noVoice,
                "no-identify": $noIdentify,
                "no-retain": $noRetain
              },
              "allow": ${if (doctorAllowed) """[{"scope": "doctor", "until": 1798765200}]""" else "[]"},
              "expires_at": 1798765200,
              "issued_at": 1798761600,
              "signature": null
            }
            """.trimIndent()

    fun toggleActive() {
        isActive = !isActive
    }

    fun setFlag(flag: String, value: Boolean) {
        when (flag) {
            "no-face" -> noFace = value
            "no-voice" -> noVoice = value
            "no-identify" -> noIdentify = value
            "no-retain" -> noRetain = value
        }
    }

    fun toggleDoctor() {
        doctorAllowed = !doctorAllowed
    }
}
