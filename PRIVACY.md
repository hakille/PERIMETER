# PERIMETER — Politique de confidentialité

**Version :** v0.2 (2026-12-07), formulations corrigées le
2026-12-14 (voir `legal/FORMULATIONS.md` §2.4). **Résumé honnête :
l'implémentation de référence ne requiert aucun compte et garde
réglages et clé privée sur l'appareil ; quand tu actives le signal,
ton appareil diffuse à portée radio un identifiant éphémère
tournant, tes 4 drapeaux et une expiration. Ce que fait une caméra
tierce qui reçoit le signal n'est pas contrôlé par le projet.**
PERIMETER est un signal technique volontaire, pas un droit
nouveau ; aucun fabricant ni lieu ne l'a encore adopté.
Sémantique v1 : protection par présence / mode scène (toute la
scène protégée) ; la protection ciblée par personne est une
feuille de route v2+, pas une promesse v1.

---

## En français

### Ce que PERIMETER ne collecte pas

- **Aucun visage, aucune photo, aucune vidéo, aucune voix dans
  le signal.** La démo ne reconnaît aucun visage réel. Une caméra
  configurée pour respecter PERIMETER devrait, en v1, protéger
  toute la scène sur l'appareil ; le projet ne peut pas garantir
  le comportement d'une caméra tierce (envoi, stockage).
- **Aucun nom, aucune adresse e-mail, aucun numéro de téléphone.**
  Il n'y a pas de compte PERIMETER, pas d'inscription, pas de
  connexion.
- **Pas de coordonnées GPS.** Ni GPS, ni adresse, ni SSID Wi-Fi
  dans le signal. Le reçu v2 peut contenir un `place_id` opaque
  fourni par le lieu (ex. `cafe-lexemple`) : avec l'horodatage, il
  peut révéler une présence dans un lieu à une heure. Il reste
  local et ne doit pas être publié en série.
- **Aucun identifiant stable.** Le signal ne contient qu'un
  identifiant éphémère (`subject`, ex. `ephemeral-abc123`) qui
  change à chaque session, et un `ephemeral_id` BLE qui tourne
  toutes les 15 minutes. L'adresse MAC utilisée est celle,
  aléatoire et tournante, fournie par l'OS.
- **Aucune donnée d'usage, aucune télémétrie, aucun suivi.**
  Pas de SDK d'analyse, pas de publicité, pas de cookies dans
  les apps natives. La démo Web ne charge aucune ressource
  externe.

### Ce qui reste sur ton appareil

- Tes 4 réglages (`no-face`, `no-voice`, `no-identify`,
  `no-retain`) et ton exception médecin : stockés localement
  (UserDefaults / SharedPreferences / stockage local), jamais
  envoyés.
- Ta clé privée Ed25519 (v0.2, optionnelle) : dans le trousseau
  de l'OS (Keychain / Keystore / DPAPI). Elle ne quitte jamais
  l'appareil.
- Ton reçu (exemple déclaré par l'émetteur : « 2 caméras vues,
  2 ont déclaré avoir respecté, 0 image déclarée stockée ») :
  local. Un reçu vérifié prouve la correspondance avec un signal
  et, s'il est signé, l'origine de la déclaration — pas qu'une
  caméra cachée ou malhonnête n'a rien enregistré.

### Ce qui est diffusé (et seulement quand tu l'actives)

Quand PERIMETER est activé, ton appareil diffuse un signal de
10 octets en BLE (SPEC-V2 §2) : version, tes 4 réglages, une
expiration, un identifiant éphémère. Le signal complet (JSON)
est lisible via GATT ou `.well-known/perimeter`. Quand PERIMETER
est désactivé, la radio s'arrête : rien n'est émis.

### Mode caméra réelle (démo Web v0.2)

La démo peut utiliser ta vraie caméra (`getUserMedia`) si tu
le demandes explicitement. Dans cette démo locale, les images
restent dans ton navigateur et le cadre entier est masqué quand
PERIMETER est actif (mode scène v1). Un éventuel masquage ciblé
par visage détecté dans la démo est une expérimentation
illustrant la feuille de route v2+, pas la sémantique v1. Tu peux arrêter la caméra à tout moment ;
le flux est coupé dès que tu quittes le mode.

