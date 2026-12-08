import CoreBluetooth
import Foundation

/// PERIMETER-2 — diffusion BLE et lecture GATT sur iOS (SPEC-V2.md §2, SPEC-GATT.md).
///
/// État : **câblage protocole v0.6.0, NON TESTÉ sur un vrai iPhone.**
/// Ce fichier vise Xcode 16+ (iOS 17+) mais n'a jamais tourné sur matériel
/// physique : la radio, les permissions, le comportement en arrière-plan,
/// la portée et les lectures GATT restent à tester sur deux appareils réels
/// (voir `docs/guides/TEST-PHONE.md`).
///
/// NOTE CRITIQUE APPLE COREBLUETOOTH :
/// `CBPeripheralManager.startAdvertising(_:)` **ignore silencieusement**
/// `CBAdvertisementDataServiceDataKey` sur iOS et macOS (documentation Apple :
/// seules les clés `CBAdvertisementDataServiceUUIDsKey` et
/// `CBAdvertisementDataLocalNameKey` sont honorées en émission).
/// Conséquence :
/// - Un iPhone en réception (`CBCentralManager`) **peut** lire les 10 octets
///   `ServiceData` émis par un appareil Android / Linux / badge BLE.
/// - Un iPhone en émission (`CBPeripheralManager`) annonce l'UUID de service
///   `...0001` et sert le signal complet sur la caractéristique GATT en lecture
///   seule `...0002` (`CBMutableService` / `CBMutableCharacteristic`, SPEC-GATT.md).
///
/// Aucune donnée personnelle n'est émise : charge utile BLE de 10 octets
/// (version 0x02, 4 bits de drapeaux, expiration u32 LE, identifiant éphémère
/// tournant toutes les 15 minutes) — jamais de nom, de photo ni d'adresse MAC
/// statique.
///
/// UUIDs PROVISOIRES (SPEC-V2.md §2.1, SPEC-GATT.md §2.1) : non attribués par
/// le Bluetooth SIG, à valider avant standardisation.
enum PerimeterBle {
    /// UUID de service PERIMETER-2 (provisoire).
    static let serviceUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000001")
    /// Caractéristique GATT « signal complet » en lecture seule (SPEC-GATT.md §2.1).
    static let gattSignalCharUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000002")
    /// Caractéristique GATT « reçu v2 » en lecture seule (SPEC-GATT.md §2.1).
    static let gattReceiptCharUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000003")

    /// Version de l'annonce BLE (octet 0). Toute autre valeur = ignorée.
    static let advertisementVersion: UInt8 = 0x02
    /// Taille exacte de la charge utile BLE (SPEC-V2.md §2.2).
    static let payloadLength = 10
    /// Taille maximale d'une charge GATT (2 octets longueur u16 LE + JSON UTF-8).
    static let gattMaxPayloadBytes = 512
    /// Durée maximale d'une session GATT en secondes (SPEC-GATT.md §3).
    static let gattSessionTimeoutSecs: TimeInterval = 5
    /// Durée avant rotation de l'`ephemeral_id` en secondes (15 minutes).
    static let ephemeralIdRotationSecs: TimeInterval = 900

    /// Construit la charge utile BLE de 10 octets, ordre fixe :
    /// `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
    /// Identique à `BleAdvertisement::encode` dans `perimeter-core`.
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

    /// Décode une charge utile BLE de 10 octets. `nil` si : taille ≠ 10,
    /// version ≠ 0x02, ou bit réservé (4–7) à 1.
    /// Copie en `[UInt8]` pour éviter le piège d'indexation sur `Data` tranché
    /// (`startIndex != 0`).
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

    /// `true` si l'annonce est expirée à l'instant `nowUnix`.
    static func isExpired(expiresAt: UInt32, nowUnix: UInt64 = UInt64(Date().timeIntervalSince1970)) -> Bool {
        nowUnix > UInt64(expiresAt)
    }

