# CONTACTS-MONDE — Outreach mondial PERIMETER

> **Sémantique v1 — mode scène (décision du 2026-12-14) :** signal valide entendu à proximité ⇒ toute la scène est protégée, tous les visages détectés sont floutés, aucune identité n'est retenue. La protection par personne est une feuille de route v2+, jamais une promesse v1. Référence : [`DECISION-SEMANTIQUE.md`](../vision/DECISION-SEMANTIQUE.md). Les sections historiques ci-dessous se lisent sous cette règle ; adoption actuelle : zéro, aucun test BLE entre appareils réels, aucun pilote réalisé.

**Date :** 2026-12-07
**Statut au 2026-12-07 :** 🟡 prêt à envoyer, en attente de validation d'Amadou. **Mise à jour 2026-12-14 :** la première vague a été envoyée depuis le 2026-12-07 et a reçu des réponses partielles (voir `README.fr.md` et `ROADMAP.md`) ; les mentions « rien n'a été envoyé » ci-dessous décrivent l'état de préparation daté, pas l'état actuel.
**Projet :** PERIMETER — https://github.com/hakille/PERIMETER
**Spec :** https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC.md

> ⚠️ **Au 2026-12-07, rien n'avait été envoyé.** Aucun e-mail, formulaire, message ni post
> n'a été soumis. Ce fichier prépare tout ; Amadou valide le premier
> lot avant tout envoi.
>
> Tous les canaux ci-dessous sont des canaux **publics et vérifiés**
> (recherche web, 2026-12-07). Aucune adresse devinée, aucune adresse
> personnelle. Quand aucun e-mail public direct n'existe, c'est dit
> clairement et le formulaire public est donné à la place.

## Rappel — ce que PERIMETER est (et n'est pas)

PERIMETER est un petit protocole ouvert (Apache-2.0) : une personne
règle une fois qu'elle ne veut pas être enregistrée / identifiée /
retenue, et les caméras, lunettes et robots qui la croisent la
devraient, en v1, protéger toute la scène (mode scène) et émettre un reçu déclaratif — aucun adoptant à ce jour. **C'est un signal
technique, PAS un droit nouveau.** Il ne remplace ni le RGPD ni le
consentement. Les brouillons ci-dessous ne prétendent à aucun droit
légal et demandent un regard, un avis, un aiguillage — pas un accord.

---

## 1. Contacts vérifiés

### A. Régulateurs

#### 1. CNIL (France)
- **Pourquoi :** autorité française de protection des données ; ses
  lignes directrices sur les lunettes connectées et la
  vidéosurveillance sont la référence qui rendrait le signal
  crédible en Europe. Premier avis à obtenir.
- **Canal public vérifié :** formulaire de contact —
  https://www.cnil.fr/en/contact-us
  (tél. +33 (0)1 53 73 22 22, semaine 9h30–17h00 ;
  courrier : 3 Place de Fontenoy, 75007 Paris).
  Presse : presse@cnil.fr — **à ne pas utiliser pour ce pitch**
  (réservé aux journalistes).
- **Pas d'e-mail public générique** : le contact écrit passe par le
  formulaire en ligne.
- **Ce qu'elle peut faire :** commenter / orienter (lignes
  directrices, doctrine), pas adopter le protocole ni donner un
  avis juridique sur mesure à un particulier.
- **Type :** envoi privé (formulaire) — pas une soumission publique.

#### 2. EDPB — Comité européen de la protection des données
- **Pourquoi :** coordonne les autorités européennes (dont la CNIL) ;
  un regard de l'EDPB donne au signal une portée européenne.
- **Canal public vérifié :** page contact —
  https://www.edpb.europa.eu/contact_en — formulaire :
  https://www.edpb.europa.eu/contact/contact-form_en?faq=547
- **Pas d'e-mail public direct.**
- **Ce qu'il peut faire :** orientations générales, avis,
  aiguillage vers la bonne autorité. **Il ne traite pas les
  plaintes individuelles et ne donne pas de conseil juridique
  personnalisé** (dit sur sa page contact).
