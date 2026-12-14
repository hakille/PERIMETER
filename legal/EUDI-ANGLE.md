# PERIMETER et l'EUDI Wallet — pertinence réelle

**Date :** 2026-12-14 · **Statut :** analyse d'information, pas un
avis juridique, pas une intégration. Complète `EUDI.md` (note de
design v0.4) sans le modifier.

## Verdict en une phrase

L'EUDI Wallet est une **piste secondaire et lointaine** pour gérer
une clé pseudonyme sous contrôle de l'utilisateur ; ce n'est ni un
canal de diffusion du signal vers des capteurs inconnus, ni une
source d'opposabilité, ni un prérequis pour PERIMETER — et le
présenter comme disponible aujourd'hui est la formulation la plus
dangereuse du dépôt (`README.md:50-54`, `SPEC.md:165-172`).

---

## 1. Ce qu'est l'EUDI Wallet, juridiquement

Le règlement (UE) 2024/1183 modifie le règlement eIDAS
(n° 910/2014). Points utiles, vérifiés dans le texte consolidé et les
synthèses officielles/professionnelles consultées :

- Chaque État membre doit fournir au moins un portefeuille européen
  d'identité numérique au plus tard le **24 décembre 2026**
  (art. 5a(1) : 24 mois après l'entrée en vigueur des actes
  d'exécution, le 24 décembre 2024). Fourni directement, sous mandat,
  ou indépendamment mais reconnu par l'État membre.
- Le portefeuille permet, sous le contrôle de l'utilisateur, de
  demander, obtenir, sélectionner, combiner, stocker, supprimer,
  partager et présenter des données d'identification personnelle et
  des attestations électroniques d'attributs, en ligne et, le cas
  échéant, hors ligne, avec divulgation sélective (art. 5a(4)(a)).
- Il doit permettre de **générer des pseudonymes et de les stocker
  chiffrés localement** (art. 5a(4)(b)). Les parties utilisatrices
  (*relying parties*) ne doivent pas refuser l'usage de pseudonymes
  quand l'identification n'est pas requise par le droit de l'UE ou
  national (art. 5b(9) ; art. 5 : l'usage de pseudonymes choisis par
  l'utilisateur ne doit pas être prohibé, sous réserve des règles
  exigeant l'identification).
- Le cadre technique doit empêcher le suivi/corrélation des
  transactions après émission d'une attestation, sauf autorisation
  explicite, et permettre des techniques de préservation de la vie
  privée assurant la **non-liabilité** (*unlinkability*) quand
  l'attestation n'exige pas l'identification (art. 5a(16)).
- Une partie qui veut demander des données à un portefeuille doit
  s'**enregistrer** dans son État membre d'établissement, pour un
  usage prévu déclaré (art. 5b ; règlement d'exécution (UE) 2025/848
  sur l'enregistrement des parties utilisatrices). Le portefeuille
  vérifie que la demande reste dans le périmètre enregistré.
- Obligations d'acceptation (art. 5f), à ne pas simplifier :
  organismes publics quand ils exigent une identification
  électronique pour un service en ligne ; parties privées tenues,
  par le droit ou un contrat, d'utiliser une authentification forte
  pour l'identification en ligne — à la demande volontaire de
  l'utilisateur, au plus tard le 24 décembre 2027, micro et petites
  entreprises exclues ; très grandes plateformes en ligne quand elles
  exigent une authentification. Ce n'est pas « banques, santé,
  transports… doivent accepter PERIMETER » : c'est accepter le
  portefeuille pour s'authentifier/présenter des attributs, dans des
  cas définis.
- L'usage du portefeuille par la personne est volontaire. En faire la
  condition pour « ne pas être capté » exclurait les non-détenteurs,
  les mineurs selon les États, les visiteurs hors UE, et toute
  personne sans téléphone compatible.

## 2. Le malentendu à dissiper : présentation ≠ diffusion

Le modèle EUDI est une **présentation** : une partie utilisatrice
identifiée et enregistrée demande des attributs précis ; l'utilisateur
consent à présenter, sélectivement, à ce destinataire ; le portefeuille
journalise la transaction dans un tableau de bord (art. 5a(4)(d)).

Le modèle PERIMETER est une **diffusion** : une personne émet un
signal de proximité à des capteurs inconnus, sans savoir qui écoute,
sans demande préalable, sans destinataire enregistré, idéalement sans
journal de rencontres.

Conséquences :

| Question | EUDI Wallet | PERIMETER |
|---|---|---|
| Qui initie ? | La partie utilisatrice demande ; l'utilisateur présente | La personne diffuse ; le capteur écoute |
| Destinataire | Identifié, enregistré, usage déclaré | Inconnu, non enregistré (lunettes d'un passant, caméra d'un lieu) |
| Données | Attributs émis par un fournisseur d'attributs / données d'identification | Préférence auto-déclarée, 4 drapeaux |
| Preuve | Attestation signée par un émetteur, présentation vérifiable | Signature d'une clé tournante auto-générée |
| Journal | Tableau de bord des transactions du portefeuille | Aucun journal de rencontres souhaité |
| Effet juridique | Acceptation obligatoire dans les cas art. 5f | Aucune opposabilité générale |

Brancher les deux sans repenser le modèle créerait soit un
portefeuille qui diffuse en continu (hors de son cadre de
présentation et de consentement par transaction), soit des capteurs
qui doivent s'enregistrer comme parties utilisatrices pour recevoir
un refus — absurde pour des lunettes de passant, lourd pour un café,
et contraire à l'idée « réglé une fois, silencieux ».

## 3. Trois usages possibles, par pertinence décroissante

### 3.1 Garde d'une clé pseudonyme tournante (piste la plus défendable)

Idée déjà dans `EUDI.md` §2 : la clé Ed25519 du signal est générée/
conservée par le portefeuille plutôt que par l'app, rotation 30 jours,
aucun attribut d'identité dans le signal, la caméra vérifie une
signature sans savoir qu'elle vient d'un portefeuille.

- **Bénéfice réel :** coffre de clés de niveau étatique, récupération,
  confiance de l'utilisateur, pseudonymes prévus par l'art. 5a(4)(b).
- **Obstacles non résolus :** existe-t-il une API permettant à une app
  tierce de faire signer un message arbitraire (chaîne canonique
  PERIMETER) par une clé pseudonyme du portefeuille, sans présentation
  d'attribut, sans destinataire enregistré, sans journal de
  transaction révélant les rencontres ? Les questions de `EUDI.md` §4
  restent les bonnes ; aucune réponse publique vérifiée dans cette
  mission ne permet d'affirmer que c'est possible.
- **Alternative immédiate :** trousseau de l'OS (Keychain/Keystore),
  passkeys/WebAuthn pour les interactions où un destinataire existe.
  Le bénéfice EUDI marginal doit être démontré, pas supposé.

### 3.2 Attestation d'attribut « préférence de non-captation »

Définir un attribut officiel « ne me capte pas » émis dans le
portefeuille, présenté à un lieu/capteur.

- **Problème de nature :** un attribut EUDI atteste en principe un
  fait vérifié par un émetteur (âge, permis, diplôme, qualité). Une
  préférence est auto-déclarée et révocable à tout instant ; elle
  n'a pas besoin d'un émetteur qualifié, et une attestation qualifiée
  (QEAA, prestataire de confiance qualifié) serait disproportionnée.
  Une attestation non qualifiée auto-émise n'ajoute guère de preuve
  par rapport à une clé d'appareil.
- **Problème de destinataire :** présenter suppose une partie
  utilisatrice enregistrée qui demande l'attribut. Un passant en
  lunettes ne l'est pas ; un lieu devrait s'enregistrer pour recevoir
  des refus, avec usage déclaré et certificats — friction inverse de
  l'adoption par les petits lieux.
- **Problème de liaison :** si l'attestation est liée, même
  indirectement, aux données d'identification du portefeuille, le
  refus devient rattachable à une identité d'État. C'est la ligne
  rouge `VISION.md` §2.2 n° 6 : aucun attribut d'identité dans le
  signal, jamais.
- **Conclusion :** ne pas poursuivre un attribut officiel sans demande
  explicite d'un régulateur ou d'un organisme de normalisation, et
  sans démonstration de non-liabilité. `EUDI.md` §3 le dit déjà :
  « le signal est l'attribut ».

### 3.3 Canal de distribution / réglage dans le portefeuille

« Régler PERIMETER dans son EUDI Wallet » comme on règle une
préférence, le portefeuille diffusant ensuite en BLE.

- Aucun cadre connu ne fait du portefeuille un émetteur BLE permanent
  de préférences vers des tiers non enregistrés.
- Cela concentrerait identité, préférences de refus et rencontres
  dans l'application la plus sensible du téléphone, avec un tableau
  de bord de transactions conçu pour la traçabilité par l'utilisateur
  — l'inverse du « aucun journal » de PERIMETER, sauf conception
  contraire démontrée.
- Dépendance aux calendriers et choix de chaque État membre, aux
  certifications de portefeuilles et d'apps tierces, et à l'adoption
  réelle par les citoyens, inconnue à ce jour.

## 4. Ce que l'EUDI ne donnera pas à PERIMETER

- **Pas d'opposabilité.** L'art. 5f oblige certaines parties à
  accepter le portefeuille pour l'authentification/présentation,
  pas à respecter un signal de refus de captation. Même présenté via
  un portefeuille, « ne me capte pas » resterait une demande tant
  qu'aucun texte ne la rattache à un droit (modèle GPC, voir
  `CADRE-LEGAL.md` §7).
- **Pas de preuve de respect.** Une présentation vérifiée prouve
  qu'un attribut a été présenté à un destinataire, pas qu'une caméra
  a flouté ou n'a rien stocké.
- **Pas d'anonymat automatique.** Pseudonymes et non-liabilité sont
  des exigences du cadre, leur réalisation dépend des protocoles
  (formats mdoc / SD-JWT VC, OID4VP/OID4VCI dans l'ARF), des
  implémentations et des métadonnées. À vérifier sur pièces, pas sur
  slogans.
- **Pas d'universalité.** Volontaire, européen, lié à un téléphone et
  à un État membre. PERIMETER doit fonctionner sans portefeuille :
  téléphone, badge, QR/NFC, et surtout droits existants sans aucun
  signal.

## 5. Conditions avant de rouvrir le chantier EUDI

Ne rouvrir que si toutes les conditions suivantes sont réunies :

1. Retours de régulateurs (CNIL/CEPD) et au moins un lieu pilote réel
   sans EUDI : le problème à résoudre est démontré.
2. Réponse écrite d'une équipe EUDI/ARF aux questions de `EUDI.md` §4,
   notamment signature arbitraire par clé pseudonyme sans présentation
   d'attribut et sans destinataire enregistré.
3. Prototype hors production avec portefeuille de test, aucune donnée
   d'identité réelle, vérification par la CLI existante, analyse de
   liaison (que voit le capteur ? que journalise le portefeuille ?
   que peut corréler l'émetteur ?).
4. Comparaison honnête avec trousseau OS + passkeys : bénéfice net
   démontré pour l'utilisateur, pas seulement prestige institutionnel.
5. Garantie écrite dans la spec : canal optionnel, aucun attribut
   d'identité dans le signal/le reçu, fonctionnement complet sans
   portefeuille, retrait possible sans perdre la protection.

## 6. Questions à poser (complément à `EUDI.md` §4)

1. Un portefeuille peut-il signer un message arbitraire court avec un
   pseudonyme tournant, à la demande d'une app tierce, sans
   présentation d'attribut et sans partie utilisatrice enregistrée ?
   Si non, est-ce un choix de conception définitif ?
2. La génération/stockage de pseudonymes (art. 5a(4)(b)) couvre-t-elle
   des clés de signature réutilisables hors transaction, avec rotation
   et révocation, ou seulement l'authentification auprès d'une partie
   utilisatrice ?
3. Que journalise le tableau de bord (art. 5a(4)(d)) dans un tel usage,
   et peut-on éviter tout journal de rencontres avec des capteurs ?
4. Existe-t-il un cadre pour une attestation auto-déclarée de
   préférence, non qualifiée, non liée à l'identité ? Qui l'émettrait,
   qui la révoquerait, et quel gain par rapport à une clé d'appareil ?
5. Quelles certifications une app tierce devrait-elle obtenir, État
   membre par État membre, pour interagir ainsi avec un portefeuille ?
6. Les travaux ARF sur les pseudonymes et la non-liabilité prévoient-ils
   des présentations à des destinataires non enregistrés ou une
   diffusion de proximité ? Si oui, dans quel cadre de consentement ?

## Sources

- eIDAS consolidé (règlement (UE) n° 910/2014 modifié par le
  règlement (UE) 2024/1183), art. 5, 5a, 5b, 5f :
  https://eur-lex.europa.eu/eli/reg/2014/910
- Discussion ARF sur les pseudonymes (version 1.1, 18 mai 2026),
  citant les art. 5, 5a(4)(b), 5a(16), 5b(9) :
  https://eudi.dev/2.9.0/discussion-topics/e-rr-pseudonyms-including-user-authentication-mechanism/
- Synthèses professionnelles consultées pour les dates et
  l'enregistrement des parties utilisatrices (règlement d'exécution
  (UE) 2025/848) — à revérifier au Journal officiel avant publication :
  https://www.taylorwessing.com/en/insights-and-events/insights/2026/10/die-eudi-wallet-ist-da
  et https://www.matheson.com/insights/european-digital-identity-wallets-preparing-for-implementation/
- Documents du projet : `EUDI.md`, `SPEC.md` §6.4, `SPEC-V2.md` §4.4,
  `VISION.md` §2.2 n° 6.
