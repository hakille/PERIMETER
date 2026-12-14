# PERIMETER — Correctifs appliqués pendant la vérification du 2026-12-14

Périmètre respecté : `crates/`, `sdk-web/`, `verify/` uniquement.
Aucun `.md` racine, aucun fichier `apps-native/` touché. Aucun push.
Chaque correctif part d'un écart spec/code **reproduit par une commande**
avant correction, et est couvert par un test ajouté.

## 1. Parseur Rust : du non-JSON était accepté (`crates/perimeter-core/src/lib.rs`)

Reproduit : `perimeter verify 'not json "version":"PERIMETER-1" "subject":"x" "expires_at":1798765200'`
→ « Valide ». Le parseur maison cherche les champs par nom sans exiger
un objet JSON. **Correctif :** `Signal::from_json` exige un texte
`{…}` (après trim), sinon `Error::InvalidJson`.

## 2. Drapeau non booléen lu comme `false` (Rust + SDK web)

Reproduit des deux côtés : `"flags":{"no-face":"yes"}` → `no-face: false`,
signal « valide ». Contraire à la règle d'or (SPEC.md §4 : un drapeau
incompris doit protéger, pas désactiver silencieusement).
**Correctif :** rejet explicite (`InvalidFlag` en Rust, `Error` en JS)
si un des 4 drapeaux est présent sans être un booléen.

## 3. `expires_at` flottant tronqué (Rust) / négatif et flottant acceptés (JS)

Reproduit : Rust lisait `1798765200.9` comme `1798765200` ; le SDK
acceptait `-5` et `1798765200.9` (la chaîne canonique JS aurait alors
divergé de la Rust). **Correctif :** Rust rejette `.`/`e`/`E` après les
chiffres dans `get_u64_field` (concerne aussi `allow.until`,
`issued_at`, champs du reçu) ; JS exige un entier ≥ 0 pour
`expires_at` et `allow.until`.

## 4. `sig_alg` inconnu accepté au parse Rust

SPEC-V2 §4.2 : « Toute autre valeur = signal rejeté ». Le SDK JS
rejetait dès `parseSignal`, Rust seulement dans `validate()` — un
appelant qui parse sans valider gardait un `sig_alg:"rsa"`.
**Correctif :** rejet dès `from_json`, aligné sur le JS.

## 5. `subject` : 128 octets au lieu de 128 caractères

SPEC.md §3.1 dit « 1 à 128 caractères » ; Rust comptait les octets
(`len()`), JS les unités UTF-16. Un subject de 100 × `é` passait en JS,
échouait en Rust. **Correctif :** `chars().count()` en Rust,
`[...subject].length` en JS.

## 6. CLI `perimeter verify` sortait en code 0 sur signal invalide

`src/main.rs` imprimait « Invalide : … » puis terminait normalement —
inutilisable en script/CI. **Correctif :** `exit(1)` si `validate`
échoue (le cas parse impossible sortait déjà en 1). Vérifié :
`sig_alg:"rsa"` → exit 1, signal valide → exit 0.

## 7. Test UniFFI mis à jour en conséquence (`src/uniffi_api.rs`)

`parse_signal("pas du json")` rend maintenant `InvalidJson` au lieu de
`MissingField` (sémantique correcte après le correctif n°1) :
assertion du test de parité mise à jour, avec commentaire.

## Tests ajoutés

- Rust : `json_parse_rejects_non_json_and_malformed_fields`
  (non-JSON, drapeau `"yes"`, flottant, `sig_alg:"rsa"`, subject 100/129 × `é`).
- JS : `parse rejette expires_at négatif/flottant et drapeau non booléen`.

## Résultats après correctifs (commandes exactes dans VERIFY-REPORT.md)

- `cargo test` 33 ✅ · `--features ed25519` 35 ✅ ·
  `--features uniffi` 36 ✅ · `--features uniffi,ed25519` 38 ✅
- `node sdk-web/honour.test.js` 20/20 ✅

## Non corrigé, volontairement (signalé dans VERIFY-REPORT.md)

- `cargo fmt --check` : 47 diffs de formatage — pas de churn massif
  pendant une vérification ; à faire dans un commit dédié.
- 6 warnings clippy bénins.
- Écarts fonctionnels qui demandent une décision, pas un patch :
  `allow` non branché dans `honour`/`decide`, `no-voice`/`no-identify`/
  `no-retain` sans API de décision, `BleAdvertisement::decode` qui ne
  rejette pas l'expiré (SPEC-V2 §2.2 dit le contraire), parseur JSON
  maison à remplacer un jour.
- Hors périmètre d'écriture : comptes de tests périmés dans SPEC-V2,
  SPEC-GATT, `apps-native/APPS.md` ; Android sans wrapper/catalogue ;
  chemin de dépendance Windows faux (`../../crates` au lieu de
  `../../../crates`) ; « TypeScript » et versions anciennes sur le site.
