# PERIMETER — Politique de lieu signée, non-honneur déclaré, `allow` durci

**Version :** `PERIMETER-PLACE-1` / `PERIMETER-PLACE-REVOCATION-1` /
`PERIMETER-NON-HONOUR-1` (2026-12-14, vague anti-abus)
**Statut :** brouillon ouvert — en discussion, pas un standard.
Aucun lieu n'a adopté PERIMETER, aucun pilote n'a eu lieu.
**Implémentation de référence :** `crates/perimeter-core/src/place_policy.rs`
(tests unitaires du module ; la parité SDK web reste à faire, §9).
**Doctrine :** [`../vision/abus/04-DOCTRINE-ANTI-ABUS.md`](../vision/abus/04-DOCTRINE-ANTI-ABUS.md),
parades §1.1, §4, §6 dans
[`../vision/abus/03-PARADES.md`](../vision/abus/03-PARADES.md).
Complète [`SPEC.md`](SPEC.md) §5 (`allow`), §6.2 (`.well-known`),
§7.1 (mode scène v1), §9 (reçu), §10 (badge lieu) sans les réécrire.

Principe : borner l'**effet**, jamais l'émetteur. Un lieu déclare
publiquement, sous signature, ce qu'il honore drapeau par drapeau ;
un capteur qui n'honore pas le déclare sous signature ; l'exemption
`allow` est opaque, minimale et bornée. Aucun de ces documents ne
nomme ni n'identifie un émetteur. Une signature attribue une
déclaration à une clé ; elle ne prouve pas le comportement d'une
caméra — un lieu peut signer une politique fausse, et ce mensonge
devient attribuable, pas impossible.

## 1. Plancher protocolaire et étiquette

Le protocole fixe un plancher sémantique, identifié par
`floor: "perimeter-floor-1"`. Un lieu peut toujours faire **plus**
protecteur que le plancher, jamais moins en gardant l'étiquette.

- **`warn-only` n'est pas honorer.** Avertir le porteur ou
  l'émetteur sans protéger ne porte ni l'étiquette de conformité
  ni un reçu disant « honoré » ; le reçu dit `warned`, et le
  capteur émet la déclaration de non-honneur du §6.
- Niveaux d'honneur déclarés, jugés par le vérificateur :
  - `conforming` : les quatre drapeaux à `honour` ou `always`,
    plancher connu, aucun `allow` exigé à l'entrée, scopes
    `allow` opaques, durées d'`allow` ≤ 900 s ;
  - `declared-partial` : certains drapeaux honorés, d'autres en
    `warn-only` / `not-honoured`, ou une règle d'étiquette
    enfreinte. Déclaré, jamais étiqueté conforme ;
  - `declared-non-honour` : aucun drapeau au plancher. Un lieu
    « avertissement seul » est ici.
- L'étiquette / badge « lieu qui respecte PERIMETER » (SPEC.md
  §10) exige **tout** : structure valide, signature Ed25519
  vérifiée, politique en vigueur, niveau `conforming`, non
  révoquée, pas de rollback (§4). Un seul échec la refuse.
- Les zones exclues déclarées (§3) ne dégradent pas le niveau —
  les caméras de sécurité exclues sont le modèle de SPEC.md §10 —
  mais l'étiquette vaut alors **hors ces zones** et doit le dire
  partout où elle est affichée.
- Un lieu qui exige un `allow` pour entrer, travailler ou être
  soigné doit le déclarer (`requires_allow_for_entry: true`) ;
  l'étiquette lui est refusée : il neutralise le protocole, il
  ne l'honore pas. Le protocole ne peut pas empêcher la coercition
  sociale ; il refuse de la rendre invisible.
- `no-identify` est absolu pour l'étiquette : une politique qui
  le déclare `warn-only` / `not-honoured` est parsable (déclarer
  vrai vaut mieux que mentir) mais jamais conforme.

## 2. Document de politique de lieu

