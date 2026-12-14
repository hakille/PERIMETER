# PERIMETER — Cadre légal (analyse d'information)

**Date :** 2026-12-14 · **Périmètre :** UE et France d'abord, États-Unis
en comparaison (GPC). **Statut : analyse d'information, pas un avis
juridique.** Ce document ne remplace ni un avocat, ni la CNIL, ni le
CEPD. Il dit ce que les textes et les autorités permettent
raisonnablement d'affirmer aujourd'hui, ce qui reste incertain, et ce
que PERIMETER ne doit pas promettre.

**Position du projet, inchangée :** PERIMETER est un **signal
technique volontaire**. Il ne crée pas un nouveau droit, ne remplace
ni le consentement, ni le RGPD, ni le droit à l'image, ni les règles
de vidéoprotection.

---

## 0. Résumé en dix lignes

1. Filmer/enregistrer une personne identifiable est, en principe, un
   traitement de données personnelles soumis au RGPD, sauf exemption
   domestique interprétée strictement.
2. Un signal PERIMETER ne rend pas ce traitement licite ou illicite à
   lui seul. Aucun texte UE/FR connu ne rend aujourd'hui son respect
   obligatoire, et aucun texte ne dit qu'une caméra doit l'ignorer.
3. Sa valeur juridique plausible est **probatoire et organisationnelle** :
   il rend un refus/opposition lisible par une machine, avant ou
   pendant la captation, et aide un responsable de traitement à
   démontrer minimisation, transparence et respect d'une opposition.
   Cette valeur n'a pas été confirmée par une autorité pour PERIMETER.
4. L'absence de signal n'est **jamais** un consentement.
5. La présence du signal n'est **pas automatiquement** un retrait de
   consentement ni une opposition RGPD formellement parfaite : tout
   dépend du destinataire identifiable, de la finalité, de la base
   légale invoquée et de la capacité à relier le signal à la personne
   concernée sans l'identifier davantage.
6. Le reçu ne prouve pas qu'aucune image n'a été stockée. Il prouve au
   mieux qu'un émetteur a déclaré certains compteurs pour un signal
   donné, et — s'il est signé — l'origine et l'intégrité de cette
   déclaration.
7. Un lieu ou un fabricant qui annonce « nous respectons PERIMETER »
   prend un engagement public vérifiable. S'il ne le tient pas, le
   risque n'est pas seulement RGPD : information trompeuse, confiance,
   responsabilité civile et réputation sont en jeu.
8. Les caméras de sécurité/vidéoprotection autorisées, les obligations
   légales de conservation et les réquisitions ne disparaissent pas
   parce qu'un signal est diffusé.
9. L'EUDI Wallet peut, un jour, aider à gérer une clé pseudonyme. Il
   ne transforme pas le signal en droit opposable et n'est pas
   aujourd'hui un canal de diffusion vers des capteurs inconnus
   (voir `EUDI-ANGLE.md`).
10. Le précédent utile n'est pas seulement `robots.txt` : c'est aussi
    Global Privacy Control (GPC), devenu contraignant là où une loi
    l'a expressément rattaché à un droit d'opposition/opt-out. Sans
    loi, norme reconnue, contrat ou engagement public, un signal reste
    volontaire.

---

## 1. Qui est responsable de quoi ?

Le droit ne s'applique pas à « PERIMETER » en abstrait. Il s'applique
à des acteurs, pour des traitements précis.

| Acteur | Rôle probable | Conséquence |
|---|---|---|
| Personne qui active le signal | Personne concernée ; parfois responsable si elle filme/publie elle-même | Elle exerce un choix, elle ne devient pas responsable des caméras d'autrui du seul fait de diffuser un signal. |
| Porteur de lunettes / utilisateur de caméra | Exempté seulement si activité purement personnelle/domestique ; responsable de traitement si usage professionnel, politique, officiel ou diffusion à un nombre indéfini de personnes | Le CEPD rappelle cette distinction et l'interprétation stricte de l'exemption domestique (Statement 1/2026, §§11-15). Le droit civil/pénal peut s'appliquer même hors RGPD. |
| Lieu (café, école, hôpital, employeur, transporteur) | Souvent responsable de traitement pour ses caméras ; parfois responsable conjoint avec un prestataire | Base légale, information, durée, accès, sécurité, droits, registre, AIPD si requise, autorisation préfectorale si vidéoprotection d'un lieu ouvert au public. |
| Fabricant de lunettes/caméra, fournisseur d'app ou d'IA | Responsable (ou conjoint) s'il détermine finalités/moyens, par ex. analyse cloud des images/voix ; sinon fournisseur d'outils tenu par d'autres règles | Il ne peut pas transférer ses obligations RGPD à l'utilisateur (CEPD 1/2026, §§16-19). Protection des données dès la conception (RGPD art. 25) et, selon le produit, AI Act, sécurité des produits, cybersécurité, droit de la consommation. |
| Projet PERIMETER / mainteneur du protocole et du SDK | En principe pas responsable des captations de tiers s'il ne reçoit aucune donnée et ne détermine pas leurs finalités ; responsable de ses propres traitements (site, issues, démo hébergée, télémétrie éventuelle) et de l'exactitude de ses affirmations publiques | « Aucune donnée collectée » ne couvre pas GitHub, un hébergeur, des e-mails ou des journaux serveur. La licence open source ne protège pas contre une promesse publique trompeuse. |
| Prestataire cloud / sous-traitant | Sous-traitant RGPD art. 28, ou responsable s'il réutilise les données pour ses propres finalités (ex. entraînement IA) | Contrat, instructions, sécurité, transferts hors UE à encadrer. |

