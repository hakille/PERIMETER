import SwiftUI

/// Point d'entrée de l'app iOS.
/// Cible : iOS 17+, Xcode 16+, Swift 5.9+. Aucune permission demandée
/// en v0.1 : la caméra est simulée, aucune photo n'est prise.
@main
struct PerimeterApp: App {
    @StateObject private var model = PerimeterModel()

    var body: some Scene {
        WindowGroup {
            ContentView()
                .environmentObject(model)
        }
    }
}
