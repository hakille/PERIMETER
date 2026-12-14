# PERIMETER — Formulations honnêtes et corrections

**Date :** 2026-12-14 · **Statut :** propositions de texte.
Appliquées le 2026-12-14 dans le périmètre legal/, apps/site/,
apps/demo/, PRIVACY.md, SECURITY.md et wave-v05-docs/ (sauf
VISION.md/PROJECT.md) — registre : `CORRECTIONS-APPLIQUEES.md`.
Sémantique v1 tranchée par le coordinateur : mode scène /
protection par présence ; protection par personne = v2+.
Analyse d'information, pas un avis juridique.

Règle générale : **conditionnel et périmètre avant slogan.** Dire qui
respecte, où, pour quelles caméras, avec quelles exceptions, et ce
que le reçu ne prouve pas — dans la même phrase ou le même écran que
la promesse, pas trois pages plus loin.

---

## 1. Formulations dangereuses trouvées (priorité)

Gravité : **Rouge** = à corriger avant diffusion large / presse /
store / pilote. **Orange** = à préciser. **Jaune** = à étiqueter.

### Rouge

| # | Citation | Problème | Remplacement court |
|---|---|---|---|
| R1 | `README.md:50-54` « Tu règles une fois. Sur ton téléphone, dans ton portefeuille d'identité européen (EUDI Wallet), ou sur un badge BLE » | Présente l'EUDI Wallet comme un canal disponible, alors que `EUDI.md:3-9` dit non intégré et qu'aucun wallet ne porte ce signal aujourd'hui. Contradiction interne, promesse produit fausse. | « Tu règles une fois sur ton téléphone (ou, demain, un badge BLE). L'EUDI Wallet est une piste étudiée, pas une intégration actuelle (voir `EUDI.md`). » |
| R2 | `SPEC.md:165-172` « v0.2 (prévue) : Ed25519 via EUDI Wallet… banques, énergie, transports, santé, télécoms et grandes plateformes doivent l'accepter au plus tard le 24 décembre 2027… il s'appuie sur cet attribut » ; repris `SPEC.md:263`, `SPEC.md:279-281` | Version dépassée (v0.2/v0.4 existent sans EUDI) et obligation d'acceptation simplifiée à l'excès : art. 5f eIDAS vise des catégories précises, à la demande volontaire de l'utilisateur, avec exclusion des micro/petites entreprises pour le §2. « Cet attribut » laisse croire à un attribut PERIMETER existant. | Voir bloc EUDI §2.6 ci-dessous ; dater et conditionner. |
| R3 | `README.md:8-10` « toute caméra, lunette ou robot qui respecte le protocole la floute, ne la stocke pas, ne l'identifie pas — en direct » ; `README.md:59-63` « Elle floute… supprime les images, refuse la reconnaissance faciale… 0 stockée » | Présent de l'indicatif sans adoptant réel, sans échec possible, sans exception sécurité. « Supprime » suppose des images d'abord écrites, contraire à « avant tout stockage » ailleurs. | « Une caméra configurée pour respecter PERIMETER doit flouter avant stockage, ne pas identifier, ne pas retenir — et émettre un reçu déclarant ce qu'elle a fait. Aucun fabricant ne l'a encore adopté. » |
| R4 | `README.md:12-15` « son visage est flouté en direct, avant même la photo… aucune photo envoyée » | Décrit la démo comme le produit réel. La démo simule / floute le cadre entier selon les versions ; le BLE réel n'est pas testé sur appareils. | Étiqueter : « Démonstration simulée : … » et séparer réel/simulé dès l'accroche. |
| R5 | `PRIVACY.md:3-6` « aucune donnée collectée… rien n'est envoyé, rien n'est vendu, rien n'est suivi » ; `PRIVACY.md:14-16` « la caméra qui respecte PERIMETER floute sur l'appareil, sans rien envoyer » | Faux sans périmètre : le signal BLE est diffusé (donc envoyé à portée radio), un identifiant éphémère + drapeaux + expiration circulent, le reçu contient horodatage/`place_id`/hash. Une caméra tierce peut envoyer ce qu'elle veut ; PERIMETER ne le garantit pas. | Bloc confidentialité §2.4 : lister ce qui est diffusé, ce qui reste local dans l'implémentation de référence, et ce que le projet ne contrôle pas. |
| R6 | `SPEC.md:19-21` « le prouver par un reçu » ; `SPEC-V2.md:272` le hash « prouve quel signal a été respecté » ; `PLACE.md:149-150` « un reçu falsifié se vérifie » | Un hash prouve la correspondance reçu↔signal, pas le respect effectif. Un reçu signé faux se vérifie cryptographiquement ; seule la signature rend le mensonge attribuable (`SPEC-V2.md:303-308`, correct). `PLACE.md:149-150` contredit ce point. | « Le reçu déclare ; la signature attribue la déclaration. Aucun reçu ne prouve qu'une caméra cachée ou malhonnête n'a rien stocké. » |
| R7 | `SPEC.md:217-225` « signal technique que les régulateurs ont appelé de leurs vœux (CNIL… CEPD… l'enregistrement doit être clairement apparent) » | Surinterprétation : CNIL/CEPD ont appelé à la vigilance, à la transparence et à des mesures de minimisation, pas à PERIMETER ni à un signal de refus. « Doit » transforme une recommandation en règle. Risque d'approbation implicite inventée. | « La CNIL et le CEPD ont appelé à la vigilance, à une transparence effective et à des mesures de minimisation comme le floutage des passants. Ils n'ont ni approuvé ni demandé PERIMETER. » |
| R8 | `PLACE.md:55-59` panneau : « votre visage est flouté en direct, vous n'êtes pas identifié, rien n'est stocké — et vous recevez un reçu » | Promesse absolue d'un lieu, sans exception caméras de sécurité/vidéoprotection, sans échec, sans périmètre. Si le lieu conserve des images de sécurité, le panneau est trompeur. | Panneau §2.5 : nommer les caméras concernées, exclure explicitement la sécurité, donner un contact droits. |
| R9 | `SPEC.md:163-164` HMAC : « prouver que le signal vient bien de l'appareil qui l'émet, pas d'un tiers qui usurpe » | Un HMAC à secret d'appareil ne prouve l'origine que pour qui détient/vérifie le secret ; une caméra tierce ne peut pas vérifier sans partager le secret, ce qui détruirait la preuve. Et un signal non signé est accepté (`SPEC.md:173-174`). | « Le HMAC v0.1 est un mécanisme d'intégrité de démonstration ; il ne prouve pas l'origine à une caméra tierce. Ed25519 prouve la possession d'une clé tournante, pas une identité. » |
| R10 | `GLASSES.md:62-65` « un indicateur visible doit être allumé (c'est déjà la règle demandée par les régulateurs) » ; `GLASSES.md:40-61` « doivent » répété | Le CEPD recommande/encourage, il n'a pas édicté une règle PERIMETER ni une obligation générale d'indicateur sous cette forme. Confusion exigence du protocole / obligation légale. | « Pour prétendre respecter PERIMETER, des lunettes devraient… Le CEPD recommande des indicateurs effectifs et difficiles à contourner ; ce n'est pas une obligation de respecter PERIMETER. » |

### Orange

| # | Citation | Problème | Correction |
|---|---|---|---|
| O1 | `README.md:21-23` « aucun moyen de dire, dans une forme qu'une machine peut obéir, "ne m'enregistre pas" » | Absolu contestable : GPC, notifications de proximité, réglages de plateforme, refus verbal, droit d'opposition existent, sans équivalent physique général. | « aucun moyen général, ouvert et lisible par les capteurs physiques autour de nous » |
| O2 | `SPEC.md:218-220` « la CNIL indique que le consentement est requis en principe et que l'exemption domestique… n'est pas tranchée » | Daté/incomplet après CEPD 1/2026 : exemption étroite clarifiée, consentement souvent difficile pour les non-utilisateurs, intérêt légitime au cas par cas. | Remplacer par le résumé `CADRE-LEGAL.md` §2.2/§2.6. |
| O3 | `PRIVACY.md:63-69` « Tes droits » = désactiver/désinstaller seulement | Omet les droits RGPD face aux responsables (accès, opposition, effacement, réclamation CNIL) et un contact non public. `PRIVACY.md:71-76` renvoie aux issues GitHub publiques : inadapté pour une demande personnelle. | Bloc droits §2.4 + canal de contact privé à créer avant publication store. |
| O4 | `SPEC.md:94-107` exceptions `allow: doctor` (scope libre) ; `README.md:53-54` | Un scope texte n'authentifie pas un médecin/lieu, ne vaut pas consentement éclairé, peut révéler un contexte de santé. Un tiers peut invoquer le scope. | Étiqueter « exemple de design non sécurisé ; ne vaut pas consentement ; authentification du destinataire à concevoir ». |
| O5 | `PLACE.md:69-70` `no-retain` : « pas de stockage, pas de journal » | Conflit possible avec journalisation d'accès/sécurité et accountability. | « Pas d'image/son retenu, pas de journal des personnes protégées ; les journaux d'accès opérateurs requis par la loi/sécurité restent, sans identifiant de personne protégée. » |
| O6 | `VISION.md:27-32` métro/café, « 0 image stockée » | Vision étiquetée en tête de document, mais extractible comme promesse, et le métro relève de la vidéoprotection/sécurité. | Répéter « vision 2036, pas un état actuel ni un droit » dans la section, et exclure la sécurité de la promesse de non-rétention. |
| O7 | `SPEC.md:184-188` « Ne jamais envoyer… L'appariement est local et éphémère » | Exigence de design présentée comme fait ; l'appariement signal↔visage n'est pas démontré. | « Exigence pour prétendre respecter PERIMETER : … Mécanisme d'appariement à démontrer ; en cas de doute, flouter tout le monde ou ne pas enregistrer. » |
| O8 | `PRIVACY.md:20-22` reçu `place_id` « jamais une position » | Un `place_id` + horodatage révèle une présence dans un lieu à une heure : c'est une information de localisation fonctionnelle, même sans GPS. | « Pas de coordonnées GPS ; un `place_id` optionnel + horodatage peuvent révéler une présence, ils restent locaux et ne doivent pas être publiés en série. » |

### Jaune

- `README.md:25-41`, `SPEC.md` sources : chiffres CNIL à citer avec
  date du sondage et date de publication distinctes ; ne pas
  transformer « risque perçu » en « illégalité ». Vérifier chaque
  chiffre non-CNIL à sa source primaire avant presse.
- « Personnes protégées » (`VISION.md:178-200`) : métrique noble,
  mais « protégée » doit rester défini comme « reçu vérifié reçu »,
  pas comme protection juridique ou physique garantie.
- « Gratuit à respecter » : vrai pour la licence du protocole, faux
  si on inclut intégration, tests, AIPD, panneau, support des droits.
  Dire « licence gratuite ; mise en œuvre à la charge de l'adoptant ».

### Ce qui est déjà bien formulé (à garder)

- `README.md:78-82`, `SPEC.md:23`, `SPEC.md:31-32`, `VISION.md:78-83`,
  `VISION.md:114-117` : signal technique, pas un droit opposable,
  statut RGPD non établi.
- `EUDI.md:3-9`, `EUDI.md:53-72` : non intégré, aucun attribut, pas
  d'identité dans le signal.
- `SPEC-V2.md:303-308`, `VERIFY.md` (principe) : signature = origine,
  pas honnêteté.
- `STORE.md:105-107` : interdits « invisible / droit légal /
  reconnaissance bloquée partout » — étendre cette liste à tout le
  dépôt.

---

## 2. Blocs prêts à insérer

### 2.1 Accroche README / site (FR)

> PERIMETER est un protocole ouvert et local qui permet à une
> personne d'exprimer, dans un format lisible par une machine, une
> demande simple : « ne pas enregistrer mon visage, ne pas
> m'identifier, ne pas me retenir, ne pas utiliser ma voix ». Une
> caméra, des lunettes ou un robot **configurés pour le respecter**
> doivent alors flouter avant tout stockage, ne pas identifier, ne
> pas retenir, et émettre un reçu déclarant ce qu'ils ont fait.
>
> PERIMETER est un **signal technique volontaire, pas un droit
> nouveau**. Il ne remplace ni le consentement, ni le RGPD, ni le
> droit à l'image, et il ne s'impose ni aux caméras de sécurité, ni
> aux capteurs qui ne l'ont pas adopté. Aujourd'hui, aucun fabricant
> ne l'a adopté : le projet publie la spécification, une
> implémentation de référence et une démonstration étiquetée comme
> telle, pour permettre à des lieux et à des fabricants de
> l'expérimenter et à des régulateurs de le commenter.

### 2.2 Accroche (EN)

> PERIMETER is an open, local protocol that lets a person express,
> in a machine-readable form, a simple request: "do not record my
> face, do not identify me, do not retain me, do not use my voice."
> A camera, glasses or robot **configured to honour it** must then
> blur before storage, not identify, not retain, and issue a receipt
> declaring what it did.
>
> PERIMETER is a **voluntary technical signal, not a new legal
> right**. It does not replace consent or data-protection law, and
> it does not bind security cameras or sensors that have not adopted
> it. No manufacturer has adopted it yet.

### 2.3 Reçu (à côté de tout exemple « 0 stockée »)

> Exemple de reçu **déclaré par l'émetteur** : « 2 caméras vues,
> 2 ont déclaré avoir respecté le signal, 0 image déclarée stockée ».
> Un reçu vérifié prouve la correspondance avec un signal et, s'il
> est signé, l'origine et l'intégrité de la déclaration. Il ne prouve
> pas qu'une caméra cachée, non compatible ou malhonnête n'a rien
> enregistré.

### 2.4 Confidentialité (remplace « aucune donnée collectée »)

> **Ce que fait l'implémentation de référence.** Aucun compte n'est
> requis. Les réglages et la clé privée restent sur l'appareil. Quand
> vous activez PERIMETER, votre appareil **diffuse** à portée radio
> un signal contenant la version du protocole, vos 4 drapeaux, une
> expiration et un identifiant éphémère tournant ; le signal complet
> peut être lu via GATT ou un fichier `.well-known` si vous le
> publiez. Ce signal ne contient ni nom, ni photo, ni gabarit facial,
> mais un identifiant éphémère reste une donnée à traiter avec soin :
> il peut singulariser une présence à un moment donné.
>
> **Ce que le projet ne contrôle pas.** Une caméra tierce, un lieu ou
> un fabricant qui reçoit le signal décide de son comportement.
> PERIMETER ne peut pas garantir qu'il floute, qu'il n'envoie rien à
> un serveur, ou qu'il ne stocke rien. Seul un engagement public de
> cet adoptant, des tests et un reçu signé rendent un manquement
> attribuable.
>
> **Vos droits.** Vous pouvez désactiver le signal à tout moment.
> Face à un lieu ou un fabricant qui vous a filmé/enregistré, vous
> disposez des droits prévus par le RGPD (information, accès,
> opposition, effacement selon les cas) et vous pouvez saisir la
> CNIL. Le contact pour exercer ces droits est celui de l'adoptant
> concerné, publié sur son panneau et sa page PERIMETER.

### 2.5 Panneau de lieu (modèle honnête)

> **Ici, certaines caméras respectent PERIMETER.**
> Si vous avez activé le signal « ne me capte pas », les caméras
> [préciser : accueil / salle, hors caméras de sécurité] sont
> configurées pour flouter votre visage avant stockage, ne pas vous
> identifier et ne pas retenir d'image ou de son vous concernant.
> Vous pouvez demander un reçu déclarant ce qui a été fait.
>
> Les caméras de sécurité de ce lieu restent régies par
> [l'autorisation de vidéoprotection / notre politique de
> vidéosurveillance] : elles peuvent enregistrer et conserver des
> images dans les conditions affichées à l'entrée. PERIMETER ne les
> éteint pas.
>
> Une question, un non-respect, exercer vos droits : [contact réel].
> Détails : [URL]. PERIMETER est un signal volontaire, pas un droit
> nouveau.

### 2.6 EUDI Wallet (remplace toute mention au présent)

> L'EUDI Wallet n'est **pas intégré** à PERIMETER aujourd'hui :
> aucun code ne parle à un portefeuille, aucun attribut d'identité
> n'entre dans le signal, et aucun portefeuille ne diffuse un signal
> « ne me capte pas ». Le règlement (UE) 2024/1183 prévoit la mise à
> disposition d'au moins un portefeuille par État membre au plus tard
> le 24 décembre 2026, et des obligations d'acceptation limitées à
> certaines catégories de parties utilisatrices, à la demande
> volontaire de l'utilisateur. Une piste future serait de confier au
> portefeuille la garde d'une clé pseudonyme tournante, sans révéler
> d'identité aux capteurs. Cette piste suppose des réponses
> techniques et institutionnelles qui n'existent pas encore
> (voir `EUDI.md` et `legal/EUDI-ANGLE.md`).

### 2.7 Régulateurs (remplace « appelé de leurs vœux »)

> En 2026, la CNIL a appelé à la vigilance sur les lunettes
> connectées et le CEPD a publié une première déclaration soulignant
> les défis de transparence et encourageant des mesures de
> minimisation, comme flouter les passants sur l'appareil et limiter
> le stockage par défaut. PERIMETER explore une réponse technique à
> ce problème. **La CNIL et le CEPD n'ont ni approuvé ni demandé
> PERIMETER**, et le statut juridique d'un signal « ne me capte pas »
> reste à établir.

### 2.8 Lunettes / fabricants

> Ce document décrit ce que des lunettes devraient faire **pour
> prétendre respecter PERIMETER**. Il ne dit pas qu'un fabricant y
> est légalement tenu, ni qu'un modèle actuel le fait. Un fabricant
> qui annonce une compatibilité doit publier le périmètre exact
> (fonctions, échecs possibles, traitement cloud ou local, durée de
> conservation) et se soumettre à des tests reproductibles.

### 2.9 Presse — phrase de sécurité

> « PERIMETER ne rend personne invisible. Il rend un refus lisible
> par les machines, pour que les lieux et les fabricants qui veulent
> le respecter puissent le faire — et le prouver par un engagement
> vérifiable, pas par un slogan. »

### 2.10 Formulations interdites (liste à étendre partout)

- « droit légal / droit opposable / la loi vous protège avec
  PERIMETER »
- « invisible, intraçable, protégé partout, 100 %, garanti »
- « aucune donnée, rien n'est envoyé » sans périmètre
- « 0 stockée » sans « déclaré par l'émetteur »
- « approuvé / demandé par la CNIL, le CEPD, l'UE, Meta, Apple,
  Google »
- « conforme RGPD / AI Act » sans traitement précis évalué
- « dans votre EUDI Wallet » au présent
- « bloque la reconnaissance faciale » (dire : « demande de ne pas
  identifier ; un capteur compatible s'engage à ne pas le faire »)

---

## 3. Ordre de correction conseillé

1. R1/R2 (EUDI au présent) et R7 (régulateurs) : contradictions et
   approbation implicite, risque immédiat en outreach.
2. R3/R4/R8 (promesses au présent, panneau) : avant tout pilote lieu.
3. R5/O3 (confidentialité et droits) : avant toute soumission store.
4. R6/R9 (reçu, HMAC) : avant toute affirmation « prouvé/vérifiable »
   en presse.
5. R10/O2/O4/O5/O7 : alignement spec et guides adoptants.