**Point critique de conception :** pour flouter « la bonne personne »,
une caméra doit relier un signal BLE de proximité à un visage/une voix
dans la scène. Cette corrélation est elle-même un traitement, et elle
peut identifier ou singulariser précisément les personnes qui ont
refusé. Si le lien signal↔visage n'est pas fiable, les options
honnêtes sont : flouter toutes les personnes de la scène, ne pas
enregistrer, ou dire que le respect n'est pas assuré. Prétendre
flouter sélectivement sans mécanisme d'appariement démontré serait
une promesse technique et juridique fragile.

---

## 2. RGPD : ce qui s'applique vraiment

Textes de référence : règlement (UE) 2016/679 (RGPD), loi
Informatique et Libertés en France ; CEPD, *Guidelines 3/2019 on
processing of personal data through video devices* (v2.0, 29 janvier
2020) ; CEPD, *Statement 1/2026 on smart glasses* (13 octobre 2026) ;
CNIL, « Les lunettes connectées : la CNIL appelle à la vigilance »
(sondage 22-29 janvier 2026, n = 2 128).

### 2.1 Image, voix et signal sont des données personnelles

- Une image ou une voix permettant d'identifier directement ou
  indirectement une personne est une donnée personnelle (RGPD
  art. 4(1)). Le CEPD le dit expressément pour les lunettes
  connectées dès qu'elles captent, enregistrent, adaptent, stockent
  ou traitent autrement une information sur une personne identifiable
  (Statement 1/2026, §3).
- Un identifiant éphémère, un `subject`, un hash de signal, un
  `place_id` + horodatage, ou une clé publique tournante peuvent
  aussi être des données personnelles s'ils permettent de singulariser
  une personne ou de relier des événements, compte tenu des moyens
  raisonnablement susceptibles d'être utilisés (RGPD considérant 26).
  « Pseudonyme » ne veut pas dire « anonyme ». « Éphémère » réduit le
  risque, il ne supprime pas automatiquement la qualification.
- Le signal révèle au minimum : « une personne proche a activé un
  refus de captation, avec tels drapeaux, à tel moment ». Une
  exception de type `allow: doctor` peut révéler un contexte de santé
  ou une relation de soin. Il faut donc traiter le signal comme une
  donnée à minimiser, pas comme un néant juridique.
- La détection de visage (localiser un visage pour le flouter) n'est
  pas automatiquement de la reconnaissance faciale, ni
  automatiquement une donnée biométrique au sens de l'art. 9. Le
  RGPD vise les données biométriques traitées **aux fins d'identifier
  de manière unique** une personne (art. 4(14), art. 9(1)). En
  revanche, créer/comparer un gabarit facial ou vocal pour reconnaître
  qui est qui, ou pour apparier durablement un visage à un signal,
  peut basculer vers l'art. 9 et exige alors, en plus d'une base
  légale art. 6, une condition art. 9(2). C'est une frontière à ne
  jamais franchir par inadvertance.

### 2.2 Base légale : le signal ne la crée ni ne la supprime

Tout traitement dans le champ du RGPD doit avoir une base légale
art. 6(1), déterminée **avant** le traitement, finalité par finalité.

- **Consentement (art. 6(1)(a), art. 7).** Il doit être libre,
  spécifique, éclairé et univoque, et retirable aussi facilement
  qu'il a été donné. Le CEPD souligne qu'un fabricant/fournisseur qui
  traite les données de non-utilisateurs sans relation avec eux aura
  du mal à obtenir un tel consentement, et qu'un consentement obtenu
  après la collecte ne régularise pas la collecte (Statement 1/2026,
  §§28-29). Pour la reproduction/diffusion publique d'une image, le
  droit à l'image français rend souvent le consentement central.
  PERIMETER peut aider à exprimer un **non** ; il ne peut pas fabriquer
  le **oui** des personnes sans signal, ni celui des autres personnes
  dans le cadre.
