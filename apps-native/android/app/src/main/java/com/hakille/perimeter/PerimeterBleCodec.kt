package com.hakille.perimeter

import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.UUID

/**
 * Codec PERIMETER-2 **pur JVM** (aucun import Android) : annonce BLE de
 * 10 octets (SPEC-V2.md §2.2), charge GATT (SPEC-GATT.md §2.2) et règle
 * « mode scène / protection par présence » v1.
 *
 * Il est séparé de `PerimeterBle.kt` (radio Android) pour être compilé et
 * testé hors appareil : voir `app/src/test/.../PerimeterBleCodecTest.kt`.
 *
 * BUDGET 31 OCTETS (annonce BLE legacy) — format exact émis :
 * - Paquet primaire (31 octets exacts) :
 *   drapeaux BLE ajoutés par Android (3 o : longueur + type 0x01 + valeur)
 *   + structure Service Data 128 bits (28 o : longueur 1 o + type 0x21 1 o
 *   + UUID de service 16 o + charge utile PERIMETER-2 10 o).
 * - Réponse de scan (scan response, 18 octets) :
 *   structure liste d'UUID 128 bits complète (longueur 1 o + type 0x07 1 o
 *   + UUID de service 16 o). Elle rend l'annonce filtrable par UUID sans
 *   dupliquer l'UUID dans le paquet primaire.
 * - Ni nom d'appareil, ni puissance TX : les inclure dépasserait 31 o.
 *
 * Écart documenté avec l'estimation du pilote Paris (49 octets) : ce chiffre
 * supposait liste d'UUID (18 o) **et** service data (28 o) **et** drapeaux
 * (3 o) dans le même paquet primaire. Le format ci-dessus met la liste
 * d'UUID dans la réponse de scan : chaque paquet reste ≤ 31 o, sans
 * changer ni l'UUID ni la charge utile de la spec.
 *
 * UUIDs PROVISOIRES (SPEC-V2.md §2.1, SPEC-GATT.md §2.1) : non attribués
 * par le Bluetooth SIG, à valider avant standardisation.
 */
object PerimeterBle {
    /** UUID de service PERIMETER-2 (provisoire). */
    val SERVICE_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000001")
    /** Caractéristique GATT « signal complet » en lecture seule (SPEC-GATT.md §2.1). */
    val GATT_SIGNAL_CHAR_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000002")
    /** Caractéristique GATT « reçu v2 » (SPEC-GATT.md §2.1) — non servie en v1 Android. */
    val GATT_RECEIPT_CHAR_UUID: UUID = UUID.fromString("50455249-4D45-5445-5200-000000000003")

    /** Version de l'annonce BLE (octet 0). Toute autre valeur = ignorée. */
    const val ADVERTISEMENT_VERSION: Byte = 0x02
    /** Taille exacte de la charge utile BLE (SPEC-V2.md §2.2). */
    const val PAYLOAD_LENGTH = 10
    /** Taille maximale d'une charge GATT (2 octets u16 LE + JSON UTF-8). */
    const val GATT_MAX_PAYLOAD_BYTES = 770
    /** Durée maximale d'une session GATT en secondes (SPEC-GATT.md §3). */
    const val GATT_SESSION_TIMEOUT_SECS = 5L
    /** Durée de rotation de l'`ephemeral_id` en secondes (15 minutes). */
    const val EPHEMERAL_ID_ROTATION_SECS = 900L
    /** Durée de vie du signal émis, en secondes (1 heure). */
    const val SIGNAL_LIFETIME_SECS = 3600L

    // --- Budget d'annonce legacy (voir en-tête du fichier) ---
    /** Limite d'un paquet d'annonce BLE legacy. */
    const val LEGACY_ADVERTISEMENT_MAX_BYTES = 31
    /** Drapeaux BLE ajoutés par Android dans le paquet primaire. */
    const val PRIMARY_FLAGS_BYTES = 3
    /** Structure Service Data 128 bits : 1 (longueur) + 1 (type 0x21) + 16 (UUID) + 10 (charge). */
    const val PRIMARY_SERVICE_DATA_BYTES = 1 + 1 + 16 + PAYLOAD_LENGTH
    /** Taille totale du paquet primaire émis : 31 octets exacts. */
    const val PRIMARY_PACKET_BYTES = PRIMARY_FLAGS_BYTES + PRIMARY_SERVICE_DATA_BYTES
    /** Taille de la réponse de scan : 1 (longueur) + 1 (type 0x07) + 16 (UUID). */
    const val SCAN_RESPONSE_BYTES = 1 + 1 + 16

    // --- Bits de drapeaux (SPEC-V2.md §2.2) ---
    const val FLAG_NO_FACE = 0x01
    const val FLAG_NO_VOICE = 0x02
    const val FLAG_NO_IDENTIFY = 0x04
    const val FLAG_NO_RETAIN = 0x08

    /** Octet de drapeaux à partir des 4 réglages. Bits 4–7 toujours à 0. */
    fun flagsByte(
        noFace: Boolean, noVoice: Boolean, noIdentify: Boolean, noRetain: Boolean
    ): Int =
        (if (noFace) FLAG_NO_FACE else 0) or (if (noVoice) FLAG_NO_VOICE else 0) or
            (if (noIdentify) FLAG_NO_IDENTIFY else 0) or (if (noRetain) FLAG_NO_RETAIN else 0)