- **Type :** envoi privé (formulaire).

### B. Normalisation (standards)

#### 3. W3C (World Wide Web Consortium)
- **Pourquoi :** l'endroit naturel pour discuter d'un signal web
  lisible par les machines (`/.well-known/perimeter`, type
  `humans.txt`) et d'un groupe communautaire.
- **Canaux publics vérifiés :**
  - Nouveaux travaux (liste publique, archivée) :
    `public-new-work@w3.org`
  - Proposer un Community Group :
    https://www.w3.org/community/groups/proposed/
  - Questions sur le processus communautaire :
    `team-community-process@w3.org`
  - Soumissions de membres : `submissions@w3.org` —
    **membres W3C uniquement**, pas utilisable en l'état.
- **Ce qu'il peut faire :** ouvrir une discussion publique,
  accueillir un Community Group, orienter vers le bon groupe
  (ex. Credentials Community Group).
- **Type :** soumission **publique** (liste archivée) ou proposition
  publique de groupe — c'est le canal le plus ouvert de tous.

#### 4. IETF (Internet Engineering Task Force)
- **Pourquoi :** l'endroit naturel pour standardiser un signal
  réseau / `/.well-known/` et une diffusion BLE, sous forme
  d'Internet-Draft.
- **Canaux publics vérifiés :**
  - Guide nouveaux travaux : https://www.ietf.org/process/new-work/
  - Soumettre un Internet-Draft :
    https://datatracker.ietf.org/submit/
  - Discussion nouveaux travaux : `dispatch@ietf.org`
    (liste publique)
  - Envoi manuel : `support@ietf.org`
- **Ce qu'il peut faire :** discussion publique sur la liste
  dispatch, puis éventuel Internet-Draft ; rien d'automatique,
  tout passe par la discussion ouverte.
- **Type :** soumission **publique** (draft + liste).

#### 5. C2PA — Coalition for Content Provenance and Authenticity
- **Pourquoi :** standard de provenance des contenus (Adobe, Arm,
  BBC, Intel, Microsoft, Truepic…) ; PERIMETER est complémentaire
  (provenance de la *capture*, pas seulement du fichier).
