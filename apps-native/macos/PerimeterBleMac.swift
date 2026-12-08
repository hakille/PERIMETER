import CoreBluetooth
import Foundation

/// PERIMETER-2 — diffusion BLE et lecture GATT sur macOS (SPEC-V2.md §2, SPEC-GATT.md).
///
/// Même protocole que iOS (`../ios/PerimeterBle.swift`) et `perimeter-core` :
/// - Service UUID provisoire : `50455249-4D45-5445-5200-000000000001`
/// - Caractéristique GATT signal : `...0002` (Read, u16 LE + JSON UTF-8, ≤ 512 o)
/// - Caractéristique GATT reçu : `...0003` (Read, u16 LE + JSON UTF-8, ≤ 512 o)
/// - Annonce BLE 10 octets : `[0x02, flags, expires_at LE u32, ephemeral_id LE u32]`
///
/// État : **câblage protocole v0.6.0, NON TESTÉ sur un vrai Mac.**
/// La radio, la portée, les lectures GATT et le comportement en barre de menus
/// restent à tester sur matériel macOS réel (voir `docs/guides/TEST-PHONE.md`).
///
/// NOTE CRITIQUE APPLE COREBLUETOOTH :
/// `CBPeripheralManager.startAdvertising(_:)` **ignore silencieusement**
/// `CBAdvertisementDataServiceDataKey` sur macOS comme sur iOS. En émission,
/// le Mac annonce l'UUID de service `...0001` et sert le signal complet sur la
/// caractéristique GATT Read `...0002` (`CBMutableService`). En réception
/// (`CBCentralManager`), il lit aussi les 10 octets `ServiceData` émis par un
/// appareil Android / Linux / badge BLE.
enum PerimeterBleMac {
    static let serviceUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000001")
    static let gattSignalCharUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000002")
    static let gattReceiptCharUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000003")

    static let advertisementVersion: UInt8 = 0x02
    static let payloadLength = 10
    static let gattMaxPayloadBytes = 512
    static let gattSessionTimeoutSecs: TimeInterval = 5
    static let ephemeralIdRotationSecs: TimeInterval = 900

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

    /// Décode une charge utile BLE de 10 octets en copiant en `[UInt8]` pour
    /// éviter tout crash d'indexation sur un `Data` tranché (`startIndex != 0`).
    static func decode(_ data: Data) -> (flags: UInt8, expiresAt: UInt32, ephemeralId: UInt32)? {
        let bytes = [UInt8](data)
        guard bytes.count == payloadLength,
              bytes[0] == advertisementVersion,
              bytes[1] & 0xF0 == 0 else { return nil }
        let expires = UInt32(bytes[2]) | (UInt32(bytes[3]) << 8)
            | (UInt32(bytes[4]) << 16) | (UInt32(bytes[5]) << 24)
        let ephemeral = UInt32(bytes[6]) | (UInt32(bytes[7]) << 8)
            | (UInt32(bytes[8]) << 16) | (UInt32(bytes[9]) << 24)
        return (bytes[1], expires, ephemeral)
    }

    static func isExpired(expiresAt: UInt32, nowUnix: UInt64 = UInt64(Date().timeIntervalSince1970)) -> Bool {
        nowUnix > UInt64(expiresAt)
    }

    /// Encode un JSON au format GATT `[u16 LE len][UTF-8 JSON]`, ≤ 512 octets.
    static func encodeGattPayload(_ json: String) -> Data? {
        let utf8 = [UInt8](json.utf8)
        guard !utf8.isEmpty, utf8.count + 2 <= gattMaxPayloadBytes else { return nil }
        let len = UInt16(utf8.count)
        var out = [UInt8]()
        out.reserveCapacity(utf8.count + 2)
        out.append(UInt8(len & 0xFF))
        out.append(UInt8((len >> 8) & 0xFF))
        out.append(contentsOf: utf8)
        return Data(out)
    }

