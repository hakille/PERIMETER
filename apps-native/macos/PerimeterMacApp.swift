import SwiftUI

/// Point d'entrée macOS. Même modèle que iOS (`PerimeterModel.swift`,
/// partagé — copier le fichier dans la cible macOS).
/// Cible : macOS 14+, Xcode 16+, Swift 5.9+.
@main
struct PerimeterMacApp: App {
    @StateObject private var model = PerimeterModel()
    @Environment(\.openWindow) private var openWindow

    var body: some Scene {
        // Fenêtre principale : le même flux que sur iOS, adapté au bureau.
        WindowGroup(id: "main") {
            MacContentView()
                .environmentObject(model)
                .frame(minWidth: 680, minHeight: 560)
        }
        .windowResizability(.contentSize)

        // Barre de menus : l'état PERIMETER, visible en un coup d'œil,
        // sans ouvrir la fenêtre. C'est là que PERIMETER doit vivre :
        // silencieux, en arrière-plan, comme un réglage système.
        MenuBarExtra {
            Button(model.isActive ? "Désactiver PERIMETER" : "Activer PERIMETER") {
                model.isActive.toggle()
            }
            .keyboardShortcut("p", modifiers: [.command, .shift])
            Divider()
            Text(model.isActive
                 ? "Signal émis — les caméras qui l'honorent protègent la scène."
                 : "Non protégé — les caméras enregistrent.")
            Button("Ouvrir PERIMETER…") {
                openWindow(id: "main")
                NSApp.activate(ignoringOtherApps: true)
            }
            Divider()
            Button("Quitter") { NSApp.terminate(nil) }
                .keyboardShortcut("q")
        } label: {
            Label(
                "PERIMETER",
                systemImage: model.isActive ? "shield.fill" : "shield.slash.fill"
            )
        }
    }
}
