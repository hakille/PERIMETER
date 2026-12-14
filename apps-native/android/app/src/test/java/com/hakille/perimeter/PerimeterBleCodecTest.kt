package com.hakille.perimeter

import org.junit.Test

/**
 * Tests JVM du codec PERIMETER-2 (annonce 10 octets, budget 31 octets,
 * charge GATT, mode scène). Aucun Android requis : le codec est pur.
 *
 * Lancer avec Gradle : `./gradlew :app:testDebugUnitTest`
 * (ou compiler ce fichier + `PerimeterBleCodec.kt` avec kotlinc et
 * exécuter `main` ci-dessous, qui joue les mêmes vérifications).
 */
class PerimeterBleCodecTest {
    @Test
    fun allCodecChecksPass() {
        PerimeterBleCodecChecks.runAll()
    }
}

object PerimeterBleCodecChecks {
    private var checks = 0

    private fun check(condition: Boolean, label: String) {
        checks++
        if (!condition) throw AssertionError("ÉCHEC: $label")
    }

    private fun checkBytes(actual: ByteArray, expected: IntArray, label: String) {
        check(
            actual.size == expected.size &&
                actual.indices.all { (actual[it].toInt() and 0xFF) == expected[it] },
            "$label (obtenu ${actual.joinToString(" ") { "%02X".format(it) }})"
        )
    }

