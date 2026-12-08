import SwiftUI
import Combine

/// État partagé de PERIMETER — le même modèle sur iOS, macOS et (en
/// logique) Android / Windows. Aucune donnée ne quitte l'appareil.
/// Le signal est persistant localement (UserDefaults) : réglé une fois.
final class PerimeterModel: ObservableObject {
    // MARK: - État

    /// PERIMETER activé ou non. Réglé une fois, silencieux par défaut.
    @Published var isActive: Bool = false {
        didSet { save() }
    }
    /// Les 4 drapeaux PERIMETER-1 (SPEC.md §4).
    @Published var noFace: Bool = true { didSet { save() } }
    @Published var noVoice: Bool = true { didSet { save() } }
    @Published var noIdentify: Bool = true { didSet { save() } }
    @Published var noRetain: Bool = true { didSet { save() } }
    /// Exception explicite, 1 h, jamais activée par défaut (SPEC.md §5).
    @Published var doctorAllowed: Bool = false { didSet { save() } }

    /// Identifiant éphémère 32 bits (SPEC-V2.md §2.4), tournant toutes les
    /// 15 minutes (`ephemeralIdRotationSecs = 900`). Jamais un nom ni une photo.
    @Published private(set) var ephemeralId: UInt32 = UInt32.random(in: UInt32.min...UInt32.max)
    @Published private(set) var ephemeralRotatedAt: Date = Date()

    /// Durée de rotation de l'`ephemeral_id` (15 minutes, SPEC-V2.md §2.4).
    static let ephemeralIdRotationSecs: TimeInterval = 15 * 60
    /// Durée de validité par défaut d'un signal (1 heure glissante).
    static let signalLifetimeSecs: Int = 3600

    /// Identifiant pseudonyme dérivé de l'`ephemeralId` courant.
    var subject: String {
        String(format: "ephemeral-ios-%08x", ephemeralId)
    }

    /// Fait tourner l'`ephemeralId` si 15 minutes se sont écoulées.
    func rotateEphemeralIdIfNeeded(now: Date = Date()) {
        if now.timeIntervalSince(ephemeralRotatedAt) >= Self.ephemeralIdRotationSecs {
            forceRotateEphemeralId(now: now)
        }
    }

    /// Force une rotation immédiate de l'`ephemeralId`.
    func forceRotateEphemeralId(now: Date = Date()) {
        ephemeralId = UInt32.random(in: UInt32.min...UInt32.max)
        ephemeralRotatedAt = now
    }

    // MARK: - Reçu (local, SPEC.md §9)

    /// Caméras vues / ont respecté / stockées. En démo simulée : 2 / 2 / 0
    /// quand PERIMETER est actif, 2 / 0 / 2 sinon.
    var receipt: (seen: Int, honoured: Int, stored: Int) {
        isActive ? (2, 2, 0) : (2, 0, 2)
    }

    var statusText: String { isActive ? "Protégé" : "Non protégé" }

    // MARK: - Signal JSON (PERIMETER-1, SPEC.md §3)

    /// Le JSON exact émis avec expiration dynamique (`now + 3600`).
    /// Signature absente tant que le pont UniFFI `perimeter-core` n'est pas
    /// branché : un signal non signé est accepté mais affiché « non vérifiable ».
    var signalJSON: String {
        let now = Int(Date().timeIntervalSince1970)
        let expiresAt = now + Self.signalLifetimeSecs
        let allowJSON = doctorAllowed
            ? "[{\"scope\": \"doctor\", \"until\": \(expiresAt)}]"
            : "[]"
        return """
        {
          "version": "PERIMETER-1",
          "subject": "\(subject)",
          "flags": {
            "no-face": \(noFace),
            "no-voice": \(noVoice),
            "no-identify": \(noIdentify),
            "no-retain": \(noRetain)
          },
          "allow": \(allowJSON),
          "expires_at": \(expiresAt),
          "issued_at": \(now),
          "signature": null
        }
        """
    }

    // MARK: - Persistance locale

    private let key = "perimeter.model.v1"

    init() { load() }

    private func save() {
        let dict: [String: Bool] = [
            "active": isActive, "noFace": noFace, "noVoice": noVoice,
            "noIdentify": noIdentify, "noRetain": noRetain,
            "doctor": doctorAllowed,
        ]
        UserDefaults.standard.set(dict, forKey: key)
    }

    private func load() {
        guard let dict = UserDefaults.standard.dictionary(forKey: key) as? [String: Bool] else { return }
        isActive = dict["active"] ?? false
        noFace = dict["noFace"] ?? true
        noVoice = dict["noVoice"] ?? true
        noIdentify = dict["noIdentify"] ?? true
        noRetain = dict["noRetain"] ?? true
        doctorAllowed = dict["doctor"] ?? false
    }
}