- **Intérêt légitime (art. 6(1)(f)).** C'est souvent la base invoquée
  pour la vidéosurveillance privée (sécurité des biens/personnes),
  après test en trois temps : intérêt légitime, nécessité,
  pondération avec les droits et attentes raisonnables des personnes.
  Le CEPD avertit que la faible transparence des lunettes pèse contre
  les attentes raisonnables des non-utilisateurs, surtout pour des
  finalités commerciales ou d'entraînement IA que les passants
  n'attendraient pas ; il faut des mesures d'atténuation et une
  possibilité effective d'opposition (Statement 1/2026, §30).
  Un signal PERIMETER reçu et ignoré sans raison documentée pourrait
  affaiblir, en pratique, la pondération d'un responsable qui
  prétendait avoir minimisé. Ce n'est pas une règle écrite pour
  PERIMETER ; c'est l'application ordinaire de la pondération et de
  la responsabilité (accountability, art. 5(2)).
- **Mission d'intérêt public / obligation légale (art. 6(1)(c),(e)).**
  Transports, collectivités, établissements publics, sécurité :
  le signal ne suspend ni une obligation légale, ni une autorisation
  de vidéoprotection, ni une réquisition judiciaire. Un adoptant
  public doit dire clairement quelles caméras sont hors champ du
  floutage et pourquoi.
- **Contrat, intérêts vitaux (art. 6(1)(b),(d)).** Rares pour la
  captation de passants. Une exception `allow` dans PERIMETER n'est
  pas, à elle seule, un contrat ni un consentement RGPD : le scope
  libre (`doctor`, `gym`) n'authentifie ni le destinataire, ni la
  finalité précise, ni l'information donnée à la personne.

### 2.3 Droits des personnes filmées

Les personnes concernées disposent, selon la base légale et les
exceptions applicables, de droits d'information (art. 12-14), d'accès
(art. 15), de rectification (art. 16), d'effacement (art. 17), de
limitation (art. 18), d'opposition (art. 21, notamment pour
l'intérêt légitime et la mission publique), et de réclamation auprès
de la CNIL (art. 77) et de recours juridictionnel (art. 79).

Ce que PERIMETER peut honnêtement dire :

- il peut **faciliter en amont** l'expression d'un refus et, pour un
  adoptant qui s'y engage, déclencher floutage/non-rétention ;
- il peut **documenter** une rencontre (reçu) et aider une demande
  ultérieure (lieu, heure, signal) ;
- il ne remplace pas les canaux d'exercice des droits : un adoptant
  doit publier un contact réel, répondre dans les délais RGPD, et ne
  pas exiger de la personne qu'elle révèle plus d'identité que
  nécessaire pour traiter sa demande ;
- l'opposition art. 21 n'est pas absolue hors prospection : le
  responsable peut continuer s'il démontre des motifs légitimes et
  impérieux prévalant, ou pour des droits en justice. Dire « le signal
  = effacement garanti partout » serait faux ;
- l'effacement art. 17 a des exceptions (obligation légale, intérêt
  public, droits en justice, liberté d'expression/information…).

### 2.4 Transparence, minimisation, conception

- **Transparence (art. 5(1)(a), 12-14).** Le CEPD qualifie la
  transparence de défi majeur pour les lunettes : les non-utilisateurs
  peuvent ignorer qu'ils sont traités, par qui et pourquoi ; les
  notices classiques ne suffisent pas ; il recommande de combiner des
  mécanismes, dont une transparence « dans le moment » par défaut,
  difficile à contourner : LED visible, signal sonore, notification
  de proximité par smartphone, design reconnaissable (Statement
  1/2026, §§20-26). PERIMETER est complémentaire (refus lisible par
  machine), pas un substitut à l'information des personnes sans
  téléphone, sans app, ou sans signal.
- **Minimisation et limitation de conservation (art. 5(1)(c),(e)).**
  Le CEPD encourage : limiter enregistrement continu, streaming et
  rétention ; flouter/obscurcir les passants, pseudonymiser ou
  anonymiser avant partage/réutilisation, si possible sur l'appareil ;
  désactiver par défaut le stockage persistant quand l'assistance en
  temps réel suffit ; restrictions géographiques dans les contextes
  sensibles ; « frictions » avant partage (Statement 1/2026, §33).
  C'est le terrain le plus solide pour PERIMETER : une mesure de
  minimisation volontaire, pas un droit nouveau.
- **Protection dès la conception et par défaut (art. 25), sécurité
  (art. 32).** Écouter en continu les annonces BLE, journaliser les
  signaux, conserver les reçus ou les hashs crée de nouvelles données.
  Un adoptant doit définir : ce qui est lu, ce qui n'est jamais
  journalisé, combien de temps, qui y accède, et comment un signal
  est oublié. « Pas de journal du tout » peut entrer en conflit avec
  la sécurité, l'audit et, en vidéoprotection, la journalisation des
  accès aux images : il faut distinguer journal des personnes
  protégées (à éviter) et journal d'accès des opérateurs (souvent
  requis).
