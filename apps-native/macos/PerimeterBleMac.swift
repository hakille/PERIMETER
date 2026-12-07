import CoreBluetooth
import Foundation

/// PERIMETER-2 — diffusion BLE sur macOS (SPEC-V2.md §2).
///
/// Même format que iOS (`ios/PerimeterBle.swift`) : UUID de service
/// provisoire `50455249-4D45-5445-5200-000000000001`, charge utile
/// de 10 octets `[version 0x02, flags, expires_at LE, ephemeral_id LE]`.
/// Les deux fichiers doivent rester synchronisés ; le test de
/// référence est le test Rust `ble_encode_decode_round_trip` dans
/// `perimeter-core`.
///
/// État : **câblage, non testé sur un vrai Mac.** La radio, la
/// portée et le comportement en arrière-plan restent à mesurer
/// sur appareil réel. Aucune donnée personnelle n'est émise.
///
/// Différence macOS : l'app vit dans la barre de menus
/// (`MenuBarExtra`, voir `PerimeterMacApp.swift`) — l'annonce BLE
/// démarre / s'arrête avec l'interrupteur de la barre de menus,
/// et s'arrête quand l'app quitte (radio arrêtée = rien n'est émis).
enum PerimeterBleMac {
    static let serviceUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000001")
    static let advertisementVersion: UInt8 = 0x02
    static let payloadLength = 10

    static func payload(
        noFace: Bool, noVoice: Bool, noIdentify: Bool, noRetain: Bool,
        expiresAt: UInt32, ephemeralId: UInt32
    ) -> Data {
        var bytes = [UInt8](repeating: 0, count: payloadLength)
        bytes[0] = advertisementVersion
        bytes[1] = (noFace ? 0x01 : 0) | (noVoice ? 0x02 : 0)
            | (noIdentify ? 0x04 : 0) | (noRetain ? 0x08 : 0)
        bytes[2] = UInt8(expiresAt & 0xFF)
        bytes[3] = UInt8((expiresAt >> 8) & 0xFF)
        bytes[4] = UInt8((expiresAt >> 16) & 0xFF)
        bytes[5] = UInt8((expiresAt >> 24) & 0xFF)
        bytes[6] = UInt8(ephemeralId & 0xFF)
        bytes[7] = UInt8((ephemeralId >> 8) & 0xFF)
        bytes[8] = UInt8((ephemeralId >> 16) & 0xFF)
        bytes[9] = UInt8((ephemeralId >> 24) & 0xFF)
        return Data(bytes)
    }

    static func decode(_ data: Data) -> (flags: UInt8, expiresAt: UInt32, ephemeralId: UInt32)? {
        guard data.count == payloadLength, data[0] == advertisementVersion,
              data[1] & 0xF0 == 0 else { return nil }
        let expires = UInt32(data[2]) | (UInt32(data[3]) << 8)
            | (UInt32(data[4]) << 16) | (UInt32(data[5]) << 24)
        let ephemeral = UInt32(data[6]) | (UInt32(data[7]) << 8)
            | (UInt32(data[8]) << 16) | (UInt32(data[9]) << 24)
        return (data[1], expires, ephemeral)
    }
}

/// Émetteur / scanner BLE macOS. À brancher sur le modèle partagé
/// en v0.2.1. TODO (appareil réel requis) : mesurer la portée,
/// vérifier la rotation de l'`ephemeral_id` (15 min), ajouter la
/// lecture GATT du signal complet signé (SPEC-V2 §2.5), et oublier
/// chaque identifiant éphémère en fin de session (jamais journalisé).
final class PerimeterBleMacManager: NSObject, ObservableObject {
    @Published private(set) var isAdvertising = false
    @Published private(set) var lastSeenFlags: UInt8?

    private var peripheralManager: CBPeripheralManager?
    private var centralManager: CBCentralManager?
    private var pendingPayload: Data?

    func startAdvertising(payload: Data) {
        pendingPayload = payload
        if peripheralManager == nil {
            peripheralManager = CBPeripheralManager(delegate: self, queue: nil)
        }
        publishIfReady()
        if centralManager == nil {
            centralManager = CBCentralManager(delegate: self, queue: nil)
        }
    }

    func stopAdvertising() {
        peripheralManager?.stopAdvertising()
        centralManager?.stopScan()
        isAdvertising = false
        pendingPayload = nil
    }

    private func publishIfReady() {
        guard let manager = peripheralManager,
              manager.state == .poweredOn,
              let payload = pendingPayload else { return }
        manager.startAdvertising([
            CBAdvertisementDataServiceUUIDsKey: [PerimeterBleMac.serviceUUID],
            CBAdvertisementDataServiceDataKey: [PerimeterBleMac.serviceUUID: payload],
        ])
        isAdvertising = true
    }
}

extension PerimeterBleMacManager: CBPeripheralManagerDelegate {
    func peripheralManagerDidUpdateState(_ peripheral: CBPeripheralManager) {
        if peripheral.state == .poweredOn { publishIfReady() }
    }
}

extension PerimeterBleMacManager: CBCentralManagerDelegate {
    func centralManagerDidUpdateState(_ central: CBCentralManager) {
        guard central.state == .poweredOn else { return }
        central.scanForPeripherals(
            withServices: [PerimeterBleMac.serviceUUID],
            options: [CBCentralManagerScanOptionAllowDuplicatesKey: false]
        )
    }

    func centralManager(
        _ central: CBCentralManager,
        didDiscover peripheral: CBPeripheral,
        advertisementData: [String: Any],
        rssi RSSI: NSNumber
    ) {
        guard let services = advertisementData[CBAdvertisementDataServiceDataKey]
                as? [CBUUID: Data],
              let payload = services[PerimeterBleMac.serviceUUID],
              let decoded = PerimeterBleMac.decode(payload) else { return }
        lastSeenFlags = decoded.flags
    }
}