    /// Décode une charge GATT `[u16 LE len][UTF-8 JSON]`.
    static func decodeGattPayload(_ data: Data) -> String? {
        let bytes = [UInt8](data)
        guard bytes.count >= 2 else { return nil }
        let declared = Int(UInt16(bytes[0]) | (UInt16(bytes[1]) << 8))
        guard declared > 0,
              declared + 2 <= gattMaxPayloadBytes,
              bytes.count == declared + 2 else { return nil }
        return String(bytes: bytes[2...], encoding: .utf8)
    }
}

/// Émetteur GATT / scanner BLE macOS — **NON TESTÉ sur un vrai Mac.**
/// TODO (Mac réel requis) : mesurer la portée, vérifier la lecture GATT `...0002`
/// sans appairage (< 5 s), vérifier la rotation 15 min de l'`ephemeral_id`, et
/// oublier chaque identifiant éphémère en fin de session (jamais journalisé).
final class PerimeterBleMacManager: NSObject, ObservableObject {
    @Published private(set) var isAdvertising = false
    @Published private(set) var lastSeenFlags: UInt8?

    private var peripheralManager: CBPeripheralManager?
    private var centralManager: CBCentralManager?
    private var signalCharacteristic: CBMutableCharacteristic?
    private var pendingSignalJSON: String?
    private var gattServiceRegistered = false

    func startAdvertising(signalJSON: String) {
        pendingSignalJSON = signalJSON
        if peripheralManager == nil {
            peripheralManager = CBPeripheralManager(delegate: self, queue: nil)
        }
        publishIfReady()
        if centralManager == nil {
            centralManager = CBCentralManager(delegate: self, queue: nil)
        }
    }

    func updateSignalJSON(_ signalJSON: String) {
        pendingSignalJSON = signalJSON
    }

    func stopAdvertising() {
        peripheralManager?.stopAdvertising()
        peripheralManager?.removeAllServices()
        centralManager?.stopScan()
        gattServiceRegistered = false
        signalCharacteristic = nil
        isAdvertising = false
        pendingSignalJSON = nil
    }

    private func publishIfReady() {
        guard let manager = peripheralManager,
              manager.state == .poweredOn,
              pendingSignalJSON != nil else { return }

        if !gattServiceRegistered {
            let characteristic = CBMutableCharacteristic(
                type: PerimeterBleMac.gattSignalCharUUID,
                properties: [.read],
                value: nil,
                permissions: [.readable]
            )
            let service = CBMutableService(type: PerimeterBleMac.serviceUUID, primary: true)
            service.characteristics = [characteristic]
            signalCharacteristic = characteristic
            manager.add(service)
            gattServiceRegistered = true
        }

        // CoreBluetooth ignore CBAdvertisementDataServiceDataKey en émission :
        // on annonce l'UUID de service et on sert le signal via GATT `...0002`.
        manager.startAdvertising([
            CBAdvertisementDataServiceUUIDsKey: [PerimeterBleMac.serviceUUID],
        ])
        isAdvertising = true
    }
}

extension PerimeterBleMacManager: CBPeripheralManagerDelegate {
    func peripheralManagerDidUpdateState(_ peripheral: CBPeripheralManager) {
        if peripheral.state == .poweredOn {
            publishIfReady()
        } else {
            isAdvertising = false
        }
    }

    func peripheralManager(_ peripheral: CBPeripheralManager, didReceiveRead request: CBATTRequest) {
        guard request.characteristic.uuid == PerimeterBleMac.gattSignalCharUUID,
              let json = pendingSignalJSON,
              let framed = PerimeterBleMac.encodeGattPayload(json) else {
            peripheral.respond(to: request, withResult: .attributeNotFound)
            return
        }
        if request.offset > framed.count {
            peripheral.respond(to: request, withResult: .invalidOffset)
            return
        }
        request.value = framed.subdata(in: request.offset..<framed.count)
        peripheral.respond(to: request, withResult: .success)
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
              let decoded = PerimeterBleMac.decode(payload),
              !PerimeterBleMac.isExpired(expiresAt: decoded.expiresAt) else { return }
        lastSeenFlags = decoded.flags
    }
}
