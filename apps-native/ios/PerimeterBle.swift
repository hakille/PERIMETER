import CoreBluetooth
import Foundation

/// PERIMETER-2 — diffusion BLE (SPEC-V2.md §2).
///
/// État : **câblage, non testé sur un vrai appareil.**
/// Ce fichier compile dans Xcode 16+ (iOS 17+) mais n'a jamais
/// tourné sur un iPhone : la radio, les permissions et la portée
/// restent à tester sur appareil réel (voir TODO ci-dessous).
/// Aucune donnée personnelle n'est émise : la charge utile fait
/// 10 octets (version, 4 bits de drapeaux, expiration, identifiant
/// éphémère tournant toutes les 15 minutes) — jamais de nom, de
/// photo, ni d'adresse MAC statique (l'OS fournit une adresse
/// aléatoire et tournante).
///
/// UUID de service PROVISOIRE (SPEC-V2.md §2.1) : non attribué
/// par le Bluetooth SIG, à valider avant standardisation.
enum PerimeterBle {
    /// UUID de service PERIMETER-2 (provisoire).
    static let serviceUUID = CBUUID(string: "50455249-4D45-5445-5200-000000000001")
    /// Version de l'annonce (octet 0). Toute autre valeur = ignorée.
    static let advertisementVersion: UInt8 = 0x02
    /// Taille exacte de la charge utile (SPEC-V2.md §2.2).
    static let payloadLength = 10

    /// Construit la charge utile de 10 octets, ordre fixe :
    /// `[version, flags, expires_at LE u32, ephemeral_id LE u32]`.
    /// `flags` : bit 0 = no-face, bit 1 = no-voice, bit 2 = no-identify,
    /// bit 3 = no-retain. Identique à `BleAdvertisement::encode`
    /// dans `perimeter-core` — les deux doivent rester synchronisés
    /// (voir le test Rust `ble_encode_decode_round_trip`).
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

    /// Décode une charge utile reçue. `nil` si : taille ≠ 10,
    /// version ≠ 0x02, ou bit réservé (4–7) à 1.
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

/// Émetteur / scanner BLE. À brancher sur `PerimeterModel` en v0.2.1 :
/// `startAdvertising` quand PERIMETER est activé, `stopAdvertising`
/// quand il est désactivé (radio arrêtée = rien n'est émis).
///
/// TODO (appareil réel requis) :
/// 1. Vérifier que l'annonce est visible par un second iPhone à
///    2–3 mètres, puissance faible (l'API iOS ne permet pas de
///    régler finement la puissance : documenter la portée mesurée).
/// 2. Vérifier la rotation de l'`ephemeral_id` toutes les 15 min.
/// 3. Vérifier le comportement en arrière-plan (iOS limite la
///    publicité en tâche de fond : l'UUID de service est alors
///    placé dans la zone « overflow » — à mesurer).
/// 4. Ajouter la lecture GATT du signal complet signé (SPEC-V2 §2.5).
final class PerimeterBleManager: NSObject, ObservableObject {
    @Published private(set) var isAdvertising = false
    @Published private(set) var lastSeenFlags: UInt8?

    private var peripheralManager: CBPeripheralManager?
    private var centralManager: CBCentralManager?
    private var pendingPayload: Data?

    override init() {
        super.init()
        // Les managers sont créés à la demande (start), pas au
        // lancement : PERIMETER ne touche pas à la radio tant que
        // l'utilisateur ne l'a pas activé.
    }

    /// Démarre l'annonce avec la charge utile PERIMETER-2.
    /// Nécessite `NSBluetoothAlwaysUsageDescription` dans Info.plist
    /// (déjà ajouté en v0.2) et l'autorisation de l'utilisateur.
    func startAdvertising(payload: Data) {
        pendingPayload = payload
        if peripheralManager == nil {
            peripheralManager = CBPeripheralManager(delegate: self, queue: nil)
        }
        publishIfReady()
        // Le scan (rôle caméra) démarre en parallèle.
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
        // iOS n'autorise pas le nom local en arrière-plan : on
        // n'annonce que l'UUID de service + les données de service.
        manager.startAdvertising([
            CBAdvertisementDataServiceUUIDsKey: [PerimeterBle.serviceUUID],
            CBAdvertisementDataServiceDataKey: [PerimeterBle.serviceUUID: payload],
        ])
        isAdvertising = true
    }
}

extension PerimeterBleManager: CBPeripheralManagerDelegate {
    func peripheralManagerDidUpdateState(_ peripheral: CBPeripheralManager) {
        if peripheral.state == .poweredOn { publishIfReady() }
        // TODO : afficher un état lisible si le Bluetooth est coupé
        // (« Bluetooth désactivé ») au lieu d'échouer silencieusement.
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
              let decoded = PerimeterBle.decode(payload) else { return }
        // Règle d'or (SPEC.md §4) : en cas de doute, on respecte le
        // drapeau le plus protecteur. Ici on ne fait que mémoriser
        // les drapeaux vus ; le floutage est décidé par la caméra.
        // TODO : brancher sur le reçu (SPEC-V2 §5) et oublier
        // l'identifiant éphémère en fin de session (jamais journalisé).
        lastSeenFlags = decoded.flags
    }
}
