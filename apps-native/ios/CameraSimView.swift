import SwiftUI
#if canImport(UIKit)
import UIKit
#elseif canImport(AppKit)
import AppKit
#endif

/// Vue caméra **simulée** : trois personnes dessinées (Léa, Marc, Sam).
/// Quand PERIMETER est actif et `no-face` aussi, Léa est floutée en
/// direct avec un cadre vert ; sinon elle est nette. Aucun visage réel
/// n'est reconnu, aucune photo n'est prise, aucune image n'est envoyée.
/// Partagée entre les cibles iOS et macOS.
struct CameraSimView: View {
    let isActive: Bool
    let noFace: Bool

    private var leaBlurred: Bool { isActive && noFace }

    private var cardBackground: Color {
        #if canImport(UIKit)
        Color(.secondarySystemBackground)
        #elseif canImport(AppKit)
        Color(nsColor: .controlBackgroundColor)
        #else
        Color.secondary.opacity(0.12)
        #endif
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            Label("Caméra de l'autre — café (démo simulée)", systemImage: "camera.fill")
                .font(.subheadline)
                .foregroundStyle(.secondary)

            ZStack {
                // Fond café.
                RoundedRectangle(cornerRadius: 14)
                    .fill(Color(red: 0.86, green: 0.92, blue: 0.98))
                    .frame(height: 220)
                HStack(spacing: 24) {
                    SimulatedPerson(name: "Léa", color: .blue, blurred: leaBlurred)
                    SimulatedPerson(name: "Marc", color: .red, blurred: false)
                    SimulatedPerson(name: "Sam", color: .green, blurred: false)
                }
                // Badge REC.
                Text("● REC")
                    .font(.caption.bold())
                    .foregroundStyle(.white)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 4)
                    .background(Color.black.opacity(0.75))
                    .clipShape(Capsule())
                    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
                    .padding(10)
            }

            Text("Démo simulée — aucun visage réel n'est reconnu, aucune photo n'est envoyée.")
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .padding()
        .background(cardBackground)
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .accessibilityLabel(
            leaBlurred
            ? "Caméra simulée : Léa est floutée, Marc et Sam sont visibles."
            : "Caméra simulée : tout le monde est visible, aucune protection active."
        )
    }
}

/// Une personne dessinée : cercle de tête, corps, étiquette.
/// `blurred` applique le flou natif SwiftUI sur le visage uniquement.
struct SimulatedPerson: View {
    let name: String
    let color: Color
    let blurred: Bool

    var body: some View {
        VStack(spacing: 6) {
            ZStack {
                Circle()
                    .fill(Color(red: 0.95, green: 0.78, blue: 0.61))
                    .frame(width: 56, height: 56)
                    .blur(radius: blurred ? 10 : 0)
                if blurred {
                    RoundedRectangle(cornerRadius: 8)
                        .stroke(Color.green, lineWidth: 3)
                        .frame(width: 62, height: 62)
                }
            }
            RoundedRectangle(cornerRadius: 10)
                .fill(color)
                .frame(width: 64, height: 56)
            Text(blurred ? "Personne inconnue" : name)
                .font(.caption.bold())
                .foregroundStyle(blurred ? .green : .primary)
            if blurred {
                Label("floutée — rien stocké", systemImage: "checkmark.shield.fill")
                    .font(.caption2)
                    .foregroundStyle(.green)
            }
        }
    }
}
