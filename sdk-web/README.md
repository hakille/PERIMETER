# SDK Web PERIMETER — `honour.js` (v0.5)

Une minuscule bibliothèque pour une caméra (ou une app de caméra)
qui veut respecter PERIMETER. **Zéro dépendance, zéro build** :
un seul fichier, à charger tel quel dans un navigateur ou dans
Node. Tout est local : rien n'est envoyé, aucun visage n'est
uploadé, aucune reconnaissance faciale — la détection des
visages reste le travail de la caméra, le SDK ne fait que
décider *quoi* flouter à partir des rectangles que la caméra
lui donne.

Les règles sont les mêmes que dans `perimeter-core` (Rust) :
même chaîne canonique (SPEC.md §3.2), même SHA-256 du signal
(SPEC-V2.md §5), mêmes 5 contrôles de reçu (VERIFY.md). La
chaîne canonique et le hash sont testés contre la crate Rust
(`honour.test.js` vérifie le hash du signal d'exemple contre
`signal_hash()` — valeur calculée indépendamment en Python).

## Intégration en 10 lignes (exemple complet)

```html
<script src="honour.js"></script>
<script>
  // 1. La caméra reçoit un signal PERIMETER (BLE, GATT, .well-known, QR).
  const signal = Perimeter.parseSignal(signalJson); // lance une Error si invalide

  // 2. La caméra détecte des visages, localement, comme d'habitude.
  const faceRects = detectFacesLocally(frame); // [{x, y, w, h}, …] — jamais envoyés

  // 3. Le SDK décide quoi flouter.
  const decision = Perimeter.decide(signal, Date.now() / 1000, faceRects);
  if (decision.blur) blurRegions(frame, decision.regions); // flouter AVANT tout stockage

  // 4. La caméra émet un reçu (local, montré à la personne).
  const receipt = Perimeter.buildReceipt(signal, {
    camerasSeen: 1, honoured: 1, stored: 0, placeId: 'cafe-lexemple'
  });

  // 5. La personne (ou le lieu) vérifie le reçu, en local.
  const check = Perimeter.verifyReceipt(receipt, signal);
  console.log(check.ok ? 'REÇU VÉRIFIÉ ✓' : 'REÇU NON VÉRIFIÉ');
</script>
```

En Node : `const Perimeter = require('./honour.js');` — même API.

## API

| Fonction | Rôle |
|---|---|
| `parseSignal(json \| objet)` | Parse et valide un signal PERIMETER-1 (mêmes règles que `Signal::from_json` en Rust). Lance une `Error` si invalide. |
| `isExpired(signal, now?)` | `true` si le signal est expiré (`now` = secondes Unix, défaut = maintenant). |
| `canonicalString(signal)` | Chaîne canonique signée (SPEC.md §3.2) — identique à `Signal::canonical_string()` en Rust. |
| `signalHash(signal)` | SHA-256 hex de la chaîne canonique — le `signal_hash` du reçu v2. |
| `sha256Hex(text)` | SHA-256 hex (pur JS, synchrone — fonctionne même sans contexte sécurisé, donc sans `crypto.subtle`). |
| `decide(signal, now?, faceRects)` | Décision de floutage : `{ blur, regions, reason }`. `regions` = les rectangles à flouter (copie), ou `[]` si le signal est expiré ou sans `no-face`. |
| `buildReceipt(signal, opts)` | Construit un reçu v2 : `{ camerasSeen, honoured, stored, timestamp, placeId, signalHash }`. Le hash est calculé si absent. |
| `verifyReceipt(receipt, signal, now?)` | Les 5 contrôles de VERIFY.md : `{ checks, ok }`. Voir VERIFY.md pour ce que ça prouve — et ne prouve pas (un reçu vérifié n'est pas une preuve qu'une caméra n'a pas menti). |

## Tests

```sh
node sdk-web/honour.test.js        # 19 tests, Node, aucun framework
# ou ouvrir sdk-web/honour.test.html dans un navigateur (mêmes contrôles, version courte)
node --check sdk-web/honour.js    # syntaxe
```

## Ce que le SDK ne fait pas

- **Pas de détection de visage.** `decide()` reçoit des rectangles
  déjà détectés par la caméra (Vision, ML Kit, FaceDetector…).
  Le SDK ne voit jamais une image.
- **Pas de signature Ed25519.** La vérification d'une signature
  de signal ou de reçu signé par le lieu reste dans
  `perimeter-core` (Rust, feature `ed25519`) — voir VERIFY.md §6.
  Le SDK vérifie le hash, pas la signature.
- **Pas de BLE / GATT.** La réception radio reste du code natif
  (CoreBluetooth, `BluetoothLeAdvertiser`) — voir `apps-native/`
  et SPEC-GATT.md. Le SDK ne fait que la logique métier.
- **Pas de réseau.** Aucun appel, aucun envoi, aucun journal.

## Fichiers

| Fichier | Quoi |
|---|---|
| `honour.js` | Le SDK (UMD : navigateur + Node) |
| `honour.test.js` | 19 tests Node (`node:assert`, aucun framework) |
| `honour.test.html` | Les mêmes contrôles, dans le navigateur |
| `README.md` | Ce fichier |
