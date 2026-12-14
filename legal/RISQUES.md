# PERIMETER — Risques juridiques et mitigations

**Date :** 2026-12-14 · **Statut :** analyse d'information, pas un
avis juridique. Probabilités/impacts qualitatifs, à réévaluer après
le premier pilote et les premiers retours de régulateurs.

Principe : le risque principal de PERIMETER n'est pas d'être
« illégal ». C'est de **promettre plus que ce que le signal, les
adoptants et le droit peuvent tenir**, puis de perdre la confiance
qui est le seul actif du projet.

---

## 1. Matrice synthétique

| # | Risque | Pour qui | Prob. / Impact | Mitigation prioritaire |
|---|---|---|---|---|
| 1 | Promesse trompeuse (invisibilité, 0 stockée, EUDI, approbation régulateur) | Projet, adoptants | Élevée si textes actuels diffusés / Élevé | Corrections `FORMULATIONS.md` R1-R10 ; revue des affirmations avant presse/store/pilote |
| 2 | Lieu qui promet « rien stocké » alors que sa vidéoprotection conserve | Lieu, personnes filmées, projet | Moyenne / Élevé | Séparer caméras sécurité et caméras PERIMETER ; panneau honnête ; check-list CSI/RGPD |
| 3 | Appariement signal↔visage/voix qui identifie les refusants ou devient biométrique | Personnes protégées, adoptant, fabricant | Moyenne / Élevé | Architecture sans gabarit ; flouter tous ou ne pas enregistrer en cas de doute ; AIPD ; audit |
| 4 | Suivi par identifiant éphémère, hash, `place_id`, journaux de reçus | Personnes protégées | Moyenne / Élevé | Rotation, pas de journal des refus, compteurs agrégés, pas de publication en série, durées courtes |
| 5 | Signal ignoré présenté comme infraction automatique | Projet, adoptants, porteurs | Moyenne / Moyen | Langage : demande + engagement volontaire ; droits existants rappelés sans qualification d'un cas précis |
| 6 | Abus : échapper à une caméra légitime, détruire une preuve, gêner secours/sécurité | Lieux, tiers, projet (réputation) | Faible à moyenne / Élevé | Demandes pas droits ; exceptions sécurité explicites ; ne jamais conseiller d'entraver une obligation légale |
| 7 | Exception `allow` invoquée par un imposteur (faux médecin/lieu) | Personne protégée | Moyenne si déployé tel quel / Élevé | Ne pas déployer le scope libre comme autorisation ; authentifier le destinataire ; expiration courte ; confirmation locale |
| 8 | Mineurs, salariés, patients : consentement non libre, marqueur de vulnérabilité | Publics sensibles, adoptants | Moyenne / Élevé | Règles par contexte ; pas de sanction du refus ; autorité parentale ; consultation travail ; secret santé |
| 9 | Badge/certification auto-déclaré sans tests | Projet, adoptants, public | Élevée si badge diffusé tôt / Moyen-Élevé | Niveaux de conformité testables, tests publics, retrait du badge, pas de « certifié » sans tiers |
| 10 | Responsabilité open source / SDK défectueux | Mainteneur, intégrateurs | Faible / Moyen | Licence + limites claires ; versions, tests, sécurité ; ne pas vendre une garantie sans structure adaptée |
| 11 | Discrimination/accessibilité : floutage qui gêne aide visuelle, sécurité, identification légitime d'un proche | Utilisateurs, personnes handicapées | Moyenne / Moyen | Cas d'usage d'assistance explicites ; exceptions consenties ; tests avec personnes concernées |
| 12 | EUDI : liaison identité↔refus, exclusion des non-détenteurs, dépendance État/plateforme | Personnes, projet | Faible aujourd'hui / Élevé si mal conçu | Ligne rouge : aucun attribut d'identité dans le signal ; canal optionnel seulement ; voir `EUDI-ANGLE.md` |
| 13 | Données du projet lui-même (GitHub, site, e-mails, démo hébergée) | Projet, contributeurs | Moyenne / Moyen | Politique de confidentialité par surface ; contact privé ; minimiser journaux ; ne pas dire « aucune donnée » globalement |
| 14 | Marques/noms de fabricants, comparaison, « compatible » non testé | Projet | Faible / Moyen | Nominatif factuel seulement ; aucun logo/partenariat implicite ; « devrait faire » pas « fait » |
| 15 | Juridictions étrangères (audio two-party consent, image, surveillance) | Adoptants hors FR/UE | Moyenne si diffusion mondiale / Moyen | Aucune promesse mondiale ; avertissement par juridiction ; revue locale avant pilote étranger |

---

## 2. Risques du projet

### 2.1 Affirmations publiques et confiance

Le projet a déjà de bonnes lignes rouges (`VISION.md` §2.2,
`STORE.md` interdits). Le risque vient des accroches au présent et
des contradictions entre documents (EUDI, reçu, « aucune donnée »).
En droit français/européen, une pratique commerciale trompeuse peut
être sanctionnée indépendamment du RGPD ; pour un projet gratuit et
open source, le risque le plus probable est d'abord réputationnel et
relationnel (régulateurs, lieux pilotes, journalistes), avant d'être
contentieux. Mitigation : une seule source de vérité des promesses
(`FORMULATIONS.md`), revue systématique des chiffres et des verbes
(« doit », « prouve », « garantit », « jamais », « toujours »).