    fun runAll(): Int {
        checks = 0

        // --- Budget 31 octets : chaque paquet legacy tient, sans marge cachée.
        check(PerimeterBle.PRIMARY_PACKET_BYTES == 31, "paquet primaire = 31 octets exacts")
        check(
            PerimeterBle.PRIMARY_PACKET_BYTES <= PerimeterBle.LEGACY_ADVERTISEMENT_MAX_BYTES,
            "paquet primaire ≤ limite legacy"
        )
        check(PerimeterBle.SCAN_RESPONSE_BYTES == 18, "réponse de scan = 18 octets")
        check(
            PerimeterBle.SCAN_RESPONSE_BYTES <= PerimeterBle.LEGACY_ADVERTISEMENT_MAX_BYTES,
            "réponse de scan ≤ limite legacy"
        )
        check(PerimeterBle.PAYLOAD_LENGTH == 10, "charge utile = 10 octets")

        // --- Vecteur de la spec (SPEC-V2.md §2.2) : 4 drapeaux,
        // expires_at 1798765200, ephemeral_id 0x12345678.
        val specVector = PerimeterBle.payload(
            noFace = true, noVoice = true, noIdentify = true, noRetain = true,
            expiresAt = 1798765200u, ephemeralId = 0x12345678u
        )
        checkBytes(
            specVector,
            intArrayOf(0x02, 0x0F, 0x90, 0xFA, 0x36, 0x6B, 0x78, 0x56, 0x34, 0x12),
            "vecteur SPEC-V2 §2.2"
        )

        // --- Aller-retour pour les 16 combinaisons de drapeaux.
        for (flags in 0..0x0F) {
            val bytes = PerimeterBle.payload(flags, 2000000000u, 0xDEADBEEFu)
            check(bytes.size == 10, "taille 10 pour flags=$flags")
            val decoded = PerimeterBle.decode(bytes)
            check(decoded != null, "décodage flags=$flags")
            check(decoded!!.flags == flags, "aller-retour flags=$flags")
            check(decoded.expiresAt == 2000000000u, "aller-retour expires flags=$flags")
            check(decoded.ephemeralId == 0xDEADBEEFu, "aller-retour ephemeral flags=$flags")
        }

        // --- Bits de drapeaux individuels.
        check(PerimeterBle.flagsByte(true, false, false, false) == 0x01, "bit no-face")
        check(PerimeterBle.flagsByte(false, true, false, false) == 0x02, "bit no-voice")
        check(PerimeterBle.flagsByte(false, false, true, false) == 0x04, "bit no-identify")
        check(PerimeterBle.flagsByte(false, false, false, true) == 0x08, "bit no-retain")
        check(PerimeterBle.flagsByte(false, false, false, false) == 0x00, "aucun drapeau")

        // --- Rejets de décodage.
        check(PerimeterBle.decode(ByteArray(9)) == null, "rejet taille 9")
        check(PerimeterBle.decode(ByteArray(11)) == null, "rejet taille 11")
        val badVersion = specVector.copyOf().also { it[0] = 0x01 }
        check(PerimeterBle.decode(badVersion) == null, "rejet version 0x01")
        val reservedBit = specVector.copyOf().also { it[1] = 0x1F }
        check(PerimeterBle.decode(reservedBit) == null, "rejet bit réservé 4")
        val reservedBit7 = specVector.copyOf().also { it[1] = 0x8F.toByte() }
        check(PerimeterBle.decode(reservedBit7) == null, "rejet bit réservé 7")

        // --- Expiration.
        check(!PerimeterBle.isExpired(2000u, nowUnix = 1999), "non expiré avant")
        check(!PerimeterBle.isExpired(2000u, nowUnix = 2000), "non expiré à l'instant limite")
        check(PerimeterBle.isExpired(2000u, nowUnix = 2001), "expiré après")

        // --- GATT : aller-retour et rejets (SPEC-GATT.md §2.2).
        val json = """{"version":"PERIMETER-1","subject":"ephemeral-android-12345678"}"""
        val framed = PerimeterBle.encodeGattPayload(json)
        check(framed != null, "encodage GATT")
        check(framed!!.size == json.toByteArray(Charsets.UTF_8).size + 2, "taille GATT = JSON + 2")
        check(
            (framed[0].toInt() and 0xFF) or ((framed[1].toInt() and 0xFF) shl 8) ==
                json.toByteArray(Charsets.UTF_8).size,
            "longueur u16 LE GATT"
        )
        check(PerimeterBle.decodeGattPayload(framed) == json, "aller-retour GATT")
        check(PerimeterBle.encodeGattPayload("") == null, "rejet GATT vide")
        check(
            PerimeterBle.encodeGattPayload("x".repeat(769)) == null,
            "rejet GATT > 770 octets au total"
        )
        check(
            PerimeterBle.encodeGattPayload("x".repeat(768)) != null,
            "GATT exactement 770 octets accepté"
        )
        check(PerimeterBle.decodeGattPayload(byteArrayOf(0x05)) == null, "rejet GATT < 2 octets")
        check(
            PerimeterBle.decodeGattPayload(framed.copyOf(framed.size - 1)) == null,
            "rejet GATT tronqué"
        )
        check(
            PerimeterBle.decodeGattPayload(byteArrayOf(0, 0)) == null,
            "rejet GATT longueur 0"
        )

        // --- Mode scène : protection par présence.
        check(ScenePresence.isSceneProtected(0x01, 1000, 1000), "scène fraîche no-face")
        check(
            ScenePresence.isSceneProtected(0x0F, 1000, 1000 + ScenePresence.WINDOW_SECS),
            "scène à la limite de fenêtre"
        )
        check(
            !ScenePresence.isSceneProtected(0x0F, 1000, 1001 + ScenePresence.WINDOW_SECS),
            "scène expirée hors fenêtre"
        )
        check(!ScenePresence.isSceneProtected(0x02, 1000, 1000), "scène sans no-face")
        check(!ScenePresence.isSceneProtected(null, 1000, 1000), "scène sans signal")
        check(
            ScenePresence.mergeFlags(0x01, 1000, 0x02, 1005) == 0x03,
            "fusion scène : le plus protecteur gagne"
        )
        check(
            ScenePresence.mergeFlags(0x01, 1000, 0x02, 1000 + ScenePresence.WINDOW_SECS + 1) == 0x02,
            "fusion scène : vue périmée oubliée"
        )
        check(ScenePresence.mergeFlags(null, 0, 0x04, 1000) == 0x04, "fusion scène initiale")

        // --- Indicateur d'honneur : drapeaux frais + effets par drapeau.
        check(ScenePresence.freshFlags(0x0F, 1000, 1000) == 0x0F, "drapeaux frais présents")
        check(
            ScenePresence.freshFlags(0x0F, 1000, 1000 + ScenePresence.WINDOW_SECS) == 0x0F,
            "drapeaux frais à la limite de fenêtre"
        )
        check(
            ScenePresence.freshFlags(0x0F, 1000, 1001 + ScenePresence.WINDOW_SECS) == null,
            "drapeaux périmés = aucun signal"
        )
        check(ScenePresence.freshFlags(null, 1000, 1000) == null, "aucun signal = null")
        check(
            ScenePresence.freshFlags(0, 1000, 1000) == 0,
            "signal sans drapeau = 0, distinct de l'absence"
        )
        check(ScenePresence.honourEffects(0).isEmpty(), "aucun drapeau = aucun effet honoré")
        check(
            ScenePresence.honourEffects(0x01).size == 1 &&
                ScenePresence.honourEffects(0x01)[0].startsWith("no-face"),
            "effet no-face seul"
        )
        check(
            ScenePresence.honourEffects(0x0F).size == 4,
            "quatre drapeaux = quatre effets déclarés"
        )
        check(
            ScenePresence.honourEffects(0x0F).map { it.substringBefore(" :") } ==
                listOf("no-face", "no-voice", "no-identify", "no-retain"),
            "graduation déclarée dans l'ordre no-face → no-retain"
        )
        check(
            ScenePresence.honourEffects(0x02).none { it.startsWith("no-face") },
            "sans no-face, aucun flou déclaré"
        )

        return checks
    }
}

/** Point d'entrée hors Gradle : mêmes vérifications, compte affiché. */
fun main() {
    val count = PerimeterBleCodecChecks.runAll()
    println("PerimeterBleCodecChecks: $count vérifications OK")
}