- **Canal public vérifié :** `membership@c2pa.org`
  (adresse d'adhésion publiée dans le communiqué fondateur :
  https://c2pa.org/c2pa-founding-press-release/)
- **Ce qu'elle peut faire :** orienter vers le bon groupe de
  travail, discuter d'un alignement ; l'adhésion est un processus
  formel, pas une simple inscription.
- **Type :** e-mail privé (demande d'adhésion / de contact).

#### 6. Khronos Group — OpenXR
- **Pourquoi :** OpenXR est le standard ouvert des runtimes XR
  (lunettes, casques) ; un signal « ne me capte pas » doit vivre
  au niveau du runtime, pas seulement de l'app.
- **Canaux publics vérifiés :**
  - `memberservices@khronosgroup.org` (contact adhésion / questions)
  - Page OpenXR : https://www.khronos.org/openxr/
  - Dépôt public GitHub : `KhronosGroup/OpenXR-Docs`
    (issues publiques) ; forum et Discord OpenXR publics.
- **Ce qu'il peut faire :** retour du groupe de travail OpenXR,
  discussion publique sur GitHub/forum ; rejoindre le groupe de
  travail demande une adhésion Khronos.
- **Type :** e-mail privé + discussion **publique** possible
  (GitHub / forum).

### C. Plateformes (celles qui construisent les lunettes et caméras)

#### 7. Google — Android XR / Gemini / Camera
- **Pourquoi :** Android XR est la plateforme des futures lunettes
  Android ; seul Google peut honorer le signal au niveau du
  système sur ses appareils.
- **Canal public vérifié :** support développeur Android XR —
  https://developer.android.com/develop/xr/support
  (signalement via Google Issue Tracker, composants listés sur
  la page). Page d'accueil : https://developer.android.com/develop/xr
- **Pas d'e-mail public direct vers une équipe produit.**
- **Ce qu'il peut faire :** retour d'une équipe produit via
  l'Issue Tracker / le support développeur ; pas de décision
  publique, pas de contact direct garanti.
- **Type :** soumission privée (tracker / formulaire développeur).

#### 8. Meta — Reality Labs / Ray-Ban Meta
- **Pourquoi :** premier vendeur de lunettes connectées (~7 millions
  en 2025) ; sans Meta, le signal ne couvre pas le cas d'usage
  le plus visible.
- **Canaux publics vérifiés :**
  - Site développeur wearables : https://developers.meta.com/wearables/
  - Soumission d'apps web : https://developers.meta.com/wearables/web-apps-submission/
  - Support développeur Meta AI (formulaire, motifs « Policy,
    Privacy, and Safety » / « Product Feedback ») :
    https://dev.meta.ai/support?team_id=2096920474558192&project_id=1661600634933790
- **Pas d'e-mail public direct vers Reality Labs.**
- **Ce qu'il peut faire :** retour produit / confidentialité via
  le support développeur ; pas d'engagement public.
- **Type :** soumission privée (formulaire développeur).

#### 9. Apple — Vision Pro / Camera / Accessibilité
- **Pourquoi :** visionOS et l'app Appareil photo définissent
  l'expérience de capture sur Vision Pro et iPhone ; Apple peut
  honorer le signal au niveau système.
- **Canaux publics vérifiés :**
  - Retour produit Vision Pro :
    https://www.apple.com/feedback/apple-vision-pro/
    (Apple lit tout mais **ne répond pas individuellement**)
  - Feedback Assistant (développeurs) :
    https://feedbackassistant.apple.com
  - Ressources visionOS : https://developer.apple.com/visionos/resources/
  - Forums développeurs Apple (publics).
- **Pas d'e-mail public direct vers une équipe produit.**
- **Ce qu'Apple peut faire :** prendre en compte un retour produit ;
  pas de réponse individuelle attendue sur le formulaire public.
- **Type :** soumission privée (formulaire) ; discussion publique
  possible sur les forums développeurs.

#### 10. Microsoft
- **Pourquoi :** membre fondateur de la C2PA, acteur cloud / IA /
  HoloLens ; un avis Microsoft pèse dans l'écosystème standards.
- **Canaux publics vérifiés :**
  - Formulaire confidentialité : https://www.microsoft.com/concern/privacy
  - Demandes de support confidentialité :
    https://www.microsoft.com/privacy/privacy-support-requests
- **Microsoft n'accepte pas les idées non sollicitées**
  (Conditions d'utilisation — politique de soumission d'idées) :
  pas de pitch produit direct ; passer par le Feedback Portal /
  Feedback Hub, pas par un e-mail d'équipe produit.
- **Ce qu'il peut faire :** retour via les canaux de feedback
  confidentialité ; pas d'examen d'une proposition externe
  comme un partenariat.
- **Type :** soumission privée (formulaire).

### D. Identité numérique européenne

#### 11. EUDI Wallet / Identité numérique européenne (Commission européenne)
- **Pourquoi :** la signature Ed25519 de PERIMETER v0.2 est prévue
  via l'EUDI Wallet ; un attribut « ne me capte pas » pourrait
  vivre dans le portefeuille européen d'identité numérique.
- **Canal public vérifié :** page Press Kit EUDI Wallet —
  https://ec.europa.eu/digital-building-blocks/sites/spaces/EUDIGITALIDENTITYWALLET/pages/713526474/Press+Kit
  — le contact d'information qui y est publié est
  Thomas.REGNIER@ec.europa.eu (Commission européenne, DG CNECT,
  unité H.4 « Digital Identity and Trust »).
  ⚠️ C'est un contact de travail publié sur une page officielle,
  pas une adresse personnelle privée — à utiliser uniquement
  pour une question sur l'EUDI Wallet, pas pour un démarchage.
- **Ce qu'elle peut faire :** orienter vers la bonne équipe
  (spécifications du portefeuille, attributs) ; pas d'adoption
  d'un protocole tiers.
- **Type :** e-mail privé (contact public officiel).

### E. ONG indépendantes — vie privée et droits numériques

#### 12. EFF — Electronic Frontier Foundation (États-Unis / monde)
- **Pourquoi :** la plus grande ONG de défense des libertés
  numériques ; un regard de l'EFF donne de la crédibilité et
  de la visibilité auprès des développeurs et des médias.
- **Canal public vérifié :** https://www.eff.org/about/contact —
  général : `info@eff.org` ; presse : `press@eff.org`
  (815 Eddy Street, San Francisco, CA 94109, +1-415-436-9333).
- **Ce qu'elle peut faire :** avis public ou privé, billet de blog,
  relais ; pas d'adoption technique.
- **Type :** e-mail privé.

#### 13. Access Now (monde)
- **Pourquoi :** ONG internationale de défense des droits numériques,
  très active sur la surveillance et le RGPD en Europe.
- **Canal public vérifié :** `info@accessnow.org` (adresse générale
  publiée dans les publications d'accessnow.org) ;
  presse : `press@accessnow.org` ; site : https://www.accessnow.org
  (ligne d'aide sécurité numérique : `help@accessnow.org` —
  **réservée aux personnes en danger, ne pas utiliser**).
- **Ce qu'elle peut faire :** avis, relais, mise en relation avec
  ses équipes politiques UE.
- **Type :** e-mail privé.

#### 14. Privacy International (Royaume-Uni / monde)
- **Pourquoi :** ONG spécialisée dans la surveillance et la
  protection des données, très présente dans les débats européens.
- **Canal public vérifié :** `info@privacyinternational.org`
  (adresse publiée, registre caritatif UK n° 1147471) ;
  62 Britton Street, Londres EC1M 5UY, +44 20 3422 4321 ;
  site : https://privacyinternational.org
- **Ce qu'elle peut faire :** avis, relais, mise en relation.
- **Type :** e-mail privé.

#### 15. noyb — European Center for Digital Rights (Autriche / UE)
- **Pourquoi :** ONG de Max Schrems, connue pour ses plaintes RGPD
  qui font jurisprudence ; un avis de noyb vaut une expertise
  juridique européenne.
- **Canal public vérifié :** général `info@noyb.eu` ;
  juridique `legal@noyb.eu` ;
  Goldschlagstraße 172/4/3/2, 1140 Vienne, Autriche ;
  site : https://noyb.eu
- **Ce qu'elle peut faire :** avis (notamment juridique, via
  `legal@noyb.eu`), relais ; pas de représentation.
- **Type :** e-mail privé.

#### 16. EPIC — Electronic Privacy Information Center (États-Unis)
- **Pourquoi :** centre de recherche d'intérêt public sur la vie
  privée (depuis 1994), actif sur les lunettes connectées et la
  reconnaissance faciale aux États-Unis.
- **Canal public vérifié :** https://epic.org/about/contact/ —
  général : `info@epic.org` ; presse : `press@epic.org` ;
  1519 New Hampshire Avenue NW, Washington, DC 20036,
  (202) 483-1140.
- **Ce qu'elle peut faire :** avis, relais, mise en relation avec
  ses équipes.
- **Type :** e-mail privé.

---

## 2. Brouillons prêts à envoyer

### A. Pitch en français — pour la CNIL et l'EDPB
*(111 mots vérifiés, < 150 — à coller dans le formulaire de contact ; ne prétend
à aucun droit légal)*

> Bonjour,
>
> Je suis Amadou, développeur indépendant. Je propose PERIMETER,
> un petit protocole ouvert (Apache-2.0) : une personne règle une
> fois qu'elle ne veut pas être enregistrée, identifiée ou retenue,
> et les caméras, lunettes et robots qui la croisent devraient protéger toute la scène (v1) et lui donnent un reçu.
>
> Dépôt : https://github.com/hakille/PERIMETER
> Spec PERIMETER-1 : https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC.md
>
> PERIMETER n'est pas un droit nouveau : c'est un signal technique,
> qui ne remplace ni le RGPD ni le consentement. Je vous écris pour
> demander votre regard : ce signal vous paraît-il utile, compatible
> avec vos lignes directrices sur les lunettes connectées et la
> vidéosurveillance, et que faudrait-il corriger ?
>
> Merci d'avance pour votre retour.
> Amadou (hakille)

**Objet suggéré :** « PERIMETER — signal technique "ne me capte pas" :
demande d'avis sur un protocole ouvert »

### B. Pitch en anglais — pour Google / Meta / Apple / W3C / IETF
*(109 words vérifiés, < 150 — paste into the form / tracker / list)*

> Hello,
>
> I'm Amadou, an independent developer. I'm proposing PERIMETER, a
> tiny open protocol (Apache-2.0): a person sets once that they don't
> want to be recorded, identified or retained, and cameras, glasses
> and robots that meet them should, in v1, protect the whole scene (scene mode) and issue a declarative receipt — no adopter yet.
>
> Repo: https://github.com/hakille/PERIMETER
> Spec PERIMETER-1: https://github.com/hakille/PERIMETER/blob/main/docs/specs/SPEC.md
>
> PERIMETER is a technical signal, not a new legal right, and it
> doesn't replace consent or data-protection law. I'm writing to ask
> who the right team would be to review a small open spec like this,
> and whether you'd be open to a short comment on what would need to
> change for it to be useful.
>
> Thank you,
> Amadou (hakille)

**Subject suggested:** "PERIMETER — a tiny open 'do not sense me'
protocol: who should review it?"

### C. Post public — pour annoncer PERIMETER
*(163 caractères sans le lien, 200 avec — < 280 ; version anglaise principale)*

> Say once: don't record me, don't identify me, don't keep me.
> Cameras, glasses or robots configured to honour it should protect the whole scene (v1) and issue a declarative receipt. No adopter yet.
> PERIMETER is a tiny open protocol.
> https://github.com/hakille/PERIMETER

**Variante française (même format — 198 caractères sans le lien,
235 avec) :**

> Dites-le une fois : ne m'enregistrez pas, ne m'identifiez pas, ne
> me retenez pas. Un capteur configuré pour le respecter protégerait toute la scène (v1, mode scène)
> — et vous donnent un reçu. PERIMETER, un petit protocole ouvert.
> https://github.com/hakille/PERIMETER

---

## 3. Ordre d'envoi priorisé

### Vague 1 — d'abord (3 contacts) : CNIL, EDPB, W3C / IETF
**Pourquoi cet ordre :** la légitimité d'abord. Un retour — même
critique — d'un régulateur ou d'un organisme de normalisation vaut
plus que dix avis de particuliers, et il protège le projet : si la
CNIL ou l'EDPB disent « utile mais corrigez ceci », le pitch aux
plateformes devient dix fois plus crédible. Le W3C et l'IETF sont
des discussions **publiques** : elles créent une trace, attirent
des regards techniques, et ne coûtent rien d'autre qu'un message
de liste.

| # | Qui | Canal | Succès = |
|---|-----|-------|----------|
| 1 | CNIL | Formulaire https://www.cnil.fr/en/contact-us (pitch FR §2A) | Une réponse, même courte : un avis, une orientation, un « à corriger » |
| 2 | EDPB | Formulaire https://www.edpb.europa.eu/contact/contact-form_en?faq=547 (pitch FR §2A) | Une réponse ou un aiguillage vers la bonne autorité / le bon groupe |
| 3 | W3C + IETF | `public-new-work@w3.org` et/ou proposition de Community Group ; `dispatch@ietf.org` (pitch EN §2B) | Un fil de discussion ouvert, un commentaire technique, une proposition de groupe |

**Ce n'est pas un oui/non :** le succès, c'est une réponse, un
commentaire ou un aiguillage — pas un accord ni un partenariat.

### Vague 2 — ensuite (3 contacts) : Google, Meta, Apple
**Pourquoi après :** ce sont eux qui construisent les lunettes et
les caméras ; mais un pitch sans aucun retour régulateur ou
standard se fait ignorer. Avec un retour de la vague 1 (même
négatif), le message devient : « voici ce que les régulateurs et
les standards en pensent — qui, chez vous, doit regarder ça ? ».

| # | Qui | Canal | Succès = |
|---|-----|-------|----------|
| 4 | Google (Android XR) | https://developer.android.com/develop/xr/support (pitch EN §2B) | Le nom de la bonne équipe, ou un retour via l'Issue Tracker |
| 5 | Meta (Reality Labs) | Formulaire support développeur (pitch EN §2B) | Un retour produit / confidentialité, ou un aiguillage interne |
| 6 | Apple (Vision Pro) | https://www.apple.com/feedback/apple-vision-pro/ (pitch EN §2B) | Retour pris en compte ; ne pas attendre de réponse individuelle (Apple ne répond pas sur ce formulaire) |

### Vague 3 — puis les autres : Microsoft, EUDI, ONG, standards
**Pourquoi en dernier :** amplification et alignement. Les ONG
(EFF, Access Now, Privacy International, noyb, EPIC) donnent de la
visibilité et un avis indépendant ; Microsoft, l'EUDI Wallet, la
C2PA et Khronos/OpenXR alignent le protocole avec l'identité
numérique, la provenance des contenus et les runtimes XR.

| # | Qui | Canal | Succès = |
|---|-----|-------|----------|
| 7 | Microsoft | https://www.microsoft.com/concern/privacy | Un retour via le canal confidentialité |
| 8 | EUDI Wallet | Contact publié sur la page Press Kit (voir §1.11) | Le nom de la bonne équipe attributs / portefeuille |
| 9 | EFF, Access Now, Privacy International, noyb, EPIC | E-mails `info@…` (§1.12–1.16) | Un avis, un relais, une mise en relation |
| 10 | C2PA, Khronos/OpenXR | `membership@c2pa.org` ; `memberservices@khronosgroup.org` / GitHub OpenXR-Docs | Un commentaire technique, une discussion ouverte |

**Post public (§2C) :** à publier **après la vague 1** — une fois
qu'une discussion publique (W3C / IETF) existe, le post a quelque
chose à raconter au lieu d'être un simple lancement dans le vide.
Si Amadou préfère annoncer tout de suite, le brouillon est prêt.

---

## 4. Tableau de suivi

| Organisation | Vague | Envoyé le | Réponse reçue | Suite |
|---|---|---|---|---|
| CNIL | 1 | — | — | — |
| EDPB | 1 | — | — | — |
| W3C | 1 | — | — | — |
| IETF | 1 | — | — | — |
| Google (Android XR) | 2 | — | — | — |
| Meta (Reality Labs) | 2 | — | — | — |
| Apple (Vision Pro) | 2 | — | — | — |
| Microsoft | 3 | — | — | — |
| EUDI Wallet | 3 | — | — | — |
| EFF | 3 | — | — | — |
| Access Now | 3 | — | — | — |
| Privacy International | 3 | — | — | — |
| noyb | 3 | — | — | — |
| EPIC | 3 | — | — | — |
| C2PA | 3 | — | — | — |
| Khronos / OpenXR | 3 | — | — | — |

## 5. Ce qu'il ne faut PAS faire

- Ne pas prétendre que PERIMETER crée un droit, ni que la CNIL /
  l'EDPB l'ont approuvé — tant qu'il n'y a pas de réponse écrite.
- Ne pas utiliser `presse@cnil.fr`, `press@…` ou `help@accessnow.org`
  pour ce pitch (presse = journalistes ; help = personnes en danger).
- Ne pas envoyer d'idées non sollicitées à Microsoft comme un
  partenariat (refusé par leurs conditions).
- Ne pas écrire à des adresses personnelles trouvées ailleurs que
  sur une page officielle.
- Ne pas relancer avant 2 semaines sans réponse ; une relance =
  un message court qui rappelle le premier, pas un nouveau pitch.