### Tes droits

Tu peux désactiver PERIMETER à tout moment : la diffusion
s'arrête. Tu peux effacer tes réglages en désinstallant l'app.
Il n'y a pas de serveur PERIMETER central. Face à un lieu ou un
fabricant qui t'a filmé/enregistré, tu disposes des droits
prévus par le RGPD (information, accès, opposition, effacement
selon les cas) et tu peux saisir la CNIL ; le contact est celui
de l'adoptant concerné, publié sur son panneau et sa page
PERIMETER.

### Contact

Projet solo d'Amadou (hakille). Dépôt public :
https://github.com/hakille/PERIMETER — les questions non
personnelles peuvent se poser sur le dépôt (issues). N'y publie
jamais une demande personnelle ni de données te concernant :
aucun canal de contact privé n'existe encore ; il doit être créé
avant toute publication en boutique.

---

## In English

### What PERIMETER does not collect

- **No face, photo, video, or voice in the signal.** The demo
  recognises no real face. A camera configured to honour
  PERIMETER should, in v1, protect the whole scene on-device;
  the project cannot guarantee a third-party camera's behaviour
  (sending, storage). When you enable the signal, your device
  broadcasts an ephemeral rotating identifier, your 4 flags and
  an expiry over radio range. v1 semantics: presence-based scene
  mode; per-person targeted protection is a v2+ roadmap item,
  not a v1 promise. No manufacturer or venue has adopted
  PERIMETER yet.
- **No name, e-mail, or phone number.** There is no PERIMETER
  account, no sign-up, no sign-in.
- **No GPS coordinates.** No GPS, address or Wi-Fi SSID in the
  signal. A v2 receipt may carry an opaque `place_id` supplied
  by the place (e.g. `cafe-lexemple`): with the timestamp it can
  reveal presence at a place at a time. It stays local and must
  not be published in series.
- **No stable identifier.** The signal carries only an
  ephemeral identifier (`subject`, e.g. `ephemeral-abc123`)
  that changes every session, and a BLE `ephemeral_id` that
  rotates every 15 minutes. The MAC address used is the
  randomised, rotating one provided by the OS.
- **No usage data, no telemetry, no tracking.** No analytics
  SDK, no ads, no cookies in the native apps. The web demo
  loads no external resource.

### What stays on your device

- Your 4 settings (`no-face`, `no-voice`, `no-identify`,
  `no-retain`) and your doctor exception: stored locally,
  never sent.
- Your Ed25519 private key (v0.2, optional): in the OS
  keychain (Keychain / Keystore / DPAPI). It never leaves
  the device.
- Your receipt (example declared by the issuer: "2 cameras
  seen, 2 declared honoured, 0 images declared stored"):
  local. It is sent to nobody without your explicit consent.

### What is broadcast (only when you turn it on)

When PERIMETER is on, your device broadcasts a 10-byte BLE
signal (SPEC-V2 §2): version, your 4 settings, an expiry, an
ephemeral identifier. The full signal (JSON) is readable via
GATT or `.well-known/perimeter`. When PERIMETER is off, the
radio stops: nothing is broadcast.

### Real-camera mode (web demo v0.2)

The demo can use your real camera (`getUserMedia`) only if you
explicitly ask. In this local demo, frames stay in your browser
and the whole frame is masked when PERIMETER is on (v1 scene
mode). Any per-face targeted masking in the demo is an
experiment illustrating the v2+ roadmap, not v1 semantics. You can stop the camera at any
time; the stream is cut as soon as you leave the mode.

### Your rights

You can turn PERIMETER off at any time: broadcasting stops.
You can erase your settings by uninstalling the app. There is
no central PERIMETER server. Against a venue or manufacturer
that filmed/recorded you, you have GDPR rights (information,
access, objection, erasure as applicable) and may complain to
your data-protection authority; the contact is the adopter's,
published on its sign and PERIMETER page.

### Contact

Solo project by Amadou (hakille). Public repo:
https://github.com/hakille/PERIMETER — non-personal questions
may be asked on the repo (issues). Never post a personal
request or data about yourself there: no private contact
channel exists yet; one must be created before any store
publication.
