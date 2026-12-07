import SwiftUI

/// Écran principal macOS — le même flux que iOS (DESIGN.md §6),
/// en deux colonnes : à gauche le signal (interrupteur + drapeaux),
/// à droite la caméra simulée + le reçu. Raccourcis clavier :
/// ⌘⇧P activer/désactiver, ⌘1–4 chaque drapeau.
struct MacContentView: View {
    @EnvironmentObject var model: PerimeterModel
    @State private var showSignal = false

    var body: some View {
        HStack(alignment: .top, spacing: 20) {
            // Colonne gauche : le signal.
            VStack(alignment: .leading, spacing: 14) {
                HStack {
                    Image(systemName: model.isActive ? "shield.fill" : "shield.slash.fill")
                        .font(.title)
                        .foregroundStyle(model.isActive ? .green : .red)
                        .accessibilityHidden(true)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(model.statusText).font(.title3.bold())
                        Text("Réglé une fois. Silencieux par défaut.")
                            .font(.callout)
                            .foregroundStyle(.secondary)
                    }
                }

                Button {
                    withAnimation(.easeOut(duration: 0.15)) { model.isActive.toggle() }
                } label: {
                    Label(
                        model.isActive ? "Désactiver PERIMETER" : "Activer PERIMETER",
                        systemImage: model.isActive ? "shield.slash.fill" : "shield.fill"
                    )
                    .font(.headline)
                    .frame(maxWidth: .infinity, minHeight: 52)
                }
                .buttonStyle(.borderedProminent)
                .tint(model.isActive ? .orange : .green)
                .keyboardShortcut("p", modifiers: [.command, .shift])
                .accessibilityLabel(model.isActive ? "Désactiver PERIMETER" : "Activer PERIMETER")

                MacFlagRow(title: "Ne pas enregistrer mon visage", subtitle: "no-face — flouter en direct", isOn: $model.noFace)
                MacFlagRow(title: "Ne pas utiliser ma voix", subtitle: "no-voice", isOn: $model.noVoice)
                MacFlagRow(title: "Ne pas m'identifier", subtitle: "no-identify — pas de reconnaissance faciale", isOn: $model.noIdentify)
                MacFlagRow(title: "Ne rien retenir de moi", subtitle: "no-retain — rien stocké", isOn: $model.noRetain)

                Button {
                    model.doctorAllowed.toggle()
                } label: {
                    Label("Autoriser le médecin (1 h)", systemImage: "cross.case.fill")
                        .frame(maxWidth: .infinity, minHeight: 40)
                }
                .buttonStyle(.bordered)
                .tint(model.doctorAllowed ? .green : .secondary)

                Spacer()

                DisclosureGroup("Signal JSON envoyé (PERIMETER-1)") {
                    Text(model.signalJSON)
                        .font(.system(.caption, design: .monospaced))
                        .textSelection(.enabled)
                }
            }
            .frame(minWidth: 320)

            // Colonne droite : caméra simulée + reçu.
            VStack(spacing: 14) {
                CameraSimView(isActive: model.isActive, noFace: model.noFace)
                ReceiptView(receipt: model.receipt)
                Spacer()
            }
            .frame(minWidth: 300)
        }
        .padding(20)
        .navigationTitle("PERIMETER")
    }
}

/// Rangée de drapeau macOS, avec raccourci clavier affiché.
private struct MacFlagRow: View {
    let title: String
    let subtitle: String
    @Binding var isOn: Bool

    var body: some View {
        Toggle(isOn: $isOn) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.body)
                Text(subtitle).font(.caption).foregroundStyle(.secondary).monospaced()
            }
        }
        .toggleStyle(.switch)
        .padding(10)
        .background(Color(nsColor: .controlBackgroundColor))
        .clipShape(RoundedRectangle(cornerRadius: 10))
        // Pas de .keyboardShortcut ici : sur un Toggle, le raccourci
        // ne se déclenche pas de façon fiable. Les raccourcis ⌘1–4
        // passeront par un menu Commandes en v0.2 (voir README.md).
    }
}