- **Finalité (art. 5(1)(b), 6(4)).** Réutiliser des images/voix pour
  entraînement IA, publicité ou identification après une collecte pour
  sécurité/assistance exige une analyse de compatibilité et souvent
  une autre base légale. Un signal `no-identify`/`no-retain` ignoré
  pour entraîner un modèle serait particulièrement difficile à
  justifier.

### 2.5 AIPD / DPIA, DPO, registre

- **AIPD (art. 35).** Obligatoire avant un traitement susceptible
  d'engendrer un risque élevé, notamment surveillance systématique à
  grande échelle d'une zone accessible au public (art. 35(3)(c)),
  traitement à grande échelle de données sensibles (art. 35(3)(b)),
  ou types listés par la CNIL (délibération n° 2018-327). Un petit café
  n'est pas automatiquement dans l'art. 35(3)(c) ; un réseau de lieux,
  une école, un hôpital, un transporteur, un fabricant déployant la
  captation à grande échelle, ou un appariement biométrique doivent
  sérieusement évaluer l'AIPD, et la documenter même si la conclusion
  est « non requise ». PERIMETER ne « fait » pas l'AIPD de l'adoptant.
- **DPO (art. 37), registre (art. 30), sous-traitance (art. 28),
  transferts (chap. V).** À évaluer par l'adoptant selon son échelle
  et ses prestataires. Un SDK open source ne transfère pas ces
  obligations au mainteneur, mais la documentation du projet peut
  fournir une check-list honnête.

### 2.6 Exemption domestique : étroite, pas un blanc-seing

L'art. 2(2)(c) exclut l'activité purement personnelle ou domestique.
Le CEPD : partage à un proche ou traduction privée peuvent en
relever ; diffusion publique sur un réseau social, usage
professionnel/politique/officiel font du porteur un responsable
(Statement 1/2026, §§13-14, jurisprudence *Lindqvist*, *Ryneš*,
*Buivids*). Même hors RGPD, droit à l'image, vie privée et droit
pénal restent applicables. La formule actuelle « l'exemption
domestique pour les lunettes n'est pas tranchée » est donc à
actualiser : le principe est clarifié, l'application reste au cas par
cas.

---

## 3. ePrivacy et équipement terminal

La directive 2002/58/CE (ePrivacy), transposée notamment en France
par la loi Informatique et Libertés, encadre notamment l'accès/le
stockage d'informations dans l'équipement terminal d'un utilisateur
(art. 5(3)) : consentement en principe, sauf transmission d'une
communication ou service explicitement demandé et strictement
nécessaire. Le CEPD note que des lunettes peuvent, dans certaines
circonstances, être un équipement terminal auquel le cadre ePrivacy
peut s'appliquer, notamment quand des capteurs collectent, stockent
localement et traitent images/vidéo/son, ou rendent l'information
disponible à un serveur distant (Statement 1/2026, §32 et note 36,
renvoyant à ses Guidelines 2/2023 sur le champ technique de
l'art. 5(3)).

Pour PERIMETER, trois prudences :

1. Écouter une annonce BLE **volontairement diffusée** pour être lue
   n'est pas la même chose qu'accéder à des informations stockées dans
   le téléphone d'autrui. Mais lire le signal complet via GATT, sonder
   un appareil, ou corréler des identifiants radio peut changer
   l'analyse. Ne pas affirmer « ePrivacy ne s'applique pas ».
2. L'app de la personne ayant émis un signal stocke des réglages et une clé sur
   son terminal : c'est le service qu'elle a explicitement demandé,
   à condition de rester strictement nécessaire, sans traceurs.
3. La notification de proximité évoquée par le CEPD doit rester
   refusable et ne pas permettre de suivre les porteurs de lunettes
   (Statement 1/2026, §24). Le même principe vaut pour PERIMETER :
   détecter des capteurs ne doit pas devenir un registre des lieux
   visités ni des personnes rencontrées.

Le règlement ePrivacy de remplacement n'est pas le texte applicable
aujourd'hui ; ne pas présenter des propositions (y compris les
discussions « Digital Omnibus » sur des signaux lisibles par machine)
comme du droit en vigueur sans vérification au Journal officiel.

---

## 4. France : image, vie privée, pénal, vidéoprotection

### 4.1 Droit à l'image et vie privée

- Art. 9 du Code civil : chacun a droit au respect de sa vie privée,
  dans les lieux privés et publics (rappelé par la CNIL). Le droit à
  l'image permet d'autoriser ou refuser reproduction et diffusion
  publique de son image.
- En pratique (service-public.fr, fiche « Droit à l'image et respect
  de la vie privée ») : accord écrit précis (support, objectif, durée)
  pour utiliser une image reconnaissable ; lieu privé : accord dès
  que la personne est reconnaissable ; lieu public : accord si la
  personne est isolée et reconnaissable ; exceptions pour groupe/scène
  de rue sans individualisation, information, expression, art, dans
  les limites de la dignité et hors usage commercial. Le consentement
  à être filmé ne vaut pas accord pour diffuser.
