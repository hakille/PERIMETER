# VIDÉO 60 SECONDES — Script de tournage et storyboard

> **État au 2026-12-14 (arbre unifié, voir [`MERGE.md`](../../MERGE.md)) :** base v0.7.0 + pont UniFFI intégré localement (liaisons Swift/Kotlin générées, non compilées côté natif, non intégrées aux apps) ; arbre unifié poussé sur GitHub le 2026-12-14 (commit `dd42e433`, voir [`CHANGELOG.md`](../../CHANGELOG.md)), ce guide a pu évoluer localement depuis. Aucun lieu pilote, aucun test BLE/GATT réel entre téléphones, aucune publication en boutique, vidéo 60 s non tournée. Toute mention d'état plus ancienne ci-dessous vaut pour sa date de rédaction.

**Projet :** PERIMETER — **Durée :** 60 secondes exactement
**Format :** vertical 9:16 (téléphone, pour WhatsApp / réseaux),
son naturel du café + voix off d'Amadou, sous-titres français
brûlés à l'écran (beaucoup regardent sans le son).
**Lieu :** un café, lumière du jour, table près d'une fenêtre.
**Matériel :** 2 téléphones (Téléphone 1 = Léa, Téléphone 2 = caméra),
un trépied ou une pile de livres pour le plan large. Aucun visage
réel non consentant à l'image : seuls Amadou et Léa (consentante)
apparaissent, et tous les visages détectés de la scène sont floutés dès que Léa active PERIMETER (mode scène v1).
**Règle d'honnêteté :** la vidéo montre la **démo simulée**
(`apps/demo/`) sur les écrans des téléphones, pas une vraie
reconnaissance faciale. La mention « Démo simulée » apparaît
à l'écran dès le plan 2 et dans la description. On ne dit jamais
que la caméra « reconnaît » Léa : on dit qu'elle « respecte
le signal présent » et « protège toute la scène » (mode scène
v1 ; flouter seulement Léa serait la sémantique v2+, pas la v1).

---

## Storyboard — plan par plan

### 0–10 s — Le problème : « Aujourd'hui, tu n'as aucun moyen de dire non. »
| | |
|---|---|
| **Image** | Plan large de la table du café. Trois personnes assises : Léa (gauche), Marc (centre), Sam (droite). Sur la table, deux téléphones et deux paires de lunettes-caméras posées. Une des lunettes a un petit voyant rouge allumé. |
| **Son** | Bruit de café (tasses, voix lointaines). |
| **Voix off (Amadou)** | « Aujourd'hui, dans un café, tout le monde peut te filmer. Et toi, tu n'as aucun moyen de dire non. » |
| **Texte à l'écran** | « 67 % des gens disent que les lunettes connectées posent un risque pour la vie privée. — CNIL, janvier 2026 » |
| **Ce qu'on voit** | Le voyant rouge des lunettes. Un téléphone filme la table. Personne ne réagit : c'est normal, c'est tous les jours. |

### 10–30 s — Léa active PERIMETER (Téléphone 1)
| | |
|---|---|
| **Image** | Gros plan sur le Téléphone 1, dans la main de Léa. On voit l'écran de la démo : les 4 interrupteurs sont verts. Léa touche le bouton « 🛡 Activer PERIMETER ». |
| **Son** | Voix de Léa, naturelle : « Je règle une fois. » |
| **Voix off (Amadou)** | « Léa règle une fois : ne pas enregistrer son visage, ne pas l'identifier, ne rien retenir. Son téléphone diffuse le signal. » |
| **Texte à l'écran** | « Démo simulée » (en haut, pendant tout le reste de la vidéo) + « 1 réglage. 4 drapeaux. Aucun compte. » |
| **Ce qu'on voit** | Le bouton passe à « Désactiver PERIMETER », le statut devient « Diffusion : active (BLE simulé) », le JSON du signal s'affiche (`PERIMETER-1`, les 4 drapeaux à `true`). |
| **À ne pas faire** | Ne pas montrer de code, ne pas montrer les réglages du téléphone, ne pas parler de BLE en détail. |