    /**
     * Construit la charge utile BLE de 10 octets, ordre fixe :
     * `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
     * Identique à `BleAdvertisement::encode` dans `perimeter-core`.
     */
    fun payload(
        noFace: Boolean, noVoice: Boolean, noIdentify: Boolean, noRetain: Boolean,
        expiresAt: UInt, ephemeralId: UInt
    ): ByteArray =
        payload(flagsByte(noFace, noVoice, noIdentify, noRetain), expiresAt, ephemeralId)

    /** Variante à partir de l'octet de drapeaux déjà calculé. */
    fun payload(flags: Int, expiresAt: UInt, ephemeralId: UInt): ByteArray {
        require(flags and 0xF0 == 0) { "bits réservés 4-7 doivent valoir 0" }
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
     * `[0..2]` longueur u16 petit-boutiste + `[2..]` JSON UTF-8, max 770 octets.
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
     * Rejette les charges < 2 octets, > 770 octets ou tronquées.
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
 * Mode scène v1 — protection par présence, jamais par personne.
 *
 * Sémantique décidée pour la v1 (doctrine anti-abus du 2026-12-14) : le
 * récepteur ne cherche pas *qui* émet dans la scène ; dès qu'un signal
 * PERIMETER valide et non expiré est présent à proximité, l'effet
 * s'applique à la scène entière (tous les visages détectés sont floutés,
 * y compris ceux de personnes consentantes). On borne l'effet (portée,
 * durée, réversibilité, déclaration), jamais l'émetteur : aucun compte,
 * aucune identité, aucun quorum. L'`ephemeral_id` vu n'est ni stocké ni
 * journalisé : seuls les drapeaux agrégés et l'instant de dernière vue
 * vivent en mémoire, le temps de la fenêtre de présence.
 *
 * Transparence : un récepteur qui honore le déclare — [honourEffects]
 * dit, drapeau par drapeau, ce qui serait honoré et pourquoi, pour que
 * l'app affiche sobrement qu'elle floute la scène (ou non) et pour quel
 * drapeau. Jamais un vague « protégé ».
 */
object ScenePresence {
    /** Fenêtre de présence : au-delà sans nouvelle annonce, le signal n'est plus présent. */
    const val WINDOW_SECS = 15L

    /**
     * Fusionne les drapeaux d'une annonce fraîche avec ceux déjà vus :
     * règle d'or (SPEC.md §4), le drapeau le plus protecteur gagne (OU
     * logique) tant que la vue précédente est dans la fenêtre ; sinon on
     * repart des seuls drapeaux nouveaux.
     */
    fun mergeFlags(
        previousFlags: Int?, previousSeenAtUnix: Long,
        newFlags: Int, nowUnix: Long
    ): Int =
        if (previousFlags != null && nowUnix - previousSeenAtUnix in 0..WINDOW_SECS) {
            previousFlags or newFlags
        } else {
            newFlags
        }

    /** `true` si un signal « no-face » frais demande le flou de la scène. */
    fun isSceneProtected(flags: Int?, lastSeenAtUnix: Long, nowUnix: Long): Boolean =
        flags != null &&
            (flags and PerimeterBle.FLAG_NO_FACE) != 0 &&
            nowUnix - lastSeenAtUnix in 0..WINDOW_SECS

    /**
     * Drapeaux agrégés encore frais, ou `null` si aucun signal n'est
     * présent dans la fenêtre. Un signal frais sans aucun drapeau rend
     * `0` (présent, mais rien n'est demandé) — à ne pas confondre avec
     * l'absence de signal.
     */
    fun freshFlags(flags: Int?, lastSeenAtUnix: Long, nowUnix: Long): Int? =
        if (flags != null && nowUnix - lastSeenAtUnix in 0..WINDOW_SECS) flags else null

    /**
     * Effets honorés, un par drapeau présent, dans l'ordre de graduation
     * de la doctrine : `no-face` réversible, `no-voice`, `no-identify`
     * absolu, `no-retain` le plus fort (il peut empêcher une preuve
     * d'exister). Sert à l'indicateur d'honneur : l'app déclare ce
     * qu'elle ferait, drapeau par drapeau, sans savoir qui émet.
     */
    fun honourEffects(flags: Int): List<String> = buildList {
        if (flags and PerimeterBle.FLAG_NO_FACE != 0) {
            add("no-face : flouter tous les visages de la scène (réversible)")
        }
        if (flags and PerimeterBle.FLAG_NO_VOICE != 0) {
            add("no-voice : ne pas utiliser les voix de la scène")
        }
        if (flags and PerimeterBle.FLAG_NO_IDENTIFY != 0) {
            add("no-identify : n'identifier personne (absolu)")
        }
        if (flags and PerimeterBle.FLAG_NO_RETAIN != 0) {
            add("no-retain : ne rien stocker (le plus fort : peut empêcher une preuve)")
        }
    }
}