### 2.2 Approbation implicite de régulateurs ou de fabricants

Dire que les régulateurs ont « appelé de leurs vœux » le signal, ou
laisser entendre qu'un fabricant est compatible, expose à un
démenti public. Le CEPD/CNIL ont posé un problème et des attentes de
transparence/minimisation ; ils n'ont pas validé une solution.
Mitigation : citer exactement, dater, distinguer problème/solution,
ne jamais utiliser un logo ou un nom comme caution.

### 2.3 Badge lieu et « certification »

Un panneau « Nos caméras respectent PERIMETER » est un engagement du
lieu, mais le projet qui fournit le modèle, le badge et le compteur
peut être associé à un manquement. Sans critères testables, le badge
devient du *privacy washing*. Mitigation :

- niveaux nommés sans ambiguïté, par ex. « déclare respecter »,
  « testé selon le protocole public X le [date] », jamais « certifié
  conforme RGPD » ;
- périmètre obligatoire : caméras/fonctions incluses, exceptions
  sécurité, traitement local/cloud, conservation, contact droits ;
- procédure de signalement et de retrait du badge ;
- interdiction de publier des compteurs inventés ou des listes de
  reçus/hashes.

### 2.4 Sécurité et détournement

Rejeu BLE, usurpation, faux lieu signant de faux reçus, vol de clé du
lieu, corrélation radio, déni de service par faux signaux (flouter
tout le monde), ciblage des personnes qui refusent. Le pire cas
n'est pas toujours « un flou inutile » : dans un contexte de
sécurité, d'assistance ou de soin, un flou ou une non-rétention
inappropriés peuvent nuire ; inversement, un journal des refus peut
devenir une liste de personnes sensibles. Mitigation : modèle de
menaces tenu à jour (`SECURITY.md`), expiration courte, rotation,
pas de journal des personnes ayant reçu un reçu vérifié (métrique définie ainsi, pas une protection garantie), comportement d'échec défini
par contexte, audit externe avant tout déploiement sensible.

### 2.5 Structure et responsabilité

Projet solo, licence Apache-2.0 : la licence limite certaines
garanties entre licenciés, elle ne règle ni les promesses faites au
public, ni les obligations d'un futur service hébergé, d'un badge
payant, d'un SDK vendu ou d'un pilote contractuel. Avant de vendre,
héberger des données, certifier ou signer avec un lieu/une collectivité :
structure juridique, assurance, contrats, DPO/conseil selon le rôle
réel. Ne pas improviser ces engagements dans un README.

---

## 3. Risques des adoptants

### 3.1 Lieu (café, école, hôpital, employeur, transporteur)

- **Base légale et finalités :** sécurité, accueil, pédagogie, soin
  et communication sont des finalités distinctes. PERIMETER ne les
  fusionne pas.
- **Vidéoprotection CSI :** autorisation préfectorale, information,
  accès habilité, conservation limitée, droits d'accès. Promettre la
  non-rétention sur une caméra autorisée pour la sécurité peut
  contredire l'autorisation et tromper le public.
- **Travail :** information/consultation, proportionnalité, pas de
  surveillance déguisée des salariés, pas de conséquence disciplinaire
  liée au signal ou à son absence.
- **Mineurs/patients :** autorisations, vulnérabilité, secret,
  lieux intimes. Un pilote école/hôpital exige une AIPD et un avis
  DPO/juridique propres, pas seulement la check-list du projet.
- **Droits des personnes :** contact réel, délais, accès aux images,
  opposition/effacement selon les cas, réclamation CNIL. Le reçu ne
  remplace pas la réponse.
- **Prestataires :** contrat art. 28, cloud, transferts, réutilisation
  IA interdite sans base propre, sécurité art. 32.
- **Preuve et incidents :** définir à l'avance ce qui se passe en cas
  d'agression, d'accident, de réquisition, de demande d'accès
  contradictoire. Ne jamais promettre de détruire une preuve que la
  loi impose de conserver ou de transmettre.

Check-list minimale avant panneau : inventaire caméra par caméra ;
régime CSI/RGPD de chacune ; base légale et finalité ; information
public/salariés ; durée et accès ; AIPD évaluée ; test d'appariement
et d'échec ; reçu et contact droits ; formation du personnel ;
procédure de retrait de l'engagement.

### 3.2 Fabricant / fournisseur d'app ou d'IA

- Qualification responsable/conjoint/sous-traitant selon qui décide
  des finalités (cloud, entraînement, analytics).
- Art. 25 : floutage des passants par défaut ou sur signal, stockage
  persistant désactivé par défaut quand il n'est pas nécessaire,
  indicateur effectif difficile à contourner, notification de
  proximité refusable et non traçante.
- AI Act selon fonctions biométriques/émotionnelles/assistant ;
  RGPD art. 9 si identification unique.