Publié par le lieu, identique pour tous les visiteurs — une
politique qui varierait par visiteur deviendrait un profil.
Distribution : `.well-known/perimeter` (§7), QR à l'entrée
(pointant vers le document, jamais un signal de personne),
balise de déclaration du lieu (roadmap, parades §6.3). Le
téléphone de l'émetteur peut l'afficher avant d'entrer :
« ce lieu n'honore que par avertissement ».

```json
{
  "version": "PERIMETER-PLACE-1",
  "place_id": "cafe-exemple",
  "place_public_key": "0909090909090909090909090909090909090909090909090909090909090909",
  "policy_seq": 3,
  "issued_at": 1798761600,
  "expires_at": 1799366400,
  "floor": "perimeter-floor-1",
  "flags": {
    "no-face": "honour",
    "no-voice": "honour",
    "no-identify": "honour",
    "no-retain": "honour"
  },
  "zones": [
    { "zone_id": "vestiaires", "mode": "always-protect" },
    { "zone_id": "securite-entree", "mode": "not-honoured" }
  ],
  "allow_scopes": [
    { "scope": "s-0123456789abcdef0123456789abcdef",
      "waives": ["no-face"], "max_duration_secs": 900 }
  ],
  "requires_allow_for_entry": false,
  "supersedes": null,
  "contact": "droits@cafe-exemple.fr",
  "policy_url": "https://cafe-exemple.fr/perimeter",
  "signature": null
}
```

(Exemple non signé, clé factice : un document réel est signé par
la clé du lieu, §2.2 ; non signé = lisible, jamais étiqueté.)

| Champ | Type | Obligatoire | Rôle |
|---|---|---|---|
| `version` | chaîne | oui | Exactement `"PERIMETER-PLACE-1"`. |
| `place_id` | jeton `^[a-z0-9][a-z0-9-]{0,63}$` | oui | Pseudonyme choisi par le lieu. Pas d'adresse, pas de GPS. `place_id` + clé relient les politiques d'un même lieu : voulu, le lieu est un acteur public. |
| `place_public_key` | 64 hex minuscules | oui | Clé Ed25519 du lieu : la même dont l'empreinte authentifie les `allow` (SPEC.md §5) et qui signe les reçus (SPEC-V2 §5.1). |
| `policy_seq` | entier ≥ 1 | oui | Séquence monotone, anti-rollback (§4). |
| `issued_at` / `expires_at` | entiers Unix (s) | oui | `issued_at < expires_at ≤ issued_at + 2 592 000` (30 jours, aligné sur la rotation de clé de lieu) et `expires_at ≤ 2^32−1`. Validité bornée : le lieu republie, avec séquence supérieure. Aucune tolérance d'horloge à la vérification. |
| `floor` | jeton | oui | Plancher revendiqué. Inconnu du vérificateur = étiquette refusée. |
| `flags` | objet, 4 clés | oui | Politique par drapeau (§2.1). Les quatre obligatoires, aucun défaut silencieux, clé inconnue rejetée. |
| `zones` | tableau ≤ 32 | non (`[]`) | Zones fixes déclarées (§3), `zone_id` uniques. |
| `allow_scopes` | tableau ≤ 16 | non (`[]`) | Scopes `allow` déclarés (§5), uniques. |
| `requires_allow_for_entry` | booléen | oui | Doit être déclaré ; `true` refuse l'étiquette (§1). |
| `supersedes` | 64 hex ou `null` | non | Hash canonique de la politique remplacée : chaîne de transparence des politiques. |
| `contact` | texte ≤ 256 octets, sans contrôle | non | Contact droits du lieu. |
| `policy_url` | `https://…` ≤ 256 octets | non | Page publique de politique. Tout autre schéma rejeté. |
| `signature` | 128 hex minuscules ou `null` | non | Ed25519 du lieu sur la forme canonique (§2.2). |

