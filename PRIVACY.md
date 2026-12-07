# PERIMETER — Politique de confidentialité

**Version :** v0.2 (2026-12-07) · **Résumé en une phrase : aucune
donnée collectée.** PERIMETER est local d'abord : tout se passe
sur ton appareil, rien n'est envoyé, rien n'est vendu, rien n'est
suivi.

---

## En français

### Ce que PERIMETER ne collecte pas

- **Aucun visage, aucune photo, aucune vidéo, aucune voix.**
  La démo ne reconnaît aucun visage réel ; la caméra qui respecte
  PERIMETER floute sur l'appareil, sans rien envoyer.
- **Aucun nom, aucune adresse e-mail, aucun numéro de téléphone.**
  Il n'y a pas de compte PERIMETER, pas d'inscription, pas de
  connexion.
- **Aucune position.** Ni GPS, ni adresse, ni SSID Wi-Fi dans le
  signal. Le reçu v2 peut contenir un `place_id` opaque fourni
  par le lieu lui-même (ex. `cafe-lexemple`) — jamais une position.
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
- Ton reçu (« 2 caméras vues, 2 ont respecté, 0 stockée ») :
  local. Il n'est envoyé à personne sans ton consentement
  explicite.

### Ce qui est diffusé (et seulement quand tu l'actives)

Quand PERIMETER est activé, ton appareil diffuse un signal de
10 octets en BLE (SPEC-V2 §2) : version, tes 4 réglages, une
expiration, un identifiant éphémère. Le signal complet (JSON)
est lisible via GATT ou `.well-known/perimeter`. Quand PERIMETER
est désactivé, la radio s'arrête : rien n'est émis.

### Mode caméra réelle (démo Web v0.2)

La démo peut utiliser ta vraie caméra (`getUserMedia`) si tu
le demandes explicitement. Les images restent dans ton
navigateur : rien n'est envoyé, rien n'est enregistré, aucun
visage n'est reconnu — le cadre entier est flouté quand
PERIMETER est actif. Tu peux arrêter la caméra à tout moment ;
le flux est coupé dès que tu quittes le mode.

### Tes droits

Tu peux désactiver PERIMETER à tout moment : la diffusion
s'arrête immédiatement. Tu peux effacer tes réglages en
désinstallant l'app. Il n'y a pas de serveur PERIMETER à qui
demander la suppression de tes données — parce qu'il n'y a
pas de serveur PERIMETER.

### Contact

Projet solo d'Amadou (hakille). Dépôt public :
https://github.com/hakille/PERIMETER — les questions se posent
en public, sur le dépôt (issues), pour que les réponses
profitent à tout le monde.

---

## In English

### What PERIMETER does not collect

- **No face, photo, video, or voice.** The demo recognises no
  real face; a camera that honours PERIMETER blurs on-device,
  sending nothing.
- **No name, e-mail, or phone number.** There is no PERIMETER
  account, no sign-up, no sign-in.
- **No location.** No GPS, no address, no Wi-Fi SSID in the
  signal. A v2 receipt may carry an opaque `place_id` supplied
  by the place itself (e.g. `cafe-lexemple`) — never a position.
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
- Your receipt ("2 cameras seen, 2 honoured, 0 stored"):
  local. It is sent to nobody without your explicit consent.

### What is broadcast (only when you turn it on)

When PERIMETER is on, your device broadcasts a 10-byte BLE
signal (SPEC-V2 §2): version, your 4 settings, an expiry, an
ephemeral identifier. The full signal (JSON) is readable via
GATT or `.well-known/perimeter`. When PERIMETER is off, the
radio stops: nothing is broadcast.

### Real-camera mode (web demo v0.2)

The demo can use your real camera (`getUserMedia`) only if you
explicitly ask. Frames stay in your browser: nothing is sent,
nothing is recorded, no face is recognised — the whole frame is
blurred when PERIMETER is on. You can stop the camera at any
time; the stream is cut as soon as you leave the mode.

### Your rights

You can turn PERIMETER off at any time: broadcasting stops
immediately. You can erase your settings by uninstalling the
app. There is no PERIMETER server to ask for deletion — because
there is no PERIMETER server.

### Contact

Solo project by Amadou (hakille). Public repo:
https://github.com/hakille/PERIMETER — questions are asked in
public, on the repo (issues), so answers help everyone.