    /// Encode un JSON (signal ou reçu) au format GATT (SPEC-GATT.md §2.2) :
    /// `[0..2]` longueur u16 petit-boutiste + `[2..]` JSON UTF-8, max 512 octets.
    /// Retourne `nil` si vide ou > `gattMaxPayloadBytes`.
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
    /// Rejette les charges < 2 octets, > 512 octets, tronquées ou non UTF-8.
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

/// Émetteur GATT / scanner BLE iOS — **NON TESTÉ sur iPhone physique.**
///
/// TODO (iPhone physique requis) :
/// 1. Mesurer la portée de l'annonce `serviceUUID` à 2–3 m et le comportement
///    en arrière-plan (zone overflow CoreBluetooth).
/// 2. Vérifier la lecture de la caractéristique GATT `...0002` depuis un
///    scanner Android/iOS/Linux sans appairage (< 5 s, SPEC-GATT.md §3).
/// 3. Brancher la rotation automatique 15 min de l'`ephemeralId` et vérifier
///    qu'aucun identifiant éphémère n'est jamais journalisé.
final class PerimeterBleManager: NSObject, ObservableObject {
    @Published private(set) var isAdvertising = false
    @Published private(set) var lastSeenFlags: UInt8?

    private var peripheralManager: CBPeripheralManager?
    private var centralManager: CBCentralManager?
    private var signalCharacteristic: CBMutableCharacteristic?
    private var pendingSignalJSON: String?
    private var gattServiceRegistered = false

    override init() {
        super.init()
        // Les managers sont créés à la demande (start), pas au lancement :
        // PERIMETER ne touche pas à la radio tant que l'utilisateur ne l'a
        // pas activé.
    }

    /// Démarre l'annonce BLE (UUID `...0001`) et publie le service GATT Read
    /// (`...0002`) portant le signal JSON complet (SPEC-GATT.md).
    /// Nécessite `NSBluetoothAlwaysUsageDescription` dans Info.plist.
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

    /// Met à jour le signal servi par la caractéristique GATT `...0002`
    /// (par exemple lors d'un changement de drapeau ou de rotation 15 min).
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
            // SPEC-GATT.md §2.3 : Read uniquement, sans appairage ni chiffrement.
            // Valeur nil => lecture dynamique via peripheralManager(_:didReceiveRead:).
            let characteristic = CBMutableCharacteristic(
                type: PerimeterBle.gattSignalCharUUID,
                properties: [.read],
                value: nil,
                permissions: [.readable]
            )
            let service = CBMutableService(type: PerimeterBle.serviceUUID, primary: true)
            service.characteristics = [characteristic]
            signalCharacteristic = characteristic
            manager.add(service)
            gattServiceRegistered = true
        }

        // CoreBluetooth n'honore pas CBAdvertisementDataServiceDataKey en émission :
        // on annonce uniquement l'UUID de service, et le scanner lit `...0002` en GATT.
        manager.startAdvertising([
            CBAdvertisementDataServiceUUIDsKey: [PerimeterBle.serviceUUID],
        ])
        isAdvertising = true
    }
}

extension PerimeterBleManager: CBPeripheralManagerDelegate {
    func peripheralManagerDidUpdateState(_ peripheral: CBPeripheralManager) {
        if peripheral.state == .poweredOn {
            publishIfReady()
        } else {
            isAdvertising = false
        }
    }

    func peripheralManager(_ peripheral: CBPeripheralManager, didReceiveRead request: CBATTRequest) {
        guard request.characteristic.uuid == PerimeterBle.gattSignalCharUUID,
              let json = pendingSignalJSON,
              let framed = PerimeterBle.encodeGattPayload(json) else {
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

extension PerimeterBleManager: CBCentralManagerDelegate {
    func centralManagerDidUpdateState(_ central: CBCentralManager) {
        guard central.state == .poweredOn else { return }
        central.scanForPeripherals(
            withServices: [PerimeterBle.serviceUUID],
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
              let payload = services[PerimeterBle.serviceUUID],
              let decoded = PerimeterBle.decode(payload),
              !PerimeterBle.isExpired(expiresAt: decoded.expiresAt) else { return }
        // Règle d'or (SPEC.md §4) : en cas de doute, on respecte le drapeau le
        // plus protecteur. L'ephemeral_id n'est jamais stocké ni journalisé.
        lastSeenFlags = decoded.flags
    }
}