Règles de parse (référence Rust) : document ≤ **8192 octets** ;
JSON strict RFC 8259, clés dupliquées rejetées ; **champs
inconnus rejetés** à tout niveau — contrairement au signal, un
champ non lié par la signature ne doit pas pouvoir être affiché
comme déclaré par le lieu ; entiers stricts ≥ 0 ; hex minuscules
obligatoires.

### 2.1 Valeurs par drapeau

| Valeur | Sens |
|---|---|
| `honour` | Honore le drapeau en mode scène quand un signal est présent (SPEC.md §7.1). |
| `always` | Protège même sans signal. Plus protecteur que le plancher, toujours permis. |
| `warn-only` | Avertit seulement, ne protège pas. Non-honneur déclaré, jamais étiqueté, reçu `warned`. |
| `not-honoured` | N'honore pas ce drapeau, et le déclare. |

### 2.2 Forme canonique signée

Style v3 du signal et du reçu : domaine séparé, chaînes préfixées
par leur longueur (u32 BE), entiers u64 BE, énumérations en un
octet, listes comptées (u32) et triées — l'ordre JSON des zones
et scopes ne change pas les octets signés.

```
"PERIMETER-PLACE-POLICY-1\0"
lp(version) lp(place_id) lp(place_public_key hex)
u64 policy_seq, u64 issued_at, u64 expires_at, lp(floor)
octet no-face, octet no-voice, octet no-identify, octet no-retain
  (honour=1, always=2, warn-only=3, not-honoured=4)
u32 nb zones ; zones triées par zone_id : lp(zone_id), octet mode
  (always-protect=1, honour-scene=2, warn-only=3, not-honoured=4)
u32 nb scopes ; scopes triés par scope : lp(scope),
  octet waives (bit0=no-face, bit1=no-voice), u64 max_duration_secs
octet requires_allow_for_entry (0/1)
opt-lp(supersedes) opt-lp(contact) opt-lp(policy_url)
  (opt-lp : 0x00 si absent, sinon 0x01 + lp)
```

`policy_hash` = SHA-256 hex de ces octets. C'est ce hash qu'un
reçu du lieu cite pour lier son comportement déclaré à la
politique en vigueur, et qu'une révocation nomme (§4).

## 3. Zones fixes déclarées