- Conséquence pour PERIMETER : le signal est un refus exprimé avant
  diffusion, utile pour prouver qu'il n'y avait pas d'accord. Il ne
  crée pas le droit à l'image, qui existe déjà, et son absence ne vaut
  pas autorisation de publier une personne isolée reconnaissable.
- Mineurs : autorisation des titulaires de l'autorité parentale, et
  prudence renforcée. Une école ne peut pas traiter le signal d'un
  enfant, ou son absence, comme un consentement valable à tout.

### 4.2 Droit pénal (à citer sans dramatiser)

- Art. 226-1 du Code pénal : porter atteinte à l'intimité de la vie
  privée en fixant, enregistrant ou transmettant, sans consentement,
  l'image d'une personne se trouvant dans un lieu privé (ou des
  paroles privées/confidentielles) : 1 an d'emprisonnement et
  45 000 € d'amende (rappelé par la CNIL). L'art. 226-2 vise la
  conservation/divulgation/utilisation de tels enregistrements ;
  d'autres textes visent notamment les montages et contenus sexuels
  non consentis. L'application dépend des faits, du lieu, de
  l'intention et des exceptions.
- PERIMETER ne doit ni promettre une infraction dès qu'un signal est
  ignoré, ni laisser croire qu'un lieu public est une zone sans droit.
  La formulation honnête : « ignorer un refus clair peut aggraver une
  situation déjà encadrée par le droit à l'image, la vie privée et,
  selon les faits, le droit pénal ; seul un juge/autorité peut
  qualifier un cas précis. »

### 4.3 Vidéoprotection vs vidéosurveillance

Distinction française essentielle pour les lieux adoptants :

- **Vidéoprotection** : voie publique et lieux ouverts au public,
  code de la sécurité intérieure (CSI), art. L.251-1 et suivants.
  Installation subordonnée à autorisation du préfet (préfet de police
  à Paris) après avis de la commission départementale, en principe
  pour 5 ans renouvelable ; finalités encadrées ; information du
  public ; accès réservé aux personnes habilitées ; conservation
  limitée, en principe pas plus d'un mois hors procédure ; droits
  d'accès des personnes filmées. La CNIL contrôle le respect des
  règles de données personnelles.
