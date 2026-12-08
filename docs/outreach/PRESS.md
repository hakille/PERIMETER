# PERIMETER — Kit presse (v0.3)

**Un dossier, une page, pour un journaliste qui n'a que 5 minutes.**
En français et en anglais. Aucune couverture de presse inventée,
aucune citation attribuée à quelqu'un d'autre qu'Amadou.

---

## 🇫🇷 Français

### En une phrase

PERIMETER est un petit protocole ouvert : une personne règle une
fois « ne m'enregistre pas, ne m'identifie pas, ne me retiens
pas », et les caméras, lunettes et robots qui la croisent la
floutent en direct et lui donnent un reçu — sans compte, sans
cloud, sans photo envoyée.

### En 30 secondes

Le monde se remplit de capteurs qui ne nous appartiennent pas :
lunettes connectées, téléphones, caméras de boutique, robots.
Aujourd'hui, une personne n'a aucun moyen de dire, dans une
forme qu'une machine peut obéir, « ne m'enregistre pas ».
PERIMETER est ce moyen : un signal minuscule, lisible par les
machines — comme `robots.txt` l'est pour les sites web, mais
pour les gens. La personne règle une fois ses 4 refus
(visage, voix, identification, rétention) ; la caméra qui
reçoit le signal floute en direct, ne stocke rien, et donne
un reçu vérifiable : « 2 caméras vues, 2 ont respecté,
0 stockée ».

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

> « Le test, c'est 10 secondes : tu lèves ton téléphone
> vers une amie, elle est floutée en direct. Elle désactive
> PERIMETER, elle réapparaît. Aucun compte, aucune photo
> envoyée. »

> « Un reçu, pas une promesse : la caméra dit combien elle
> a vu, combien elle a respecté, combien elle a stocké —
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
record me, don't identify me, don't retain me", and cameras,
glasses and robots that meet them blur them live and give them
a receipt — no account, no cloud, no photo sent.

### In 30 seconds

The world is filling up with sensors that don't belong to us:
smart glasses, phones, shop cameras, robots. Today, a person
has no way to say, in a form a machine can obey, "don't record
me". PERIMETER is that way: a tiny machine-readable signal —
like `robots.txt` is for websites, but for people. A person
sets four refusals once (face, voice, identification, retention);
a camera that receives the signal blurs live, stores nothing,
and gives a verifiable receipt: "2 cameras seen, 2 honoured,
0 stored".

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

> "The test takes 10 seconds: you raise your phone towards a
> friend, she is blurred live. She turns PERIMETER off, she
> reappears. No account, no photo sent."

> "A receipt, not a promise: the camera says how many it saw,
> how many it honoured, how many it stored — and anyone can
> verify the receipt without sending data anywhere."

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