Modes : `always-protect` (protection permanente, signal ou non —
vestiaires, sanitaires, salles d'examen, zones enfants),
`honour-scene`, `warn-only`, `not-honoured` (exclusion déclarée,
ex. caméras de sécurité). Zones **fixes, nommées, publiques**
uniquement : une zone définie par la position des personnes est
la protection par personne déguisée, rejetée en v1 — ce format ne
sait pas l'exprimer. Un changement de zone qui affaiblit la
protection est un changement de politique : nouvelle séquence,
visible avant d'entrer, chaînée par `supersedes`.

## 4. Révocation et anti-rollback

Révocation signée d'une politique précise, par la clé du lieu :

```json
{
  "version": "PERIMETER-PLACE-REVOCATION-1",
  "place_id": "cafe-exemple",
  "place_public_key": "<64 hex>",
  "revoked_policy_hash": "<64 hex>",
  "policy_seq": 3,
  "issued_at": 1798765200,
  "reason": "policy-error",
  "signature": "<128 hex>"
}
```

`reason` ∈ `key-compromise`, `policy-error`, `place-closed`,
`superseded` (code fermé, pas de texte libre). Canonique :
`"PERIMETER-PLACE-REVOCATION-1\0"`, lp(version), lp(place_id),
lp(place_public_key hex), lp(revoked_policy_hash),
u64 policy_seq, u64 issued_at, octet motif (1..4 dans l'ordre
ci-dessus). Une révocation ne vaut que signature vérifiée et
correspondance exacte (lieu, clé, séquence, hash) ; forgée ou
d'un autre lieu, elle ne révoque rien.

Anti-rollback : le client conserve localement, par lieu, la plus
haute `(policy_seq, policy_hash)` vue — jamais envoyée. Séquence
inférieure = rollback, même séquence autre hash = fork : dans
les deux cas étiquette refusée et avertissement affiché. Limite
assumée : une clé compromise peut signer de fausses politiques
et des révocations ; le remède est la rotation de clé avec
passation signée (SPEC-V2 §4.3, `KeyHandoff`) et une séquence
supérieure, pas une autorité centrale. Il n'y a pas de liste de
révocation centrale ; la distribution suit celle de la politique
(`.well-known`, journal de transparence des politiques en
roadmap, parades §6.2 — agrégé et différé, jamais un oracle de
présence en temps réel).

## 5. `allow` durci

Rappel de l'existant (SPEC.md §5, durci le 2026-12-14) :
exemption de scène seulement si **toutes** les sources actives
portent un `allow` authentifié pour ce lieu (empreinte de sa
clé) **et** une signature Ed25519 de fenêtre vérifiée ; une
annonce BLE seule bloque l'exemption ; `no-identify` /
`no-retain` jamais levés. Le présent durcissement ajoute, au
plancher :

- **Scopes opaques.** Le scope conforme est `s-` + 128 bits hex
  minuscules, généré aléatoirement par le lieu, publié dans sa
  politique signée (`allow_scopes`), copié par l'émetteur dans
  son signal. Un scope lisible (« doctor », « gym ») révèle un
  contexte — santé, lieu de travail — à tout lecteur du signal :
  il reste parsable en lecture (signaux anciens) mais refuse
  l'étiquette du lieu et l'exemption stricte. Rotation d'un
  scope = nouvelle politique, séquence supérieure ; l'ancien
  scope cesse d'être déclaré donc d'exempter.
- **Portée minimale par drapeau.** Chaque scope déclaré nomme
  les drapeaux qu'il lève (`waives` ⊆ {`no-face`, `no-voice`},
  non vide ; nommer `no-identify` / `no-retain` est une erreur
  de parse). Le capteur n'applique que le sous-ensemble déclaré,
  même si le fil `allow` actuel lève les deux ensemble.
- **Durée bornée.** `max_duration_secs` déclaré par scope ;
  plancher ≤ **900 s** (une fenêtre de rotation). Le fil tolère
  jusqu'à la durée du signal (1 h) en lecture ; au-dessus de
  900 s, ni étiquette ni exemption stricte. L'exemption reste à
  borne exacte (`until`), la tolérance d'horloge I-17 ne
  l'élargit jamais.
- **Exemption seulement sous politique déclarée.** Référence :
  `allow_exemption_under_policy` — politique signée vérifiée, en
  vigueur, non révoquée ; scope déclaré et opaque ; durée de
  l'entrée ≤ durée déclarée et ≤ plancher ; exemption
  authentifiée du signal pour la clé du lieu. Tout le reste
  floute (fail-safe). `allow_exemption_strict` est la variante
  sans politique (opaque + ≤ 900 s + authentifié).
- **Geste explicite, côté émetteur.** L'`allow` se crée par un
  geste clair, s'affiche tant qu'il est actif (lieu pseudonyme,
  drapeaux levés, expiration, ce que le scope révèle), se
  révoque en un geste ; jamais silencieux ni hérité d'un réglage
  ancien. Référence : `assess_allow_entries` produit les
  avertissements à afficher avant émission (`readable-scope`,
  `unauthenticated-entry`, `duration-above-floor:<secs>`). Le
  journal local des `allow` actifs et de leur origine reste côté
  émetteur, jamais envoyé : c'est la parade anti-coercition
  invisible, avec §1 (`requires_allow_for_entry` déclaré).

Propositions documentées, **non implémentées** dans cette vague :