### 30–50 s — La magie : la caméra protège toute la scène en direct (Téléphone 2)
| | |
|---|---|
| **Image** | Gros plan sur le Téléphone 2, tenu par Amadou, qui filme la table. Sur son écran : la scène du café. Au moment où Léa active PERIMETER, **tous les visages détectés de la scène se pixellisent en direct** (Léa, Marc et Sam — mode scène v1, sans que l'appareil sache qui a émis le signal) et les étiquettes deviennent « Personne inconnue — non identifiée ». |
| **Son** | Silence une seconde, puis voix off. |
| **Voix off (Amadou)** | « Démonstration simulée : le signal présent déclenche la protection de toute la scène (v1), avant stockage. Reçu déclaratif : deux caméras vues, deux ont déclaré avoir respecté, zéro image déclarée stockée. Aucun fabricant ne l'a encore adopté. » |
| **Texte à l'écran** | Démonstration simulée, mode scène v1. Le reçu déclaratif, en gros : « 2 vues · 2 ont déclaré avoir respecté · 0 image déclarée stockée » |
| **Puis (40–50 s)** | Léa touche « Désactiver PERIMETER » sur le Téléphone 1. **Sur le Téléphone 2, toute la scène redevient nette immédiatement.** |
| **Voix off (Amadou)** | « Elle désactive — la scène redevient nette. C'est tout. » |
| **Ce qu'on voit** | Le contraste avant / après, en une seconde. C'est le plan à ne pas rater : filmer les deux écrans en même temps si possible, sinon monter en split-screen. |

### 50–60 s — Le nom et l'appel
| | |
|---|---|
| **Image** | Plan large de la table. Léa sourit, les lunettes sont posées. Fondu au noir avec le logo. |
| **Son** | Voix off, calme. |
| **Voix off (Amadou)** | « PERIMETER. Ne me capte pas. » |
| **Texte à l'écran** | « PERIMETER — Ne me capte pas. » puis « La spec est ouverte : PERIMETER-1 » et l'adresse du site / de la spec. |
| **Fin** | Écran noir, 2 secondes de silence. |

---

## Texte exact de la voix off (à lire d'une traite, 60 s)

> « Aujourd'hui, dans un café, tout le monde peut te filmer.
> Et toi, tu n'as aucun moyen de dire non.
> Léa règle une fois : ne pas enregistrer son visage,
> ne pas l'identifier, ne rien retenir. Son téléphone diffuse le signal.
> La caméra respecte le signal présent : toute la scène est
> protégée avant même de stocker quoi que ce soit. Et elle donne
> un reçu déclaratif : deux caméras vues, deux ont déclaré avoir
> respecté, zéro image déclarée stockée.
> Elle désactive — la scène redevient nette. C'est tout.
> PERIMETER. Ne me capte pas. »

Compter ~110 mots : à vitesse normale, environ 55 secondes.
Si ça dépasse, couper « avant même de stocker quoi que ce soit ».

## Teaser déjà produit (2026-12-07)

- `perimeter-teaser-10s.mp4` (~10 s) + `perimeter-teaser-still.webp` — fichiers binaires **non versionnés dans le dépôt** (absents de `video/`, qui ne contient que `video/README.md`)
- **C'est une maquette animée générée par IA, pas un enregistrement
  de la vraie démo** : les visages ne sont pas réels, la pixellisation
  n'est pas déclenchée par un vrai signal. Voir `video/README.md`.
- Usage : montrer le concept à un proche ou à un lieu, en précisant
  que c'est une maquette. La vraie vidéo 60 s ci-dessous reste à tourner
  avec deux vrais téléphones.

## Checklist de tournage (une prise, un café, une heure)

- [ ] Deux téléphones chargés à 100 %, mode avion + Wi-Fi (pas de
      notification qui traverse l'écran pendant le tournage).
- [ ] Démo ouverte sur les deux téléphones (façon A ou B de
      `TEST-PHONE.md`), luminosité au maximum.
- [ ] Léa a relu le script et consenti à être filmée puis floutée.
- [ ] Aucun client du café reconnaissable à l'image sans son accord.
- [ ] Lumière du jour, table près d'une fenêtre, pas de contre-jour.
- [ ] Tourner chaque plan 2 fois (sécurité), garder la meilleure prise.
- [ ] Vérifier la prise 30–50 s immédiatement sur place : le floutage
      doit être visible à l'écran, pas seulement en vrai.
- [ ] Sous-titres français ajoutés au montage (même texte que la voix off).
- [ ] Mention « Démo simulée » visible dès 10 s et dans la description.

## Ce qui est simulé, ce qui est réel — à dire honnêtement

- **Réel :** la spec PERIMETER-1 (`SPEC.md`), la crate Rust
  (`perimeter-core` ; workspace 88 tests verts au 2026-12-14),
  le signal JSON et ses 4 drapeaux,
  le reçu. Les chiffres CNIL (67 %, n = 2 128, janvier 2026)
  sont sourcés dans `README.fr.md` (et `docs/specs/SPEC.md`, Sources).
- **Simulé :** la démo sur les téléphones ne reconnaît aucun
  vrai visage — Léa, Marc et Sam sont dessinés sur un canvas,
  la pixellisation est déclenchée par le bouton, pas par une
  détection. La vidéo montre le **comportement attendu** d'une
  caméra qui respecterait PERIMETER, pas une caméra réelle
  qui le respecte déjà. C'est écrit dans la démo et dans la
  description de la vidéo.
- **Ne jamais dire dans la vidéo :** « notre caméra reconnaît les
  visages », « PERIMETER bloque les caméras », « c'est un droit ».
  Dire : « démonstration simulée », « mode scène v1 : toute la scène protégée », « reçu déclaratif » ; ne pas dire « elle la floute » (par personne = v2+),
  « c'est un signal technique ».
