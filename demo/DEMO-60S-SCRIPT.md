# DEMO-60S-SCRIPT — Démo montrable en 60 secondes

Script seconde par seconde, **tournable seul avec un Pixel 9**, sans
acteur, sans second téléphone, sans BLE réel. Il remplace, pour le
tournage réel, le storyboard café de `VIDEO-60S.md` (qui suppose Léa,
Marc, Sam et deux téléphones montrant chacun un rôle — infilmable tel
quel : la démo affiche les deux panneaux sur une seule page, voir
`SITE-ETAT.md` §3 et §4.6).

**Format :** vertical 9:16, 60 s, sous-titres français brûlés,
mention « Démo simulée » visible de 0:08 à la fin.
**Règle d'honnêteté (non négociable) :** on montre la démo simulée et
on le dit. On ne dit jamais « la caméra reconnaît », « PERIMETER
bloque les caméras » ni « c'est un droit ». On dit : « la caméra
respecte son signal », « elle la floute », « c'est un signal
technique ».

---

## Ce qui est réel / simulé dans cette vidéo

| Réel | Simulé (dit à l'écran) |
|---|---|
| La spec PERIMETER-1 et le format du signal JSON (4 drapeaux) | Léa/Marc/Sam dessinés sur canvas, pixellisation déclenchée par le bouton |
| Le vérificateur de reçu SHA-256 dans le navigateur (si montré) | La « diffusion BLE », les chiffres du reçu (2/2/0 codés en dur) |
| Le mode caméra réelle : tout le cadre flouté localement, rien envoyé | Toute idée qu'une vraie caméra externe respecte déjà PERIMETER |

## Script seconde par seconde

Voix : Amadou, en voix off enregistrée après coup (plus propre) ou en
direct. ~130 mots = ~55 s à rythme posé. Les gestes sont faits sur
l'enregistrement d'écran de la démo (`apps/demo/index.html`).

| Temps | On voit | On dit (voix off) | Texte à l'écran |
|---|---|---|---|
| 0:00–0:05 | Plan réel : table de café ou bureau, lunettes/téléphone posés, voyant ou écran allumé. Aucun visage d'inconnu. | « Aujourd'hui, tout le monde peut te filmer. Et toi, tu n'as aucun moyen de dire non. » | « Tu n'as aucun moyen de dire non. » |
| 0:05–0:10 | Même plan, léger zoom ; ou capture du chiffre CNIL sur fond uni. | « 67 % des gens trouvent que les lunettes connectées posent un risque pour la vie privée. » | « 67 % — CNIL, janvier 2026 (n = 2 128) » |
| 0:10–0:18 | Enregistrement d'écran : la démo s'ouvre, bandeau orange visible, les 4 interrupteurs verts. Le doigt survole « Activer PERIMETER ». | « PERIMETER, c'est un signal que tu règles une fois : pas mon visage, pas ma voix, pas d'identification, rien de retenu. » | « Démo simulée » (reste jusqu'à la fin) + « 1 réglage. 4 refus. Aucun compte. » |
| 0:18–0:26 | Le doigt touche « 🛡 Activer PERIMETER ». Statut « Diffusion : active (BLE simulé) », JSON visible 2 s. | « Ton téléphone diffuse le signal. Ici, la diffusion est simulée — c'est une démo. » | « BLE simulé » |
| 0:26–0:38 | Défilement vers le panneau caméra : Léa pixellisée, « Personne inconnue — non identifiée », Marc et Sam visibles. Reçu en dessous. | « Une caméra qui respecte le signal te floute en direct, avant de stocker quoi que ce soit. Et elle te donne un reçu : deux vues, deux respectées, zéro stockée. » | « 2 vues · 2 respectées · 0 stockée » |
| 0:38–0:45 | Retour en haut, touche « Désactiver PERIMETER », redescend : Léa réapparaît, reçu repasse à 0/2. | « Tu désactives — tu réapparais. C'est tout. » | « Tu décides. En direct. » |
| 0:45–0:53 | **Optionnel mais fort** — mode « Caméra réelle » : le cadre réel (la table, pas de visage) devient entièrement flou quand PERIMETER est actif, net quand on désactive. | « Ça, c'est ma vraie caméra, dans le navigateur : rien n'est envoyé, rien n'est enregistré. Tout le cadre est flouté. » | « Caméra réelle — rien n'est envoyé » |
| 0:53–1:00 | Fond uni, logo/nom. Silence 1 s à la fin. | « PERIMETER. Ne me capte pas. La spec est ouverte. » | « PERIMETER — Ne me capte pas. » + « github.com/hakille/PERIMETER » |

Si le plan caméra réelle (0:45–0:53) échoue le jour du tournage
(permission, HTTPS absent en fichier local), le couper et étirer
0:26–0:38 de 4 s + 0:53–1:00 de 4 s : la vidéo reste honnête et
complète. Ne jamais le remplacer par le teaser IA sans l'étiqueter
« maquette animée générée par IA ».

## Texte exact à lire (une traite, ~55 s)

> « Aujourd'hui, tout le monde peut te filmer. Et toi, tu n'as aucun
> moyen de dire non. 67 % des gens trouvent que les lunettes
> connectées posent un risque pour la vie privée. PERIMETER, c'est un
> signal que tu règles une fois : pas mon visage, pas ma voix, pas
> d'identification, rien de retenu. Ton téléphone diffuse le signal.
> Ici, la diffusion est simulée — c'est une démo. Une caméra qui
> respecte le signal te floute en direct, avant de stocker quoi que
> ce soit. Et elle te donne un reçu : deux vues, deux respectées,
> zéro stockée. Tu désactives — tu réapparais. C'est tout.
> PERIMETER. Ne me capte pas. La spec est ouverte. »

## Plan B — BLE réel pas prêt (c'est l'état actuel)

Le BLE réel entre deux appareils n'est **pas** démontré par la démo
web : aucun Bluetooth n'est émis. Donc :

- **Plan B1 (recommandé, ce script)** : un seul téléphone,
  enregistrement d'écran, simulation assumée et dite. C'est la vidéo
  à tourner maintenant.
- **Plan B2 (si un second téléphone + une personne consentante sont
  disponibles)** : filmer la personne tenant le téléphone 1 (panneau
  émetteur cadré serré) puis couper sur l'écran du téléphone 2
  (panneau caméra cadré serré), en précisant en voix off que les deux
  écrans montrent la même démo simulée, pas un échange BLE. Sans le
  mode un-rôle-par-téléphone (`SITE-ETAT.md` §4.6), cadrer serré pour
  ne montrer qu'un panneau à la fois — ne pas laisser croire à une
  synchronisation qui n'existe pas.
- **À ne pas faire** : monter les deux écrans en split-screen comme
  si le toucher sur l'un déclenchait l'autre en direct, utiliser le
  teaser IA comme preuve, ou dire « ça marche déjà sur les caméras ».

## Quand le BLE réel existera (plus tard, autre vidéo)

Le jour où un vrai échange BLE est démontré sur appareils réels
(émission + réception + floutage déclenché par le signal reçu), on
tournera une **deuxième** vidéo « preuve » en un seul plan continu,
sans coupe entre l'activation et le floutage. Cette vidéo-ci restera
la vidéo « concept + démo simulée » et gardera sa mention.