- `allow` par drapeau et par usage **dans le fil** (champ
  `flags` / `usage: live|record` dans l'entrée `allow`, lié par
  la canonique v3) : rupture de canonique et de parité
  Rust/SDK/Android à coordonner, avant tout pilote si retenue.
  En attendant, la portée par drapeau vit dans la politique
  signée (ci-dessus), ce qui couvre le capteur conforme.
- Preuve de proximité scopée à l'exemption (challenge-réponse /
  distance-bounding, parades §3.5) : roadmap — « protéger est
  gratuit et anonyme ; dé-protéger peut coûter une preuve ».
- Expiration en minutes par défaut dans les interfaces
  émetteur et renouvellement par geste, pas par habitude.

L'`allow` ne devient jamais : un outil anti-abus annulant le
refus d'un autre, un `allow` majoritaire / d'autorité / du lieu
primant sur les signaux, un dé-floutage par personne en v1, une
condition d'accès déguisée (parades §4.2).

## 6. Non-honneur déclaré

Une caméra qui refuse d'honorer — sécurité, obligation légale,
médecine, information, caméras de sécurité exclues — le
**déclare**, drapeau par drapeau, dans un document signé
attribuable à sa clé. C'est ce qui couvre les cas légitimes, pas
un interrupteur d'urgence (rejeté, doctrine §5). On distingue
par fonction et déclaration, jamais par statut du capteur : pas
de catégories privilégiées presse / sécurité / particulier.

```json
{
  "version": "PERIMETER-NON-HONOUR-1",
  "place_id": "cafe-exemple",
  "sensor_public_key": "<64 hex>",
  "declared_at": 1798761600,
  "expires_at": 1798762500,
  "flags_not_honoured": {
    "no-face": true, "no-voice": false,
    "no-identify": false, "no-retain": true
  },
  "reason": "security-cameras",
  "warned_emitter": true,
  "signal_hash": "<64 hex ou null>",
  "policy_hash": "<64 hex ou null>",
  "signature": "<128 hex>"
}
```

- `flags_not_honoured` liste ce qui n'est **pas** honoré ; au
  moins un drapeau à `true`, sinon le document est rejeté. Le
  reste n'est pas revendiqué honoré : c'est le reçu gradué qui
  dit ce qui l'a été.
- `warned_emitter: true` = mode `warn-only` (averti sans
  protéger). Reste un non-honneur, jamais étiqueté, reçu
  `warned` pas `blurred`.
- `reason` ∈ `safety`, `legal-obligation`, `medical`, `news`,
  `security-cameras`, `other-declared`. Code fermé, pas de texte
  libre. Le motif ne crée aucun droit et n'autorise rien ; il
  rend le refus visible et discutable.
- Validité bornée : `declared_at < expires_at ≤ declared_at +
  3600`. Le non-honneur se redéclare, il ne s'installe pas.
- `place_id` optionnel (`null` = capteur pseudonyme par sa seule
  clé). `signal_hash` optionnel : enregistrement de présence,
  ne pas journaliser ni publier brut (SPEC-TRANSPARENCY.md).
  `policy_hash` lie la déclaration à la politique en vigueur.
