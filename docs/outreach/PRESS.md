# PERIMETER — Kit presse (v0.3)

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](../vision/DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Un dossier, une page, pour un journaliste qui n'a que 5 minutes.**
En français et en anglais. Aucune couverture de presse inventée,
aucune citation attribuée à quelqu'un d'autre qu'Amadou.

---

## 🇫🇷 Français

### En une phrase

PERIMETER est un petit protocole ouvert : une personne règle
une fois « ne m'enregistre pas, ne m'identifie pas, ne me
retiens pas ». Une caméra, des lunettes ou un robot **configurés
pour le respecter** devraient alors, en v1, protéger toute la
scène (mode scène) et émettre un reçu déclarant ce qu'ils ont
fait. Signal technique volontaire, pas un droit nouveau ;
aucun fabricant ni lieu ne l'a encore adopté ; la protection
ciblée par personne est une feuille de route v2+.

### En 30 secondes

Le monde se remplit de capteurs qui ne nous appartiennent pas :
lunettes connectées, téléphones, caméras de boutique, robots.
Aujourd'hui, il n'existe aucun moyen général, ouvert et
lisible par les capteurs physiques autour de nous de dire
« ne m'enregistre pas ». PERIMETER explore ce moyen : un signal
minuscule, lisible par les machines — comme `robots.txt` pour
les sites web, mais pour les gens. En v1, sa présence
déclencherait la protection de toute la scène chez un capteur
configuré pour le respecter, avec un reçu déclaratif (exemple :
« 2 caméras vues, 2 ont déclaré avoir respecté, 0 image
déclarée stockée » ; la signature attribue la déclaration, elle
ne prouve pas l'honnêteté). La CNIL et le CEPD n'ont ni approuvé
ni demandé PERIMETER.

### Ce que c'est / ce que ce n'est pas

| C'est | Ce n'est pas |
|---|---|
| Un protocole ouvert (Apache-2.0), une spec de 3 pages | Une app à ouvrir, un assistant, un chat |
| Une couche locale : aucun compte, aucun cloud par défaut | Une base de données de visages |
| Un signal technique : une demande | Un droit légal nouveau (le statut juridique n'est pas établi — voir SPEC.md §8) |
| Un reçu vérifiable, en local | Une preuve qu'aucune caméra n'a menti (voir VERIFY.md) |

### Chiffres sourcés (à citer tels quels)

- **CNIL, janvier 2026 (n = 2 128) :** 67 % des personnes
  interrogées disent que les lunettes connectées posent un
  risque pour la vie privée.
- **Meta, 2025 :** environ 7 millions de lunettes connectées
  vendues, soit plus de 3 fois plus qu'en 2024.

### Citations — Amadou, créateur de PERIMETER

> « On a donné aux sites web un moyen de dire "ne me
> référence pas" il y a trente ans. Les gens, eux, n'ont
> toujours rien. PERIMETER, c'est ça : un `robots.txt`
> pour les gens. »

> « La démo simulée, c'est 10 secondes : un signal présent,
> et la scène entière est masquée (mode scène v1). Signal
> coupé, la scène réapparaît. C'est une démonstration, pas un
> produit adopté par un fabricant. »

> « Un reçu déclaratif, pas une preuve d'honnêteté : la
> caméra déclare combien elle a vu, respecté, stocké —
> et n'importe qui peut vérifier le reçu, sans envoyer de
> données nulle part. »

### Liens

- Dépôt : https://github.com/hakille/PERIMETER
- Spec PERIMETER-1 : https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC.md
- Spec PERIMETER-2 (BLE, Ed25519, reçu v2) : https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC-V2.md
- Démo deux téléphones : `apps/demo/` (dans le dépôt)
- Vérifier un reçu : https://github.com/hakille/PERIMETER/blob/main/docs/guides/VERIFY.md
- Un lieu qui respecte PERIMETER : https://github.com/hakille/PERIMETER/blob/main/docs/guides/PLACE.md
- Script vidéo 60 secondes : https://github.com/hakille/PERIMETER/blob/main/docs/guides/VIDEO-60S.md
- Contact : via le dépôt GitHub (aucune adresse personnelle publiée ici).

---

## 🇬🇧 English

### In one sentence

PERIMETER is a tiny open protocol: a person sets once "don't
record me, don't identify me, don't retain me". A camera,
glasses or robot **configured to honour it** should then, in
v1, protect the whole scene (scene mode) and issue a receipt
declaring what it did. Voluntary technical signal, not a new
legal right; no manufacturer or venue has adopted it yet;
per-person targeted protection is a v2+ roadmap item.

### In 30 seconds

The world is filling up with sensors that don't belong to us:
smart glasses, phones, shop cameras, robots. Today, a person
has no general, open way to say "don't record me" to the
physical sensors around us. PERIMETER explores that way: a tiny
machine-readable signal — like `robots.txt` for websites, but
for people. In v1, its presence would trigger whole-scene
protection on a sensor configured to honour it, with a
declarative receipt (example: "2 cameras seen, 2 declared
honoured, 0 images declared stored"; a signature attributes the
declaration, it does not prove honesty).

### What it is / what it is not

| It is | It is not |
|---|---|
| An open protocol (Apache-2.0), a 3-page spec | An app to open, an assistant, a chat |
| A local-first layer: no account, no cloud by default | A database of faces |
| A technical signal: a request | A new legal right (legal status not established — see SPEC.md §8) |
| A locally verifiable receipt | Proof that no camera lied (see VERIFY.md) |

### Sourced figures (quote as-is)

- **CNIL, January 2026 (n = 2,128):** 67% of respondents say
  smart glasses pose a privacy risk.
- **Meta, 2025:** about 7 million smart glasses sold, more
  than 3× 2024.

### Quotes — Amadou, creator of PERIMETER

> "Websites got a way to say 'don't index me' thirty years ago.
> People still have nothing. PERIMETER is that: a `robots.txt`
> for people."

> "The simulated demo takes 10 seconds: a signal present, and
> the whole scene is masked (v1 scene mode). Signal off, the
> scene reappears. A demonstration, not a manufacturer-adopted
> product."

> "A declarative receipt, not proof of honesty: the camera
> declares how many it saw, honoured, stored — anyone can
> verify the declaration's correspondence and origin locally."

### Links

- Repo: https://github.com/hakille/PERIMETER
- Spec PERIMETER-1: https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC.md
- Spec PERIMETER-2 (BLE, Ed25519, receipt v2): https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC-V2.md
- Two-phone demo: `apps/demo/` (in the repo)
- Verify a receipt: https://github.com/hakille/PERIMETER/blob/main/docs/guides/VERIFY.md
- A place that honours PERIMETER: https://github.com/hakille/PERIMETER/blob/main/docs/guides/PLACE.md
- 60-second video script: https://github.com/hakille/PERIMETER/blob/main/docs/guides/VIDEO-60S.md
- Contact: via the GitHub repo (no personal address published here).

---

## Notes pour Amadou (ne pas envoyer tel quel)

- Ne jamais affirmer que la CNIL, le CEPD, Google, Meta ou
  Apple soutiennent PERIMETER : **aucun soutien, aucune
  couverture de presse, aucun partenariat à ce jour** — le
  premier lot de contacts (CONTACTS-MONDE.md) n'a pas encore
  été envoyé.
- Ne jamais présenter PERIMETER comme un droit légal.
- Si un journaliste demande une démo : la démo Web
  (`apps/demo/`) + la CLI (`cargo run -- example`) suffisent
  pour 10 secondes ; la vidéo réelle de 60 secondes n'est
  pas encore tournée (voir VIDEO-60S.md).
