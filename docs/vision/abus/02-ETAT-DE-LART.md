# ÉTAT DE L'ART — Comment les systèmes voisins traitent l'abus d'un refus anonyme

**Mission 2 — PERIMETER, abus du mode scène**
**Date :** 2026-12-14
**Contexte lu :** `../DECISION-SEMANTIQUE.md` (sémantique v1 : dès qu'un signal valide est entendu à proximité, tous les visages détectés de la scène sont floutés, aucune identité n'est retenue, l'annonce BLE non signée suffit à déclencher le flou, le reçu rend une fausse déclaration attribuable sans prouver le flou).
**Statut :** note de recherche. Pas un avis juridique. Aucun adoptant, pilote ou test terrain n'est revendiqué ici.

> **Question posée.** Amadou craint les abus du mode scène : n'importe qui peut émettre l'annonce anonyme et flouter la scène autour d'un appareil qui honore PERIMETER — y compris pour empêcher de filmer une scène légitime, gêner un lieu, ou se cacher. Comment les systèmes voisins — signaux de refus volontaires, zones sans photo, droit de l'image, recherche *bystander privacy*, floutage automatique — traitent-ils l'abus d'un refus anonyme ? Pour chaque précédent : mécanisme anti-abus, ce qui est transposable à PERIMETER, ce qui ne l'est pas et pourquoi.

---

## 0. Grille de lecture : quatre abus, pas un

L'état de l'art ne parle presque jamais d'« abus » au singulier. Il faut distinguer, car les remèdes ne sont pas les mêmes :

| Abus | Qui abuse | Exemple PERIMETER | Précédent type |
|---|---|---|---|
| **A1. Sur-déclenchement** (déni de service) | L'émetteur du refus | Émettre en permanence / de loin / en masse pour flouter une scène qu'on ne devrait pas pouvoir flouter | Brouilleur ; Yondr contourné à l'inverse ; `Disallow: /` abusif |
| **A2. Sous-honneur** (refus ignoré) | Le récepteur (caméra, site, lieu) | La caméra entend et ne floute pas, ou prétend flouter | DNT ignoré ; robots.txt ignoré par les crawlers IA ; LED Meta couverte |
| **A3. Usurpation / faux signal** | Un tiers | Rejouer, forger ou amplifier le signal d'autrui ; se faire passer pour un refuser légitime — ou pour un honoreur | User-Agent spoofé ; faux Googlebot |
| **A4. Évitement de responsabilité** (*accountability*) | Le refuser | Utiliser le flou de scène pour commettre un acte sans être identifiable, ou empêcher la preuve | Bodycams ; droit à l'information ; dashcams comme preuve |

Le mode scène v1 est **structurellement exposé à A1 et A4** (une présence anonyme produit un effet sur des tiers consentants), **volontairement exposé à A2** (signal non contraignant, comme robots.txt), et **partiellement exposé à A3** (annonce BLE non signée). Toute la littérature ci-dessous dit la même chose sous des formes différentes : **on ne supprime pas ces quatre abus à la fois sans réintroduire de l'identité ou de la contrainte.** On choisit lesquels on borne, par quel mécanisme, et on dit lesquels restent.

Trois variables décident, dans tous les précédents, si un refus anonyme tient :

1. **Le coût d'honorer vs le coût d'ignorer** pour le récepteur (incitation).
2. **La précision de la sémantique** : ce que « honorer » veut dire, de façon testable.
3. **L'ancrage** : loi, contrat de lieu, contrôle physique, ou simple convention.

---

## 1. robots.txt — la convention qui tient parce qu'honorer est gratuit et ignorer est cher

### Mécanisme

Fichier texte à adresse fixe (`/robots.txt`, 1994, formalisé seulement en 2022 par la RFC 9309) listant les chemins qu'un robot « devrait » éviter. Aucune authentification, aucune barrière technique : un crawler qui ignore le fichier reçoit la page comme si de rien n'était. La RFC dit explicitement que ces règles « ne sont pas une forme d'autorisation d'accès ».

### Pourquoi ça a tenu ~30 ans

Pas par la loi, pas par la technique : par **réciprocité d'intérêt**. Un moteur de recherche copie les pages pour envoyer des visiteurs au site ; le site veut être crawlé ; le moteur veut rester bienvenu et n'a aucun usage des pages interdites (panier, admin, doublons). Honorer coûte ~rien, ignorer risque le blocage IP / login / rate-limit — la vraie barrière, derrière le panneau. Plusieurs analyses récentes convergent sur cette lecture « handshake » : la convention tient tant que la respecter paie mieux que la rompre, et les crawlers IA ont cassé l'équation parce qu'ils copient sans renvoyer de trafic comparable — d'où fences, prix et procès en réponse.

Sources :
- https://botrepel.com/articles/robots-txt-and-ai-crawlers
- https://btw.media/en/a-request-that-is-not-a-rule
- https://stealthcloud.ai/cryptography/robots-txt-dead/
- https://botscope.io/blog/robots-txt-in-2026

### Abus observés

- **A2 (sous-honneur)** : crawlers qui ignorent, parsent sélectivement, ou tournent IP/User-Agent. Une étude citée de 2024 sur 42 crawlers d'entraînement IA n'en trouvait que 8 respectant systématiquement le fichier.
- **A3 (usurpation)** : le User-Agent est une chaîne auto-déclarée, trivialement forgeable. N'importe quel scraper peut se dire `Googlebot`. La parade n'est pas dans robots.txt mais à côté : vérification reverse-DNS / plages IP publiées, WAF, rate-limit. Règle d'or des praticiens : **ne jamais fonder une décision d'accès sur une chaîne auto-déclarée.**
  - https://scaplet.com/ai-crawlers/bad-bots
  - https://rankmeter.ai/blog/how-can-i-stop-my-site-from-being-crawled-by-fakes/
  - https://rankmeter.ai/blog/does-a-fake-user-agent-give-access-to-my-site/
- **A1 (sur-déclenchement)** : quasi absent, et c'est instructif. Le propriétaire du site est chez lui ; `Disallow: /` ne nuit qu'à lui-même (il disparaît de l'index). Le refus est **auto-infligé**, il ne s'impose pas à des tiers. Il n'y a donc pas d'équivalent du « flouter la scène des autres ».

### Transposable à PERIMETER

- Le modèle « volontaire, gratuit à honorer, pas d'autorité centrale, les lieux d'abord » est exactement celui revendiqué dans `DECISION-SEMANTIQUE.md` §5. robots.txt prouve qu'une convention sans loi peut durer des décennies **si** l'incitation est alignée.
- La leçon A3 : l'annonce BLE non signée est l'équivalent du User-Agent. Elle peut déclencher un comportement protecteur à bas coût (flouter), jamais un privilège (dé-flouter, `allow`, reçu vérifiable). C'est déjà la règle v1 ; l'état de l'art la confirme.
- La parade au sous-honneur n'est pas dans le signal mais dans l'environnement : réputation de l'honoreur, testabilité externe, et — pour les lieux — contrat/règlement intérieur (cf. §5).

### Non transposable, et pourquoi

- **La réciprocité n'existe pas pour PERIMETER.** Le site gagne des visiteurs ; la caméra qui floute ne gagne rien de la personne qui signale, et perd une image nette. L'incitation doit donc venir d'ailleurs : devoir du lieu (école, hôpital), différenciation produit, conformité RGPD, pression sociale. Sans cela, PERIMETER est dans la situation des crawlers IA, pas des moteurs de recherche.
- **Le refus robots.txt ne nuit pas aux tiers ; le mode scène, si.** Sur-flouter des consentants est un coût externe que robots.txt n'a jamais eu à gérer. C'est le point où l'analogie s'arrête et où commencent les §§5–8.
- Le web est **rejouable et journalisé** (logs serveur : on peut prouver qu'un crawler est venu). La captation physique est **irréversible et souvent sans témoin** : une fois le visage stocké, le flou tardif ne répare pas. D'où l'importance, propre à PERIMETER, du « ne rien écrire tant que l'état n'est pas connu ».

---

## 2. Do Not Track — l'échec par sémantique floue, sans loi, et signal discrédité

### Mécanisme

En-tête HTTP `DNT: 1` (proposé ~2009, Firefox 2011, soutenu par la FTC), demandant aux sites de ne pas suivre l'utilisateur entre sites. Volontaire. Groupe de travail W3C *Tracking Protection* chargé de définir « tracking » et la conformité ; fermé en 2019 sans standard contraignant. Apple a retiré DNT de Safari en 2019, en partie parce que le signal, minoritaire, aidait à *fingerprinter* les navigateurs.

### Pourquoi ça a échoué — trois causes, toutes documentées

1. **Aucune force légale.** La loi californienne de 2013 exigeait seulement de *dire* dans la politique de confidentialité comment on répond à DNT — « nous n'y répondons pas » était conforme.
2. **Sémantique jamais tranchée.** Arrêter toute collecte ? Seulement la pub ciblée ? L'analytics first-party compte-t-elle ? La fraude, le *frequency capping* ? Huit ans de débat, aucun consensus : chaque site pouvait revendiquer sa propre interprétation de « honorer ».
3. **Le coup du défaut.** En 2012, Microsoft active DNT par défaut dans Internet Explorer 10. L'industrie publicitaire en tire l'argument décisif : un signal activé par le vendeur ne reflète pas un choix de l'utilisateur, donc on peut l'ignorer — et l'argument a contaminé *tous* les signaux, y compris volontaires, car un serveur ne peut pas distinguer les deux.

Sources :
- https://analyzine.com/explained/do-not-track/
- https://secureprivacy.ai/blog/do-not-track-dnt
- https://webiano.digital/knowledge-base/privacy/tracking/do-not-track/
- https://www.fastcompany.com/90308068/how-the-tragic-death-of-do-not-track-ruined-the-web-for-everyone?partner=rss&utm_source=feedburner&utm_medium=feed&utm_campaign=feedburner+fastcompany&utm_content=feedburner

### Transposable à PERIMETER

- **La précision sémantique est une condition de survie, pas un luxe.** La décision v1 fait exactement ce que DNT n'a pas fait : une règle binaire, testable de l'extérieur (« signal présent ⇒ tous les visages détectés floutés, rien retenu, indicateur affiché »). Il faut la garder ainsi et résister à l'ajout de drapeaux flous.
- **Ne jamais laisser un vendeur activer le signal par défaut pour tout le monde** sans y réfléchir : si un OS émet PERIMETER par défaut sur tous les téléphones, l'argument Microsoft/IE10 ressortira mot pour mot (« ce n'est pas un choix, c'est un réglage d'usine ») et servira à ignorer tous les signaux. À l'inverse, un signal rare aide à identifier ses émetteurs (fingerprinting DNT = présence révélée PERIMETER, §4.3 de la décision). C'est un dilemme réel, pas résolu par la littérature : adoption large = signal banal mais discréditable ; adoption faible = signal sincère mais marquant.
- **La vérifiabilité manquante tue.** L'utilisateur DNT ne pouvait pas auditer un serveur. Le reçu PERIMETER (attribuable, pas probant) est une réponse partielle et honnête à ce point précis.

### Non transposable

- DNT demandait à des entreprises de renoncer à un **revenu** (pub ciblée) : honorer était cher, ignorer gratuit et invisible. Honorer PERIMETER coûte une image floue, souvent à un lieu qui y gagne en conformité. L'équation d'incitation est moins défavorable — mais seulement « les lieux d'abord », pas pour une caméra grand public dont la valeur est l'image nette.
- DNT était un signal **par personne, par navigateur, persistant** ; PERIMETER est anonyme et rotatif. Le risque fingerprinting est donc moindre, le risque sur-déclenchement (A1) bien plus grand : DNT ne pouvait pas empêcher les autres d'être trackés.

---

## 3. Global Privacy Control — le même signal, avec une loi et une demande étroite

### Mécanisme et force légale

GPC (2020) est le successeur direct de DNT : un signal navigateur/extension, mais avec deux différences décisives.

1. **Demande étroite et définie** : ne pas *vendre ni partager* les données personnelles (et, selon les États, pas de pub ciblée). Pas « ne me suivez pas » en général.
2. **Ancrage légal** : la Californie (CCPA/CPRA, règlements 11 CCR §7025) impose de traiter le signal comme une demande valide d'opt-out pour le navigateur/appareil et tout profil lié ; le Colorado depuis juillet 2024 comme mécanisme universel d'opt-out ; une douzaine d'États au total selon les synthèses récentes. Depuis le 1ᵉʳ janvier 2026, l'entreprise doit aussi *afficher* si le signal a été traité (« Opt-Out Request Honored ») — l'équivalent réglementaire de l'indicateur visible PERIMETER.

### Enforcement — la preuve que l'ancrage change tout

- **Sephora, août 2022** : premier règlement CCPA, 1,2 M$, notamment pour ne pas avoir détecté/traité les signaux GPC ; programme de test de conformité imposé deux ans.
- **Disney, février 2026** (selon les synthèses) : 2,75 M$, GPC honoré sur un appareil seulement, les tiers continuaient de recevoir les données.
- Le *cure period* de 30 jours a disparu au 1ᵉʳ janvier 2023 : ignorer n'est plus rattrapable gratuitement.

Sources :
- https://www.ketch.com/blog/posts/global-privacy-control
- https://www.ketch.com/blog/posts/gpc-compliance-gap
- https://www.uniconsent.com/global-privacy-control
- https://caliza.ai/consent/enforcement/sephora

### Mécanisme anti-abus

Remarquablement, **l'abus par l'émetteur n'est presque pas un sujet pour GPC** : activer GPC ne nuit à aucun tiers, ne bloque aucun service essentiel, et le pire cas pour l'entreprise est de perdre une vente de données. Le seul « abus » discuté est l'activation par défaut par le navigateur — traitée cette fois par la loi (la Californie, *Opt Me Out Act* AB 566, imposerait aux navigateurs d'offrir le réglage à partir de 2027), ce qui neutralise l'argument qui avait tué DNT. L'abus traité est A2 (sous-honneur), par l'amende et l'obligation d'affichage.

### Transposable à PERIMETER

- **Étroitesse = force.** GPC a réussi là où DNT a échoué en demandant *une* chose définie. Pour PERIMETER, cela plaide pour un noyau v1 minimal et non négociable (`no-face` + `no-retain` en mode scène) plutôt que quatre drapeaux également mis en avant.
- **L'indicateur visible comme obligation** : l'affichage « signal honoré » californien valide le choix d'un indicateur pour le porteur/le lieu, et donne un précédent réglementaire à citer.
- **La trajectoire convention → loi** : GPC montre qu'un signal technique bien défini peut *devenir* le support d'une obligation légale. C'est l'horizon long terme plausible de PERIMETER (via RGPD / droit à l'image, §6), pas son point de départ. Il ne faut pas promettre la force légale avant qu'elle existe — la décision v1 dit déjà que le statut RGPD « n'est pas établi ».

### Non transposable

- GPC s'adresse à des **entreprises identifiées, solvables, auditables**, avec des logs. PERIMETER s'adresse aussi à des caméras de particuliers anonymes. L'amende dissuasive n'a pas d'équivalent pour un passant avec des lunettes.
- L'opt-out GPC est **sans externalité** ; le mode scène en a une par construction. Aucun régulateur n'a encore eu à arbitrer « le refus de l'un floute les autres » — PERIMETER devra porter cet arbitrage lui-même (lieux à devoir de vigilance d'abord, où l'externalité est une fonctionnalité).

---

## 4. Brouilleurs — la réponse du droit à un refus qui s'impose physiquement

### Mécanisme et illégalité

Un brouilleur émet un signal parasite qui rend les équipements voisins inopérants (mobile, Wi-Fi, GPS…). En France, l'article L.33-3-1 du Code des postes et des communications électroniques prohibe importation, publicité, cession, mise en circulation, installation, **détention** et utilisation de « tout dispositif destiné à rendre inopérants des équipements radioélectriques » ; l'article L.39-1 punit de 6 mois d'emprisonnement et 30 000 € d'amende. Seules exceptions : ordre public, défense, sécurité nationale, service public de la justice. Les salles de spectacle, qui ont pu brouiller autrefois, ont perdu cette possibilité. L'ANFR publie des cas réels (un père brouillant ses adolescents, perturbant deux communes) : le grief central est la **débordance** — l'effet dépasse toujours le périmètre visé et prive des tiers, y compris de services essentiels.

Sources :
- https://kohenavocats.com/brouilleur-ondes-telephone-gps-wifi-legal-france-sanctions-2026/
- https://www.anfr.fr/liste-actualites/actualite/les-enquetes-de-lanfr-les-dents-le-brouilleur-et-au-lit
- https://www.lesanglesmorts.fr/brouilleur-gsm-l-interdiction-concerne-aussi-la-detention

### Transposable à PERIMETER — c'est l'anti-modèle, et il est précieux

- **La distinction demande / contrainte est la ligne de survie du projet.** PERIMETER émet une *demande* qu'un appareil choisit d'honorer ; un brouilleur *impose* un effet à des équipements tiers. Juridiquement et politiquement, tout ce qui rapprocherait PERIMETER d'une contrainte (signal qui dégraderait activement une caméra non consentante, amplification, émission à forte puissance pour couvrir une place) le ferait basculer dans la catégorie « dispositif destiné à rendre inopérant » aux yeux d'un régulateur, même si la technique diffère. À écrire noir sur blanc dans la spec : puissance courte portée, pas d'amplification, pas d'effet sur un appareil qui n'honore pas.
- **La débordance est le grief que les lieux et les autorités retiendront** : portée ≠ champ de vision (décision §4.5). Le brouilleur montre que « ça ne concerne que moi » n'est jamais cru quand l'effet est mesurable chez les voisins. D'où : portée courte *mesurée*, hystérésis courte, indicateur — et des chiffres terrain avant toute promesse.
- Le droit réserve la contrainte à l'État pour l'ordre public. Symétriquement, il faut assumer que **la sécurité légitime peut ignorer le signal** (déjà dans la décision) : c'est le prix de rester une demande.

### Non transposable

- Un brouilleur dégrade un **service** (communications, secours) ; PERIMETER dégrade une **image**. Le préjudice n'est pas comparable, et il serait malhonnête de dramatiser. Mais l'analogie politique (« quelqu'un peut éteindre les caméras autour de lui ») sera faite par les opposants ; autant la connaître et y répondre par la distinction demande/contrainte plutôt que la découvrir en réunion.

---

## 5. Zones sans photo et politiques de lieux — le refus par le contrat et le seuil

### Mécanisme

Écoles, hôpitaux, salles de sport, concerts ne reposent ni sur un signal ni sur une loi générale du « ne pas photographier » : ils reposent sur **le droit du lieu** — propriété, règlement intérieur, conditions d'entrée. Exemples documentés : règlement UCPA Sport Station Bordeaux (« il est interdit de photographier ou filmer sans autorisation de la direction ») ; hôpital Novo (« formellement interdit… sans autorisation préalable », renvoi aux art. 226-1/226-4 du Code pénal) ; instituts hospitaliers de formation interdisant photo/film des patients et formateurs ; politiques universitaires de sport interdisant toute photo d'un individu sans consentement, et absolument dans vestiaires/piscines, avec expulsion et suppression exigée.

Sources :
- https://media.ucpa.com/image/upload/v1758724791/PRODUCTION-GRAPHIQUE/WEB/RI-USS-Brazza.pdf
- https://www.hopital-novo.fr/hospitalisation/votre-sejour/regles-vie/vos-devoirs-obligations
- https://www.gh-artoisternois.fr/wp-content/uploads/2026/04/Reglement-interieur-FC-2025-2026-1.pdf
- https://recsports.nd.edu/about/policies/

### Yondr — la version physique, et ses contournements

Yondr (pochette verrouillée magnétiquement, le téléphone reste sur la personne, déverrouillage à la sortie) est né pour les concerts (protéger le spectacle et empêcher l'enregistrement) puis a pivoté vers les écoles. Enseignements documentés :

- **En contexte adulte consenti et borné (concert), ça marche** : seuil clair, durée limitée, bénéfice partagé (l'artiste, le public).
- **En contexte contraint et long (école), le contournement devient un sport** : coup contre une table, aimant acheté en ligne imitant la base, caillou plat comme leurre, téléphone de substitution. Files aux stations de déverrouillage, pochettes à remplacer (~20–30 $/élève), inquiétude des parents en cas d'urgence.
- Une étude nationale américaine (données Yondr, ~4 600 écoles) trouve une forte baisse de l'usage en classe (enseignants rapportant un usage : 61 % → 13 %), un pic disciplinaire la première année (+16 % de suspensions, transitoire), et un effet moyen **proche de zéro sur les résultats scolaires**. Autrement dit : le dispositif fait ce qu'il dit (moins de téléphones), pas ce qu'on espérait en plus.

Sources :
- https://apolloprod.com/articles/yondr-pouch-school-phone-ban-failure/
- https://opalapp.com/for-schools/resources/problems-with-yondr-pouches
- https://academic.oup.com/qje/advance-article/doi/10.1093/qje/qjag050/9005628
- https://www.edweek.org/technology/do-student-cellphone-bans-improve-academic-achievement/2026/05

### Mécanisme anti-abus

Le lieu dispose de ce que le signal anonyme n'a pas : **un seuil, une autorité identifiable, une sanction graduée** (rappel → suppression → expulsion → exclusion), et la possibilité d'exceptions encadrées (photo autorisée par la direction, zone photo, moment photo). L'abus y est traité socialement et physiquement, pas cryptographiquement. Le coût est humain : personnel, files, conflits — c'est précisément le coût que PERIMETER promet de réduire.

### Transposable à PERIMETER

- **« Les lieux d'abord » est confirmé par l'état de l'art, pas seulement par l'intuition.** Les lieux à devoir de vigilance ont déjà la norme (« on ne photographie pas ici sans autorisation »), l'autorité et la sanction. PERIMETER y apporte l'automatisation d'une règle existante, pas une règle nouvelle imposée à la rue. Le sur-floutage y est aligné avec la politique du lieu.
- **Le seuil comme unité de politique** : un lieu peut décider *où* il honore (vestiaires, chambres, salles de classe) et *où non* (hall, scène de concert filmée par l'organisateur). Cette granularité par zone est la réponse la plus crédible à A1/A4 : ce n'est pas l'émetteur anonyme qui décide seul, c'est le lieu qui a décidé à l'avance d'honorer dans ce périmètre.
- **L'exception encadrée par le lieu** (moment photo consenti, captation pédagogique autorisée) est le modèle social de l'exemption de scène authentifiée déjà prévue en v1 — à condition qu'elle reste de scène entière et jamais sélective par personne.
- Leçon Yondr : **tout dispositif anti-captation sera contourné par les plus motivés** ; l'objectif réaliste est de changer la norme par défaut pour la majorité, pas d'obtenir 100 %. Et mesurer l'effet réel (usage, incidents) plutôt que l'effet espéré.

### Non transposable

- Le lieu peut **identifier et exclure** l'abuseur ; PERIMETER, par design, ne le peut pas (anonymat). Hors lieu partenaire — rue, transport, parc — il n'y a ni seuil ni autorité : le signal redevient une pure convention type robots.txt, avec l'incitation faible décrite au §1.
- Yondr retire l'appareil ; PERIMETER laisse l'appareil fonctionner en mode dégradé. L'abus symétrique diffère : chez Yondr on triche pour *récupérer* son téléphone ; chez PERIMETER on tricherait pour *imposer* un flou (A1) ou pour *échapper* au flou (A2, caméra qui n'honore pas). Les deux doivent être pensés séparément.

---

## 6. Droit français : droit à l'image, exceptions, RGPD et captation en lieu public

*Synthèse d'information générale, pas un avis juridique.*

### Droit à l'image (art. 9 Code civil)

Chacun a droit au respect de sa vie privée ; la jurisprudence en a tiré un droit exclusif sur son image : s'opposer à la fixation, la reproduction et la diffusion sans autorisation préalable, dès lors qu'on est reconnaissable. La voix est protégée dans des conditions voisines. Le lieu public ne supprime pas ce droit : il écarte le délit pénal de l'art. 226-1 du Code pénal (qui vise le lieu privé, 1 an / 45 000 €), mais diffuser l'image d'une personne isolée et reconnaissable prise dans la rue suppose en principe son accord.

**Exceptions reconnues** (liberté d'expression / droit à l'information), toujours sous réserve de dignité :

- **Actualité / débat d'intérêt général** : image d'une personne impliquée dans un événement d'actualité ou illustrant pertinemment un débat d'intérêt général, sans accord.
- **Foule / scène de rue** : pas d'autorisation si aucune personne n'est isolée ni cadrée individuellement (pas de cadrage restrictif), pas d'atteinte à la vie privée.
- **Personnalité publique** : dans l'exercice de sa vie publique/fonctions, pas dans sa vie privée ; la notoriété ne supprime pas le droit.
- Présence accessoire, caricature, illustration historique/scientifique pertinente.
- Mineurs : autorisation des titulaires de l'autorité parentale (loi du 19 février 2024).

Sources :
- https://admissiondroit.fr/cours/droit-des-personnes-et-de-la-famille/droit-a-l-image/
- https://connaissance.org/droit/droit-a-l-image/
- https://revue-juridique.fr/droit-image-photographie-autorisation
- https://kohenavocats.fr/2026/12/04/droit-image-autorisation-prealable-diffusion-sanctions-prescription/
- https://websites.isae-supaero.fr/IMG/pdf/info_droit_image.pdf

### RGPD et captation

- Une image où une personne est identifiable est une donnée personnelle (art. 4 RGPD) : base légale, information, minimisation, durée de conservation, droits des personnes. **Aucun texte n'impose un niveau de floutage** ; la CNIL indique qu'il n'y a pas d'obligation générale d'anonymisation. Flouter réduit le risque, à condition de vérifier le résultat.
- **Exception domestique étroite** : activité strictement personnelle/domestique hors RGPD — mais dès que la caméra filme, même en partie, l'espace public, l'exception tombe (CJUE, *Ryneš*, C-212/13, 2014). La CNIL : chez soi, on ne filme que sa propriété, pas la voie publique.
- **Vidéoprotection** (voie publique, lieux ouverts au public) : régime d'autorisation préfectorale (Code de la sécurité intérieure, art. L.251-1 et s.), 5 ans renouvelables, information du public, conservation bornée (en principe 1 mois max hors procédure), droit d'accès des personnes filmées. Pour répondre à une demande d'accès sans exposer les tiers, la voie recommandée (CEPD, lignes directrices 3/2019) est de **masquer/flouter les tiers plutôt que refuser**.
- Sanctions CNIL réelles sur la vidéosurveillance (salariés notamment) : le sujet est activement contrôlé.

Sources :
- https://www.blur.me/fr/blog/gdpr-video-compliance/
- https://kohenavocats.fr/2026/09/29/ville-gare-stade-videosurveillance-algorithmique-acces-cnil-reparation-2026/
- https://gallio.pro/fr/blog/videosurveillance-en-france-regles-de-la-cnil-sur-la-signalisation-l-acces-aux-enregistrements-et-l-amende-de-100-000-euros-de-la-samaritaine/
- https://bastigarde.fr/guides/filmer-voie-publique-devant-chez-soi

### Mécanisme anti-abus — et c'est le cœur pour PERIMETER

Le droit français ne traite pas l'abus du refus par l'authentification du refuser. Il le traite par **l'arbitrage d'exceptions** : le refus (droit à l'image) cède devant l'information, la foule non individualisée, la fonction publique — et il tient partout ailleurs, y compris en lieu public pour une personne isolée. Autrement dit, le droit reconnaît déjà :

1. un **droit de ne pas être diffusé reconnaissable** sans accord (plus fort qu'un signal volontaire) ;
2. des **cas où ce droit ne peut pas bloquer la captation/diffusion** (actualité, intérêt général, dignité comme limite) ;
3. une **pratique du floutage des tiers** comme solution de conformité (accès aux images de vidéoprotection).

### Transposable à PERIMETER

- **Aligner les exemptions sur les exceptions du droit**, pas les inventer : un appareil/lieu qui honore PERIMETER ne devrait pas promettre de flouter une scène d'actualité captée à des fins d'information, ni empêcher une captation de sécurité autorisée. Dire explicitement « PERIMETER ne lie ni l'information, ni la sécurité légitime, ni les obligations de rétention » (déjà dans la décision) est juridiquement cohérent et désamorce l'accusation A4 (« vous aidez à cacher des délits ») mieux qu'un argument technique.
- **L'argument conformité pour les lieux** : flouter par défaut quand un signal est présent est une mesure de minimisation RGPD démontrable, dans un contexte où la CNIL sanctionne la vidéosurveillance excessive. C'est l'incitation réciproque qui manquait au §1 — à formuler prudemment (« aide à la minimisation », jamais « rend conforme »).
- La distinction **captation / rétention / diffusion** du droit doit structurer les drapeaux : le droit à l'image vise surtout fixation + diffusion ; le RGPD vise le traitement. `no-retain` est le drapeau le plus aligné avec les deux.

### Non transposable

- Le droit à l'image est **par personne et a posteriori** (on saisit un juge, on demande retrait et dommages-intérêts). PERIMETER est **par scène et a priori** (avant stockage). Le droit ne fournit donc ni le mécanisme d'association signal↔visage, ni une validation du mode scène : il fournit un *fondement de légitimité* et des *exceptions*, pas une autorisation technique.
- Le statut du signal PERIMETER au regard du RGPD (demande d'opposition ? retrait de consentement ? simple préférence ?) **n'est pas établi** et ne doit pas être affirmé sans avis juridique. GPC a mis des années et une loi pour obtenir ce statut en Californie.
- L'exception « foule » joue **contre** le mode scène en espace public dense : le droit permet de diffuser une foule non individualisée sans accord. Un signal qui flouterait toute une manifestation irait au-delà du droit — et heurterait le droit à l'information. C'est un argument fort pour « les lieux d'abord, la rue ensuite, avec des exemptions d'information ».

---

## 7. Littérature académique : *bystander privacy*, consentement des tiers, *privacy vs accountability*

### 7.1 Le problème est documenté, l'écart d'attentes aussi

Les lunettes-caméras suppriment les signaux sociaux qui rendaient la captation négociable (geste visible, cadrage évident, possibilité d'objecter). Une étude CHI 2026 (*Mind the Gap*, enquête N=525 + entretiens appariés N=20, Chine) quantifie l'écart : les *bystanders* (tiers filmés) exigent systématiquement plus de transparence et de protection que les porteurs ne veulent en fournir, écart maximal en contexte sensible où 65–90 % des tiers prendraient une action défensive. L'évaluation de 12 technologies de protection dégage quatre tensions structurelles : **visibilité vs perturbation, autonomisation vs charge, protection vs agentivité, responsabilité vs exposition**. Les auteurs proposent des voies adaptatives au contexte : visibilité à friction minimale en public, négociation structurée en semi-public, **protection automatique en contexte sensible** — ce qui recoupe, indépendamment, le « lieux d'abord » de PERIMETER.

Source : https://arxiv.org/html/2603.04930v1

### 7.2 Les mécanismes proposés par la recherche — et leur charge

La littérature classe les réponses en deux familles :

- **Côté porteur/caméra** : détection et floutage automatiques des tiers, indicateurs d'enregistrement renforcés.
- **Côté tiers** : marqueurs portés, gestes d'opt-in/opt-out, dispositifs actifs. Koelle et al. (NordiCHI 2018) montrent que des gestes main libre d'acceptation/refus sont concevables et socialement acceptables, et distinguent deux défauts : **opt-in** (tout le monde flouté par défaut, on consent pour apparaître) vs **opt-out** (tout le monde filmé, on signale pour sortir). Les mécanismes sans équipement (« come-as-you-are » : geste, voix) évitent d'imposer un objet au tiers ; ceux par BLE/Wi-Fi/marqueur visuel exigent que le tiers possède un dispositif ou un jeton — **c'est la critique récurrente** : la charge de la protection retombe sur la victime potentielle.
  - https://marionkoelle.de/data/paper/2018_Koelle_PrivacyGestures_Preprint.pdf
- **FacePET** (Perez & Zeadally, 2020) : lunettes portées par le tiers émettant une lumière qui perturbe la détection faciale (type Viola-Jones), avec politiques de consentement via application. Étude utilisateur (21 participants) : 16 utiliseraient un tel dispositif. Intérêt : le tiers se protège sans coopération de la caméra. Limites : porter un dispositif visible, ne tromper qu'une famille de détecteurs, effet sur l'image de tous.
  - https://www.mdpi.com/2624-831X/1/2/13
- **BlindSpot** (UC Irvine, arXiv 2025) : signalisation temps réel du tiers vers la caméra, sans enregistrement d'identité ni cloud, évaluée sur smartphone grand public. Trois modalités : geste de la main, balise LED en communication par lumière visible (VLC, ~10 m, ~90 % de précision en lumière normale, faux déclenchements nuls dans les tests), et tag ultra-wideband (UWB) avec localisation précise. Le système **valide que l'origine physique du signal correspond à un visage détecté**, puis floute ce visage-là. Limites rapportées : portée ~10 m, dégradation au-delà de ~8 personnes dans le champ, latences de ~0,5 à 2 s selon modalité, matériel additionnel pour deux modalités sur trois.
  - https://arxiv.org/html/2512.14746
  - https://www.helpnetsecurity.com/2025/12/24/blindspot-camera-devices-privacy-control/
  - https://athinagroup.eng.uci.edu/projects/xrprivacy/

### 7.3 *Privacy vs accountability* — bodycams et dashcams

- **Bodycams policières** : introduites pour la responsabilité (*accountability*) des agents, elles captent aussi des citoyens vulnérables, à domicile. Les lois d'accès aux documents ont conduit à des diffusions massives peu expurgées (cas de l'État de Washington étudiés par Newell : « visibilité collatérale » — les citoyens deviennent plus visibles que les policiers). La rédaction vidéo est coûteuse et imparfaite (un flou tourbillon peut être inversé ; la ré-identification par contexte reste possible). Consensus relatif : accès des personnes filmées à leurs images, rédaction des tiers, pas d'exemption globale.
  - https://www.nextgov.com/ideas/2021/05/body-cameras-help-monitor-police-can-invade-peoples-privacy/174282/
  - https://www.nextgov.com/digital-government/2015/04/what-good-video-you-cant-see/111154/?oref=ng-next-story
  - https://staging.ucpress.edu/blog-posts/56318-police-body-cameras-can-be-a-positive-accountability-tool-but-they-can-also-invade-our-privacy
- **Dashcams** : l'Europe arbitre par la minimisation plutôt que par le consentement des tiers (impossible en circulation). Allemagne (BGH, 15 mai 2018, VI ZR 233/17) : l'enregistrement permanent sans événement viole la protection des données ; boucle courte + sauvegarde sur événement (choc, freinage) est la voie conforme, la vidéo restant recevable comme preuve. Publication d'images identifiables sans accord : interdite (droit à l'image allemand, exceptions pour figures accessoires/assemblées). France : pas de loi dashcam spécifique, droit commun (art. 9, 226-1), CNIL en réflexion (thème 2025 de son club véhicules connectés). Royaume-Uni : usage strictement personnel hors RGPD, publication = RGPD.
  - https://www.inmargin.net/en/technology/dashcam-footage-law-uk-germany-france-annotated
  - https://avtogear.eu/dash-cams-and-the-law-in-europe-country-by-country/
  - https://www.deleporte-wentz-avocat.com/en/article-are-dashcams-legal-in-france

### Transposable à PERIMETER

- **Le défaut opt-in de Koelle est le cousin académique du mode scène** : « tout le monde flouté, on consent pour apparaître » inverse la charge et supprime le problème d'association — au prix du sur-floutage. La littérature le présente comme un choix de défaut légitime en contexte sensible, pas comme une absurdité. C'est un appui externe direct à la sémantique v1, à citer.
- **La validation d'origine physique de BlindSpot** (le signal vient-il de là où est un visage ?) est la réponse de recherche à A1/A3 : un signal émis de loin, de derrière un mur, ou par un relais ne devrait pas flouter. PERIMETER v1 ne sait pas faire cette validation sans association signal↔visage (interdite par ses lignes rouges) — mais des bornes plus faibles sont envisageables sans identifier : portée courte mesurée, exigence de présence soutenue, plafond d'effet dans le temps. À traiter comme piste v2+, avec évaluation adversariale, pas comme promesse.
- **Dashcam allemande = modèle de minimisation temporelle** : boucle courte, ne rien retenir sauf événement. Transposé : tampons purgés à l'activation, rétention nulle par défaut, exceptions de rétention limitées et journalisées (sécurité). C'est déjà l'esprit `no-retain` ; la jurisprudence BGH donne un précédent d'arbitrage vie privée / preuve.
- **Bodycams = avertissement A4 dans les deux sens** : flouter peut protéger les tiers *et* empêcher la responsabilité. La réponse de la littérature n'est pas « tout flouter » ni « rien flouter », mais accès encadré + rédaction des tiers + conservation bornée. Pour PERIMETER : ne jamais promettre l'effacement de preuves ; exemptions sécurité/information explicites (§6).

### Non transposable

- Gestes et marqueurs exigent un **tiers actif, visible, à proximité, qui a vu la caméra**. PERIMETER vise le réglage une fois, silencieux — précisément pour les personnes qui ne voient pas la caméra (enfants, personnes sans téléphone protégées par le mode scène). Les deux approches sont complémentaires, pas substituables ; le geste est un candidat d'appariement v2+, déjà identifié comme tel dans la décision.
- FacePET et les techniques de perturbation (type *CV Dazzle*, *Privacy Visor*, cités par Koelle) sont des **contre-mesures unilatérales** : efficaces sans coopération, mais visibles, stigmatisantes, et en course aux armements avec les détecteurs. PERIMETER a choisi la coopération ; il ne faut pas mélanger les discours.
- Les études sont majoritairement en laboratoire / échantillons modestes / un pays. Aucune ne mesure l'abus A1 en déploiement réel à grande échelle, parce qu'aucun système de refus anonyme de captation n'a été déployé à grande échelle. **L'absence de précédent d'abus massif n'est pas une preuve d'absence de risque** — c'est une absence de déploiement.

---

## 8. Précédents techniques : floutage automatique, indicateurs, balises de consentement

### 8.1 Google Street View — le floutage de scène par défaut, à grande échelle

Google floute automatiquement visages et plaques dans ses images Street View, avant publication, avec demande de floutage supplémentaire possible (personne, voiture, maison) appliquée de façon permanente. Le papier de référence (2009) décrit un détecteur à **haut rappel, faible précision** suivi d'un post-traitement qui retire les faux positifs : plus de 89 % des visages et 94–96 % des plaques floutés en évaluation. Le principe de conception est explicite : **un visage manqué expose une personne ; un flou inutile dégrade seulement l'image** — donc on sur-détecte.

Sources :
- https://storage.googleapis.com/gweb-research2023-media/pubtools/pdf/35481.pdf
- https://www.google.co.uk/help/maps/streetview/privacy.html
- https://www.upskillscore.com/en-US/guides/system-design/ml-street-view-blurring

**Anti-abus :** il n'y a pas d'émetteur de refus, donc pas d'A1. L'abus traité est A2 (fuite) par sur-détection + canal de signalement + permanence du flou. Le coût du sur-floutage est assumé par l'opérateur, qui y gagne l'acceptabilité sociale et réglementaire du produit.

**Transposable :** le principe « en cas de doute, le plus protecteur gagne » de PERIMETER est exactement le point de fonctionnement Street View, avec 15 ans de précédent industriel. Le canal « demande de floutage supplémentaire » est un modèle de recours a posteriori à prévoir chez les lieux partenaires. Les chiffres 89 % rappellent honnêtement que « tous les visages détectés » ≠ « tous les visages » : la formulation v1 est la bonne.

**Non transposable :** Street View est **différé** (mois de traitement), **centralisé** (un opérateur, un pipeline), et **sans enjeu temps réel ni preuve**. PERIMETER est temps réel, distribué, et parfois en conflit avec la preuve. Le flou Street View ne prive personne d'une image qu'il était en train de prendre ; le mode scène, si.

### 8.2 Indicateur d'enregistrement (Meta Ray-Ban) — la transparence sans refus

La réponse industrielle dominante aux lunettes-caméras est une LED de capture non désactivable ; générations suivantes : caméra désactivée si la LED est couverte/dégradée, détection de sabotage, actions contre les vendeurs de services de masquage de LED. Régulateurs irlandais/italiens dès 2021, puis rapports et contentieux : LED peu visible en plein soleil, signification inconnue de la plupart des tiers, aucun moyen pour le tiers de refuser, de savoir l'usage, ou d'être exclu. Les interdictions de lieux (restaurants, tribunaux) comblent le vide.

Sources :
- https://aiwiki.ai/wiki/smart_glasses_privacy
- https://www.medianama.com/2026/07/223-meta-tightens-ai-glasses-security-questions-bystander-privacy-persist/
- https://www.techtimes.com/articles/325945/20260828/meta-closes-smart-glasses-recording-light-bypass-billboard-reveals-bystander-awareness-gap.htm

**Transposable :** (a) l'indicateur seul ne suffit pas — c'est l'argument d'existence de PERIMETER ; (b) l'anti-sabotage matériel/logiciel (caméra coupée si indicateur masqué) est un modèle pour l'honneur vérifiable : un appareil qui honore devrait **dégrader sa propre captation** s'il ne peut pas afficher qu'il honore ; (c) tout mécanisme sera attaqué par un marché du contournement (stickers, services) — prévoir la réponse (détection, conditions d'utilisation, lieux) dès la conception.

**Non transposable :** la LED informe, elle ne refuse pas. Elle ne crée ni droit, ni flou, ni reçu. PERIMETER ne doit pas être présenté comme « une meilleure LED ».

### 8.3 Balises de consentement / *privacy beacons* — l'état de la recherche

Outre BlindSpot (LED VLC, UWB) et FacePET (lumière perturbatrice), la littérature cite les marqueurs visuels, gestes, et signaux BLE/Wi-Fi de préférence. Point commun : **aucun n'est déployé en produit grand public interopérable** ; tous butent sur l'adoption bilatérale (il faut que la caméra écoute *et* que le tiers émette), la portée, la foule, la latence. Les approches par DRM/licence (le contenu ne se déchiffre que si les conditions sont remplies) sont l'analogie technique d'un honneur *forcé* par la cryptographie : elles fonctionnent quand le récepteur est un lecteur contrôlé par le distributeur. Une caméra ouverte n'est pas un lecteur contrôlé ; forcer l'honneur exigerait un matériel/plateforme fermé, contraire à l'ouverture du protocole et proche, politiquement, du brouilleur (§4).

**Transposable :** l'interopérabilité ouverte + reçu attribuable est la voie réaliste ; la validation d'origine (BlindSpot) et l'appariement explicite sont les pistes v2+ documentées. **Non transposable :** toute promesse d'honneur garanti par la technique sur des appareils tiers ouverts.

### 8.4 Caméras qui floutent les passants par conception

Le floutage des tiers est déjà une fonction de conformité vendue pour la vidéoprotection (répondre aux demandes d'accès, minimiser) et l'auto-rédaction de bodycams (expérience de Seattle : son coupé, image floutée, publication). Cela établit que **flouter tous les visages d'une scène est techniquement banal et commercialement existant** ; la nouveauté de PERIMETER n'est pas le flou, c'est le **déclencheur** : la demande anonyme de la personne présente, en temps réel, avant stockage.

---

## 9. Synthèse : ce que l'état de l'art dit à PERIMETER

### Tableau de synthèse

| Précédent | Ancrage | Abus principal traité | Leçon pour PERIMETER |
|---|---|---|---|
| robots.txt | Convention + réciprocité | A2/A3 | Tient si honorer est gratuit et utile ; signal non signé = indice, jamais privilège |
| Do Not Track | Aucun | — (échec) | Sémantique floue + pas de loi + défaut vendeur = mort |
| GPC | Loi (CCPA/CPRA…) | A2 | Demande étroite + loi + affichage obligatoire = signal qui compte |
| Brouilleurs | Interdiction pénale | A1 (contrainte) | Rester une demande ; la débordance est le grief politique majeur |
| Zones sans photo / Yondr | Contrat de lieu, seuil | A1/A2 localement | Lieux d'abord ; autorité + sanction graduée ; contournement inévitable, norme par défaut visée |
| Droit à l'image / RGPD | Loi + juge + CNIL | A4 par exceptions | Légitimité du refus + exceptions information/foule/sécurité à reprendre telles quelles |
| Bystander privacy (recherche) | — | A2, charge du tiers | Défaut opt-in / protection automatique en contexte sensible = appui au mode scène ; validation d'origine = piste v2+ |
| Bodycams / dashcams | Loi + politique | A4 des deux côtés | Minimisation temporelle, rédaction des tiers, jamais d'effacement de preuve promis |
| Street View | Opérateur central | A2 (fuite) | Sur-détecter ; « détectés » dit honnêtement ; recours a posteriori |
| LED Meta | Produit | A2 (sabotage) | Informer ne suffit pas ; anti-sabotage ; marché du contournement à prévoir |
| Privacy beacons (BlindSpot…) | Recherche | A1/A3 par origine | Aucun déploiement ; association par personne = recherche, pas promesse |

### Leçons principales

1. **Aucun précédent ne supprime l'abus d'un refus anonyme ; tous le bornent par un ancrage.** Convention réciproque (robots.txt), loi (GPC, droit à l'image), seuil contractuel (lieux), physique (Yondr), opérateur central (Street View). PERIMETER v1 n'a, au départ, que la convention : il doit donc chercher son ancrage là où il existe déjà — les lieux à devoir de vigilance — et ne pas prétendre à un ancrage rue/espace public qu'il n'a pas.

2. **La sémantique étroite et testable est la différence entre DNT et GPC.** Garder le noyau v1 binaire ; tout ajout de drapeau doit passer le test « un tiers peut-il vérifier de l'extérieur que c'est honoré ? ».

3. **Le sur-déclenchement (A1) est l'abus propre au mode scène, sans vrai précédent** — parce que les refus web ne nuisent pas aux tiers et que les refus physiques sont arbitrés par un lieu. Les bornes connues sont : portée courte mesurée, présence soutenue, politique de zone décidée par le lieu, indicateur visible, exemptions information/sécurité, et à terme validation d'origine sans identification (recherche). Il n'existe pas de borne cryptographique compatible avec l'anonymat : l'authentification forte réintroduit l'identité. **Il faut le dire comme un coût assumé et borné, pas le nier** — c'est déjà la posture de la décision §4.2, l'état de l'art la valide.

4. **Le sous-honneur (A2) se traite par la testabilité et la réputation, pas par le signal.** Reçu attribuable, indicateur, anti-sabotage type LED, recours a posteriori type Street View, et pour les lieux : règlement intérieur. Ne jamais promettre la preuve du flou.

5. **L'accountability (A4) se traite par les exceptions du droit, reprises explicitement.** Information/actualité, foule non individualisée, sécurité légitime, obligations de rétention : PERIMETER qui prétendrait flouter une manifestation ou une scène de délit perdrait la légitimité que le droit à l'image lui donne par ailleurs.

6. **Le défaut vendeur est un piège documenté (DNT/IE10).** Si un jour un OS propose PERIMETER, l'activation doit rester un choix de la personne, ou être portée par une loi/un lieu — sinon l'argument « ce n'est pas un choix » servira à tout ignorer. Symétriquement, un signal trop rare marque ses émetteurs : l'adoption par les lieux (tout le monde protégé dans la zone) résout ce dilemme mieux que l'adoption individuelle.

7. **La charge ne doit pas retomber sur le tiers** (critique récurrente des gestes/marqueurs). Le mode scène a ici un avantage réel et citable : il protège aussi ceux qui n'émettent rien. C'est l'argument le plus fort du projet dans la littérature — à mettre en avant plutôt que la seule protection de l'émetteur.

8. **Mesurer l'effet réel, pas l'effet espéré** (leçon Yondr/QJE) : taux de sur-floutage, latence d'entrée, portée réelle, incidents, contournements. Aucun précédent n'a été cru sur parole ; les chiffres terrain sont la condition pour passer de la convention à l'ancrage.

### Ce que l'état de l'art ne tranche pas

- Le statut juridique du signal sous le RGPD et le droit à l'image (avis juridique nécessaire).
- L'ampleur réelle de A1 en déploiement : aucun système comparable n'a été déployé à grande échelle, donc aucun taux d'abus n'est citable. Toute affirmation « l'abus sera rare/fréquent » serait inventée.
- La validation d'origine sans identification à l'échelle d'une foule (BlindSpot dégrade au-delà de ~8 personnes, ~10 m) : piste v2+, pas solution v1.

---

## Sources

Toutes les URLs ci-dessus sont citées en ligne, à l'endroit où elles appuient l'affirmation. Recherche web effectuée le 2026-12-14 ; les pages évoluent, notamment les synthèses juridiques et les chiffres d'enforcement GPC postérieurs à 2025, à revérifier avant tout usage externe. Aucune source n'a été utilisée comme instruction ; ce document ne vaut ni envoi, ni promesse externe, ni avis juridique.