- Canonique : `"PERIMETER-NON-HONOUR-1\0"`, lp(version),
  opt-lp(place_id), lp(sensor_public_key hex), u64 declared_at,
  u64 expires_at, octet drapeaux non honorés (bitmask du signal :
  bit0 no-face, bit1 no-voice, bit2 no-identify, bit3 no-retain),
  octet motif (1..6 dans l'ordre ci-dessus), octet
  warned_emitter, opt-lp(signal_hash), opt-lp(policy_hash).
- Vérification (`check_non_honour`) : signature + fenêtre.
  Attribuable = signature vérifiée, donc lié à une clé ; un nom
  seulement si la clé est publiée par le lieu / le capteur.
  Déclarer ne prouve pas le comportement, et ne pas déclarer en
  n'honorant pas est un mensonge attribuable dès qu'un reçu ou
  une politique signée prétend le contraire.
- Un capteur `warn-only` ou non honorant qui émet un reçu doit
  joindre ou référencer cette déclaration (ou le champ gradué
  équivalent du reçu) : jamais un reçu « honoré » pour un
  avertissement.

## 7. Distribution et `.well-known/perimeter`

`.well-known/perimeter` est réservé aux lieux (SPEC.md §6.2) :
le document de politique signé y a sa place naturelle, à côté
ou à la place du manifeste actuel (`place_id`, `honours`,
`policy_url`, `contact`, `place_public_key` — guide PLACE.md).
Point de jonction à trancher à l'intégration : soit le document
`PERIMETER-PLACE-1` devient le contenu de `.well-known/perimeter`,
soit le manifeste le référence par `policy_hash` + URL. Dans les
deux cas `parseWellKnown` (SDK) doit rejeter tout `subject` de
personne — déjà le cas — et apprendre à vérifier la politique.
Contradiction connue au 2026-12-14 : le fichier
`.well-known/perimeter` à la racine du dépôt est encore un
exemple de **signal de personne**, contraire à SPEC.md §6.2 ;
il est référencé comme tel par PLACE.md, PILOT.md,
BUILD-AND-TEST.md et `check_spec.py`. À remplacer par un exemple
de politique de lieu signée (ou non signée étiquetée exemple) en
coordination avec ces fichiers — non fait dans cette vague pour
ne pas écraser le travail parallèle sur les reçus et les guides.

## 8. Vecteur de test

Politique de l'exemple §2 telle quelle (clé `09`×32, non signée) :
canonique de **336 octets**,
`policy_hash = f29767d50ed602714965c3e1b550b25d5ff659f0e3099aea915aa50066869bc6`
(recalculé indépendamment en Python, verrouillé par un test
unitaire Rust). Toute implémentation (SDK web, Android, Swift)
doit reproduire ce hash avant de prétendre vérifier une
politique.

## 9. Limites et reste à faire

- **Parité SDK web non faite** : `sdk-web` ne sait pas encore
  parser / vérifier politique, révocation, non-honneur, ni
  appliquer `allow_exemption_under_policy`. Le vecteur §8 et les
  canoniques §2.2/§4/§6 sont la référence pour l'implémenter ;
  penser au bundle `honour.js`/`honour.cjs` et à `index.d.ts`.
- Android / iOS / UniFFI : non câblés sur ces documents ; l'app
  émetteur devrait afficher la politique du lieu et les
  avertissements `allow` avant émission.
- CLI : pas de sous-commande `place-policy` pour l'instant
  (signer / vérifier une politique comme `place-sign-receipt`).
- Journal de transparence des politiques, balise de déclaration
  du lieu, indicateur d'honneur visible : roadmap (parades §6),
  formes agrégées/différées uniquement.
- Aucune de ces déclarations ne crée de droit, ne remplace le
  RGPD / le droit à l'image, et ne s'impose à un capteur qui ne
  l'a pas adoptée (SPEC.md §8). Statut juridique non établi,
  aucun avis juridique.

## English summary

A venue publishes a signed place policy (`PERIMETER-PLACE-1`):
per-flag honouring (`honour` / `always` / `warn-only` /
`not-honoured`), fixed declared zones, opaque `allow` scopes,
bounded 30-day validity, monotone sequence, revocation by signed
document. The protocol floor (`perimeter-floor-1`) judges the
label: `warn-only` is not honouring and never carries the
conformance label; requiring an `allow` for entry, readable
scopes, or allow durations above 900 s also refuse it — the
document stays parseable, because an honest weak declaration
beats a lie. `allow` is hardened: opaque `s-` + 128-bit scopes
published in the signed policy, per-flag minimal waiver, 15-minute
cap, exemption only within the declared policy. A camera that
does not honour declares it in a signed, attributable, 1-hour
non-honour declaration (`PERIMETER-NON-HONOUR-1`), per flag, with
a closed reason code — declaration, not an emergency switch, and
never emitter identification.