- **Vidéosurveillance** : lieux non ouverts au public (réserves,
  bureaux, entrepôts). Pas d'autorisation préfectorale au titre du
  CSI, mais RGPD/loi Informatique et Libertés, information des
  salariés/visiteurs, finalité légitime, conservation limitée
  (en principe pas plus d'un mois selon la CNIL), accès restreint,
  registre.
- Un même lieu peut relever des deux régimes, caméra par caméra
  (salle ouverte au public vs réserve). Un panneau PERIMETER ne
  remplace ni l'autorisation préfectorale, ni l'information
  vidéoprotection, ni l'information des salariés et la consultation
  des instances représentatives quand elle est requise.
- **Conflit à gérer explicitement :** si un lieu est autorisé/tenu de
  conserver des images de sécurité, il ne peut pas promettre
  « rien n'est stocké » pour ces caméras. Il doit séparer : caméras de
  sécurité (régime CSI/RGPD, pas de promesse PERIMETER de
  non-rétention) et caméras/fonctions qui respectent le signal
  (floutage avant stockage, pas d'identification). Mélanger les deux
  dans un badge unique est la promesse la plus dangereuse du projet.

### 4.4 Travail, école, santé, lieux sensibles

- **Travail :** déséquilibre de pouvoir, consentement rarement libre,
  information/consultation, proportionnalité. Le signal d'un salarié
  ne doit pas devenir un marqueur disciplinaire ; l'absence de signal
  ne vaut pas accord à une surveillance.
- **École / mineurs :** vulnérabilité, autorité parentale, finalités
  pédagogiques/sécurité à distinguer. Le CEPD cite écoles et lieux
  avec mineurs parmi les contextes sensibles.
- **Santé :** données de santé art. 9, secret professionnel, lieux où
  l'intimité est attendue. `allow: doctor` est un exemple de design,
  pas un mécanisme de consentement médical ni d'accès au dossier.
- **Vestiaires, toilettes, cabinets, piscines/plages, domicile :**
  captation souvent inappropriée ou interdite par le droit national,
  le règlement intérieur ou la dignité des personnes, indépendamment
  de PERIMETER (CEPD Statement 1/2026, §10).

---

## 5. AI Act européen : où il mord, où il ne mord pas

Règlement (UE) 2024/1689. Calendrier confirmé par la Commission :
interdictions applicables depuis le 2 février 2025 ; transparence
art. 50 à partir d'août 2026 ; haut risque annexe III reporté au
2 décembre 2027 et annexe I au 2 août 2028 par l'« AI Omnibus »
(vérifier le texte consolidé avant toute date publique précise).

- **PERIMETER seul** (règles déterministes : lire 4 drapeaux, décider
  de flouter) n'est pas, en soi, un système d'IA au sens de l'AI Act.
  Ne pas se présenter comme « conforme AI Act » pour un protocole qui
  n'est pas un système d'IA : ce serait une conformité vide.
- **Le système qui capte** peut l'être : détection/reconnaissance
  faciale, identification vocale, catégorisation biométrique,
  reconnaissance d'émotions, assistant qui décrit les personnes.
  Selon l'usage : pratiques interdites art. 5 (notamment scraping non
  ciblé d'images faciales pour créer/étendre une base de
  reconnaissance ; reconnaissance d'émotions au travail/éducation
  sauf raisons médicales/sécurité ; catégorisation biométrique
  inférant des traits sensibles ; identification biométrique à
  distance en temps réel dans l'espace public à des fins répressives
  hors exceptions étroites), haut risque annexe III (biométrie :
  identification à distance, catégorisation, émotions, quand elles
  sont licites), transparence art. 50 (informer les personnes exposées
  à une reconnaissance d'émotions/catégorisation biométrique ;
  marquer les contenus synthétiques ; informer qu'on interagit avec
  une IA).
- **Fournisseur vs déployeur.** Le fabricant/fournisseur du système
  d'IA et le lieu/utilisateur professionnel qui le déploie n'ont pas
  les mêmes obligations. Un lieu qui achète des lunettes « avec IA »
  ne peut pas se contenter du badge PERIMETER ; un fabricant ne peut
  pas dire « PERIMETER rend notre reconnaissance faciale licite ».
- **Articulation RGPD/AI Act :** l'AI Act ne fournit pas de base légale
  RGPD et n'autorise pas un traitement de données personnelles. Les
  deux cadres se cumulent. Le signal peut être une mesure de
  minimisation/transparence dans une évaluation, jamais un passeport.

---

## 6. Fabricants de lunettes/caméras : obligations et attentes

Il n'existe pas, à la date de ce document, d'obligation UE/FR
générale pour un fabricant de respecter PERIMETER ou un signal
« do not sense me » équivalent. Ce qui existe :

1. **RGPD art. 25 et responsabilité de contrôleur** quand le fabricant
   ou le fournisseur de service détermine finalités/moyens. Le CEPD
   encourage des normes sectorielles et des mesures par défaut
   (floutage des passants sur l'appareil, pas de stockage persistant
   par défaut, indicateurs difficiles à contourner). « Encourage » et
   « devrait envisager » ne sont pas « la loi impose PERIMETER ».
2. **AI Act** selon les fonctions IA (voir §5).
3. **Sécurité des produits, radio, cybersécurité, accessibilité,
   consommation :** selon le produit et le canal de vente (sécurité
   générale des produits, équipements radio, produits connectés,
   pratiques commerciales trompeuses). À faire vérifier produit par
   produit avant d'affirmer une obligation précise. En particulier,
   annoncer une fonction de protection de la vie privée qui ne marche
   pas, ou un indicateur d'enregistrement contournable présenté comme
   fiable, crée un risque consommateur distinct du RGPD.
4. **Engagements volontaires :** si un fabricant intègre le SDK, signe
   un engagement, ou affiche une compatibilité, ses conditions,
   sa documentation et sa publicité deviennent la référence. Le projet
   doit donc définir des niveaux de conformité testables plutôt qu'un
   badge binaire invérifiable.

Formulation honnête pour `GLASSES.md` : « ce que des lunettes
**devraient faire pour prétendre respecter PERIMETER** », pas « ce
que les fabricants doivent faire » au sens légal.

---

## 7. GPC et opposabilité d'un signal volontaire

Global Privacy Control est le précédent le plus instructif, parce
qu'il montre **comment** un signal devient contraignant : par la loi,
pas par la seule élégance du protocole.

- En Californie, les règlements CCPA (11 CCR § 7025) imposent aux
  entreprises qui vendent/partagent des informations personnelles de
  traiter un signal de préférence d'opt-out conforme comme une demande
  valable d'opposition à la vente/partage. La California Privacy
  Protection Agency rappelle que GPC (en-tête HTTP / propriété
  JavaScript) satisfait ces critères, et que l'obligation a été
  appliquée, notamment dans l'accord Sephora de 2022. D'autres États
  américains (Colorado, Connecticut, etc.) imposent de respecter des
  mécanismes universels d'opt-out, avec des périmètres différents
  (vente, partage, publicité ciblée). À partir du 1er janvier 2027,
  la Californie impose aussi aux navigateurs d'offrir un tel signal
  (AB 566 / Opt Me Out Act).
- Le signal GPC lui-même n'est pas une loi : c'est une spécification
  (communauté W3C). Sa force vient de textes qui rattachent le signal
  à un droit existant (opt-out), définissent qui doit le respecter,
  pour quelles opérations, avec quelles exceptions et quelle preuve.
- **Do Not Track** est le contre-exemple : signal largement diffusé,
  sans effet contraignant général, largement ignoré puis abandonné.
  `robots.txt` est un autre modèle : respect volontaire massif parce
  qu'utile aux deux côtés et peu coûteux, formalisé tardivement
  (RFC 9309), sans sanction générale en cas d'ignorance.

Transposition à PERIMETER, par ordre de force croissante :

| Niveau | Mécanisme | Effet |
|---|---|---|
| 0 | Signal diffusé, aucun adoptant | Demande lisible par machine. Aucune obligation pour le capteur. |
| 1 | Adoptant volontaire (lieu, fabricant) | Engagement public/contractuel de l'adoptant ; preuve par reçu, tests, panneau. Révocable, à condition de cesser de l'annoncer. |
| 2 | Norme de fait / standard ouvert (W3C, IETF, Khronos/OpenXR, secteur) | Attente technique et de marché ; peut nourrir l'état de l'art (RGPD art. 25/32) sans créer seul une obligation. |
| 3 | Référence par un régulateur (lignes directrices CNIL/CEPD) | Poids interprétatif fort sur minimisation/transparence/opposition ; toujours pas un droit nouveau si le texte ne le crée pas. |
| 4 | Contrat / marchés publics / conditions de plateforme | Obligation pour les parties/contractants, sanctions contractuelles. |
| 5 | Loi ou règlement rattachant le signal à un droit (modèle GPC) | Opposabilité générale dans le périmètre défini par le texte. N'existe pas aujourd'hui pour « ne me capte pas » en UE/FR à la connaissance de cette analyse. |

**Donc :** PERIMETER peut promettre de construire les niveaux 0-2 et
de documenter pour les niveaux 3-5. Il ne peut pas promettre le
niveau 5.

Autre leçon GPC : le périmètre contraignant est **étroit et précis**
(vente/partage/publicité ciblée), pas « ne me traitez plus jamais ».
Les 4 drapeaux PERIMETER gagneraient à être définis avec la même
précision opérationnelle : quelle opération, quel capteur, quel
délai, quelle exception, quelle preuve, quel comportement en cas de
conflit ou d'échec.

---

## 8. Ce que PERIMETER peut et ne peut pas promettre

### Peut promettre (si c'est vrai et testé)

- « PERIMETER est un protocole ouvert et un SDK de référence qui
  permettent à une personne d'exprimer, dans un format lisible par
  une machine, une demande de ne pas être enregistrée, identifiée ou
  retenue, et à un capteur volontaire de la respecter localement. »
- « Dans notre démo / notre implémentation de référence, aucun compte
  n'est requis, les réglages restent sur l'appareil, et le signal
  diffusé ne contient ni nom, ni photo, ni gabarit facial » — à
  condition de lister exactement ce qui est diffusé et de ne pas dire
  « aucune donnée ».
- « Un adoptant qui s'engage publiquement, configure ses capteurs et
  émet des reçus signés rend son engagement vérifiable et son
  manquement attribuable. »
- « Le signal peut aider un responsable de traitement à démontrer
  minimisation et prise en compte d'un refus, dans le cadre de ses
  obligations existantes. » (Conditionnel, pas une garantie CNIL.)
- « Le reçu atteste la déclaration de l'émetteur pour un signal et un
  moment donnés ; il ne prouve pas à lui seul qu'aucune autre caméra
  n'a rien stocké. »

### Ne peut pas promettre

- Un droit légal nouveau, une opposabilité aux CCTV, à la police, à
  un employeur, à un lieu non adoptant, ou à des lunettes non
  compatibles.
- « Vous êtes invisible / intraçable / protégé partout / à 100 %. »
- « Aucune donnée n'est collectée / rien n'est envoyé » sans
  périmètre : le signal est diffusé, la caméra traite des images, le
  reçu contient des métadonnées, GitHub/hébergeurs traitent leurs
  propres données.
- « 0 stockée » comme fait général, alors que c'est un compteur
  déclaré par l'émetteur, pour les capteurs qu'il déclare avoir vus.
- « Les régulateurs ont demandé PERIMETER / approuvé le protocole. »
  La CNIL et le CEPD ont appelé à la vigilance, à la transparence et
  à des mesures de minimisation ; ils n'ont pas approuvé PERIMETER.
- « Conforme RGPD / AI Act / ePrivacy » pour un protocole, un lieu ou
  un produit sans évaluation du traitement précis.
- « Dans votre EUDI Wallet dès aujourd'hui » (voir `EUDI-ANGLE.md`).
- « Le consentement n'est plus nécessaire » ou, inversement,
  « tout enregistrement sans signal est illégal ».

### Par juridiction (aperçu, pas exhaustif)

| Juridiction | Cadre dominant | Place possible du signal |
|---|---|---|
| UE / France | RGPD, loi Informatique et Libertés, ePrivacy transposée, droit à l'image/vie privée, CSI pour la vidéoprotection, AI Act | Mesure volontaire de minimisation/opposition lisible ; engagement public d'adoptant ; pas d'opposabilité générale connue. |
| Autres États membres UE | RGPD + lois nationales (image, travail, surveillance, pénal) variables | Même principe, détails nationaux à vérifier avant toute promesse locale. |
| Royaume-Uni | UK GDPR, Data Protection Act, surveillance codes | Volontaire sauf engagement/norme ; ne pas transposer les conclusions UE sans vérification. |
| États-Unis | Pas de loi fédérale générale équivalente au RGPD ; lois d'État (CCPA/CPRA, CPA…), droit à l'image/privacy torts variables, enregistrement audio selon État (one-party/two-party consent) | GPC montre qu'un signal peut devenir contraignant pour l'opt-out de vente/partage ; aucun équivalent général « do not sense me » connu. L'audio est particulièrement sensible selon l'État. |
| Ailleurs | Très variable | Aucune promesse mondiale. Dire « partout » seulement comme vision étiquetée, jamais comme état du droit. |

---

## 9. Questions à poser avant toute affirmation plus forte

À un avocat / DPO externe, à la CNIL/CEPD dans le cadre déjà engagé,
sans demander une « approbation » que ces autorités ne donnent pas
ainsi :

1. Un signal diffusé en BLE, reçu par un responsable identifiable,
   peut-il valoir opposition art. 21 ou refus/retrait de consentement
   pour une finalité précise ? Quelles conditions d'identification du
   destinataire et de la personne, sans créer un fichier des refus ?
2. L'écoute d'annonces BLE et la lecture GATT du signal complet
   relèvent-elles de l'art. 5(3) ePrivacy / de sa transposition
   française ? Quelles limites (scan passif, pas de sondage, pas de
   journalisation) ?
3. À partir de quand l'appariement signal↔visage/voix devient-il un
   traitement biométrique art. 9 ? Quelles architectures restent de
   la simple détection + floutage ?
4. Pour un lieu ouvert au public sous vidéoprotection CSI, quelles
   caméras peuvent licitement flouter/ne pas retenir sur signal, et
   lesquelles doivent être exclues de la promesse ? Faut-il modifier
   l'autorisation préfectorale ou l'information du public ?
5. Quelles mentions minimales sur un panneau et une page lieu pour ne
   pas induire en erreur (périmètre, exceptions sécurité, contact
   droits, durée, échecs possibles) ?
6. Un reçu signé a-t-il une valeur probante particulière, ou seulement
   une valeur d'engagement public ? Quelles métadonnées éviter ?
7. Mineurs, salariés, patients : qui peut activer/refuser, et comment
   éviter que le signal devienne un marqueur de vulnérabilité ?
8. Fabricants : quelles mesures le CEPD/CNIL attendent-ils comme
   état de l'art art. 25 pour les lunettes (indicateur, floutage par
   défaut, notification de proximité), et une norme sectorielle est-elle
   envisagée ?

