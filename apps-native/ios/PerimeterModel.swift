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

    /// Identifiant éphémère et pseudonyme — jamais un nom, jamais une photo.
    let subject = "ephemeral-ios-\(Int.random(in: 1000...9999))"

    // MARK: - Reçu (local, SPEC.md §9)

    /// Caméras vues / ont respecté / stockées. En démo simulée : 2 / 2 / 0
    /// quand PERIMETER est actif, 2 / 0 / 2 sinon.
    var receipt: (seen: Int, honoured: Int, stored: Int) {
        isActive ? (2, 2, 0) : (2, 0, 2)
    }

    var statusText: String { isActive ? "Protégé" : "Non protégé" }

    // MARK: - Signal JSON (PERIMETER-1, SPEC.md §3)

    /// Le JSON exact émis. Signature absente en v0.1 démo :
    /// un signal non signé est accepté, affiché « non vérifiable ».
    var signalJSON: String {
        """
        {
          "version": "PERIMETER-1",
          "subject": "\(subject)",
          "flags": {
            "no-face": \(noFace),
            "no-voice": \(noVoice),
            "no-identify": \(noIdentify),
            "no-retain": \(noRetain)
          },
          "allow": \(doctorAllowed ? "[{\\"scope\\": \\"doctor\\", \\"until\\": 1798765200}]" : "[]"),
          "expires_at": 1798765200,
          "issued_at": 1798761600,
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