- Publicité : ne pas annoncer « respecte la vie privée des passants »
  si le flux part dans le cloud avant floutage, si l'indicateur peut
  être masqué sans arrêt, ou si le reçu est auto-déclaré sans test.
- Accessibilité et sécurité : LED seule insuffisante pour certaines
  personnes ; floutage du passthrough à évaluer pour l'assistance
  visuelle et la sécurité physique.

### 3.3 Porteur de lunettes / caméra

Hors exemption domestique, il peut devenir responsable de traitement.
Même dedans, droit à l'image, vie privée et pénal s'appliquent.
PERIMETER ne lui donne ni le droit de filmer partout parce qu'aucun
signal n'est reçu, ni l'obligation légale générale de respecter un
signal — mais ignorer un refus clair, filmer dans un lieu intime ou
publier une personne reconnaissable sans accord l'expose selon les
règles existantes. La documentation doit le dire sans transformer le
signal en infraction automatique.

### 3.4 Personne qui active le signal

- Fausse sécurité : croire qu'elle n'est plus filmée alors que seuls
  des capteurs compatibles et honnêtes respectent la demande.
- Visibilité du refus : diffuser peut signaler une préférence, un
  contexte (exception médecin), ou attirer l'attention dans un lieu
  où peu de personnes l'utilisent.
- Suivi radio : identifiants, timing, corrélation avec d'autres
  signaux (Wi-Fi, BLE, paiement, transport) hors contrôle du projet.
- Exclusion : sans téléphone/badge, sans batterie, enfant, personne
  handicapée, personne ne pouvant pas diffuser en sécurité.
  PERIMETER doit rester un complément aux droits et aux panneaux,
  jamais la condition pour être respecté.

---

## 4. Risques de conception à trancher

1. **Appariement.** Comment savoir quel visage/quelle voix flouter
   sans identifier ? Options à documenter : flouter toutes les
   personnes dès qu'un signal est proche ; ne pas enregistrer ;
   appariement éphémère local démontré et audité. Chacune a un coût
   d'usage et un profil juridique différent. Ne pas laisser la spec
   promettre le sélectif si l'implémentation fait du tout-ou-rien.
2. **Voix.** Séparer une voix dans une conversation de groupe est
   techniquement et juridiquement plus dur que flouter un visage.
   « Ne pas transcrire la voix protégée » peut exiger de ne rien
   transcrire, ou de ne pas enregistrer l'audio. Le dire.
3. **Exceptions `allow`.** Scope libre non authentifié = pas une
   autorisation. Avant déploiement : identité du destinataire,
   finalité, durée, confirmation, révocation, journal local pour la
   personne seulement.
4. **Reçu.** Métadonnées minimales, pas de publication en série,
   signature du lieu avec rotation/révocation, formulation
   « déclaré ». Un reçu trop riche devient un journal de présence.
5. **Compteurs.** Agrégats seulement, seuils anti-réidentification
   dans les petits lieux, pas de hash publié, pas de classement des
   lieux qui incite à inventer des chiffres.
6. **Échec.** Signal illisible, batterie faible, caméra saturée,
   conflit de signaux, urgence : comportement par défaut écrit et
   testé. « Le plus protecteur gagne » doit avoir des exceptions de
   sécurité explicites, sinon les adoptants l'ignoreront en silence.

---

## 5. Lignes rouges juridiques (proposition)

1. Ne jamais annoncer un droit, une conformité ou une approbation qui
   n'existe pas.
2. Ne jamais promettre la non-rétention sur une caméra de sécurité
   ou sous obligation légale.
3. Ne jamais construire de base, liste ou journal des personnes qui
   refusent.
4. Ne jamais faire de l'absence de signal un consentement.
5. Ne jamais conditionner le respect des droits existants à
   l'activation de PERIMETER.
6. Ne jamais déployer `allow` comme autorisation sans authentification
   du destinataire.
7. Ne jamais présenter l'EUDI Wallet comme intégré ou obligatoire
   pour être respecté.
8. Ne jamais certifier un lieu/fabricant sans critères publics,
   tests datés et procédure de retrait.

---

## 6. Reste à faire (juridique, par priorité)

1. Corriger R1-R10 dans les documents publics (décision Amadou ;
   cette mission n'écrit que dans `legal/`).
2. Créer un canal de contact privé pour les questions vie privée,
   distinct des issues publiques, avant store/pilote.
3. Rédiger la check-list adoptant lieu (CSI/RGPD/AIPD/droits) et le
   modèle de panneau honnête.
4. Définir les niveaux de conformité testables et la procédure de
   retrait du badge.
5. Faire relire par un avocat/DPO externe : signal comme opposition,
   ePrivacy BLE/GATT, appariement biométrique, vidéoprotection,
   mineurs/salariés/patients.
6. Poser les questions de `CADRE-LEGAL.md` §9 aux régulateurs dans le
   cadre déjà engagé, sans demander d'approbation.
7. Avant tout pilote école/hôpital/transport/employeur : AIPD et avis
   propres à l'adoptant, pas seulement la documentation du projet.