---

## Sources primaires et officielles consultées

- CNIL, « Les lunettes connectées : la CNIL appelle à la vigilance » :
  https://www.cnil.fr/fr/lunettes-connectees-appel-a-la-vigilance
- CEPD, *Statement 1/2026 on smart glasses*, adopté le 13 octobre 2026 :
  https://www.edpb.europa.eu/system/files/2026-10/20261310_edpb_statement_smart-glasses_en.pdf
- CEPD, communiqué du 13 octobre 2026 :
  https://www.edpb.europa.eu/news/edpb-publishes-statement-on-the-data-protection-challenges-of-smart-glasses_en
- Commission européenne, AI Act — calendrier et application :
  https://digital-strategy.ec.europa.eu/en/policies/enforcement-ai-act
  et https://digital-strategy.ec.europa.eu/en/faqs/navigating-ai-act
- eIDAS consolidé (règlement (UE) n° 910/2014 modifié par le règlement
  (UE) 2024/1183) : https://eur-lex.europa.eu/eli/reg/2014/910
- California Privacy Protection Agency, présentation sur les signaux
  d'opt-out / GPC (6 août 2026) :
  https://cppa.ca.gov/meetings/materials/20260806_07_02.pdf
- CNIL, vidéosurveillance dans les commerces (fiche signalée comme
  obsolète/en cours de mise à jour sur la page elle-même ; utilisée
  seulement pour les principes stables : information, accès restreint,
  conservation en principe ≤ 1 mois) :
  https://www.cnil.fr/fr/la-videosurveillance-dans-les-commerces
- Textes cités par numéro, à vérifier sur EUR-Lex / Légifrance avant
  publication : RGPD (UE) 2016/679 ; directive 2002/58/CE ; AI Act
  (UE) 2024/1689 ; règlement (UE) 2024/1183 ; Code civil art. 9 ;
  Code pénal art. 226-1 et suivants ; code de la sécurité intérieure,
  art. L.251-1 et suivants.

*Document d'information interne au projet. Aucune affirmation de ce
document ne doit être reprise publiquement comme « avis juridique ».*
