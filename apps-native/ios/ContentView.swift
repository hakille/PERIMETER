import SwiftUI

/// Écran principal iOS — la même structure que DESIGN.md §6 :
/// état, grand interrupteur, 4 drapeaux, médecin, caméra simulée,
/// reçu, signal JSON. Aucun écran d'inscription, aucun compte.
struct ContentView: View {
    @EnvironmentObject var model: PerimeterModel
    @State private var showSignal = false

    var body: some View {
        NavigationStack {
            ScrollView {
                VStack(spacing: 16) {
                    // 1. État
                    HStack {
                        Image(systemName: model.isActive ? "shield.fill" : "shield.slash.fill")
                            .font(.title2)
                            .foregroundStyle(model.isActive ? .green : .red)
                            .accessibilityHidden(true)
                        VStack(alignment: .leading, spacing: 2) {
                            Text(model.statusText)
                                .font(.headline)
                            Text(model.isActive
                                 ? "Les caméras qui te croisent te floutent en direct."
                                 : "Aucune protection active : les caméras enregistrent.")
                                .font(.subheadline)
                                .foregroundStyle(.secondary)
                        }
                        Spacer()
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground))
                    .clipShape(RoundedRectangle(cornerRadius: 12))

                    // 2. Grand interrupteur — seule action principale.
                    Button {
                        withAnimation(.easeOut(duration: 0.15)) {
                            model.isActive.toggle()
                        }
                    } label: {
                        Label(
                            model.isActive ? "Désactiver PERIMETER" : "Activer PERIMETER",
                            systemImage: model.isActive ? "shield.slash.fill" : "shield.fill"
                        )
                        .font(.headline)
                        .frame(maxWidth: .infinity, minHeight: 56)
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(model.isActive ? .orange : .green)
                    .accessibilityLabel(model.isActive ? "Désactiver PERIMETER" : "Activer PERIMETER")
                    .accessibilityHint("Active ou coupe la diffusion du signal « ne me capte pas ».")

                    // 3. Les 4 drapeaux.
                    VStack(spacing: 8) {
                        FlagRow(
                            title: "Ne pas enregistrer mon visage",
                            subtitle: "no-face — flouter en direct",
                            isOn: $model.noFace
                        )
                        FlagRow(
                            title: "Ne pas utiliser ma voix",
                            subtitle: "no-voice",
                            isOn: $model.noVoice
                        )
                        FlagRow(
                            title: "Ne pas m'identifier",
                            subtitle: "no-identify — pas de reconnaissance faciale",
                            isOn: $model.noIdentify
                        )
                        FlagRow(
                            title: "Ne rien retenir de moi",
                            subtitle: "no-retain — rien stocké",
                            isOn: $model.noRetain
                        )
                    }

                    // 4. Exception médecin, 1 h.
                    Button {
                        model.doctorAllowed.toggle()
                    } label: {
                        Label("Autoriser le médecin (1 h)", systemImage: "cross.case.fill")
                            .font(.subheadline)
                            .frame(maxWidth: .infinity, minHeight: 44)
                    }
                    .buttonStyle(.bordered)
                    .tint(model.doctorAllowed ? .green : .secondary)
                    .accessibilityLabel("Autoriser le médecin pendant une heure")

                    // 5. Vue caméra simulée.
                    CameraSimView(isActive: model.isActive, noFace: model.noFace)

                    // 6. Reçu local.
                    ReceiptView(receipt: model.receipt)

                    // 7. Signal JSON (repliable).
                    DisclosureGroup("Signal JSON envoyé (PERIMETER-1)") {
                        Text(model.signalJSON)
                            .font(.system(.caption, design: .monospaced))
                            .textSelection(.enabled)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                    .padding()
                    .background(Color(.secondarySystemBackground))
                    .clipShape(RoundedRectangle(cornerRadius: 12))
                }
                .padding(16)
            }
            .navigationTitle("PERIMETER")
            .navigationBarTitleDisplayMode(.large)
        }
    }
}

/// Une rangée de drapeau : titre français, sous-titre avec le nom
/// du drapeau en code, interrupteur natif à droite (≥ 44 pt de cible).
struct FlagRow: View {
    let title: String
    let subtitle: String
    @Binding var isOn: Bool

    var body: some View {
        Toggle(isOn: $isOn) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.body)
                Text(subtitle)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .monospaced()
            }
        }
        .padding(12)
        .background(Color(.secondarySystemBackground))
        .clipShape(RoundedRectangle(cornerRadius: 12))
        .accessibilityLabel("\(title), \(isOn ? "activé" : "désactivé")")
    }
}

#Preview {
    ContentView().environmentObject(PerimeterModel())
}
