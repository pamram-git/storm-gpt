# 14. L'espace

Au-dessus du théâtre tournent les satellites des deux camps : satellites d'observation optique et radar, d'écoute électronique, de surveillance océanique, d'alerte avancée, de navigation et de télécommunications. STORM calcule leurs orbites et leurs passages, et vous laisse vous en servir : regarder où ils se trouvent, savoir quand un satellite adverse vous survole, demander une image d'une zone, lire ce qu'il a vu, voir où la navigation par satellite est brouillée.

Ce chapitre montre où trouver tout cela dans l'interface. Il ne décrit pas le fonctionnement des orbites, du renseignement, de l'alerte avancée, du brouillage ou du contre-espace : le volume 2 s'en charge, au chapitre 7 (sections 7.1 à 7.6) et, pour la navigation par satellite, à la section 8.3.

| Où regarder | Ce que vous y trouvez | Section |
|---|---|---|
| Options › Réalisme › **Espace (satellites)** | la mise en marche de l'espace | 14.1 |
| Options › **Espace** › **Orbites des satellites** | le téléchargement des orbites publiques | 14.1.1 |
| Couche **Espace (satellites)** | les satellites, leurs traces au sol, la carte en globe | 14.2 |
| Couche **Brouillage (GNSS et satellites)** | les zones de brouillage, la précision de navigation de votre camp | 14.5 |
| Fenêtre **Espace (satellites)**, onglet **Satellites** | la liste, la frise des passages, le contre-espace | 14.3, 14.6 |
| Fenêtre **Espace (satellites)**, onglet **Renseignement** | les demandes de prise de vue et les produits reçus | 14.4 |
| Fenêtre **Produit spatial** | le compte rendu d'une prise de vue et son image | 14.4 |
| Fiche d'unité, lignes **GNSS** et **Liaison satellite** | la navigation et la liaison satellite d'une unité | 14.5, 14.6 |

## 14.1 Activer l'espace

Les fonctions spatiales se règlent dans **Options › Réalisme › Espace (satellites)** : « oui » par défaut. Comme tous les réglages de réalisme, celui-ci est fixé au lancement d'une simulation et enregistré avec elle ; le changer en cours de simulation ne vaut que pour la suivante (section 17.2). Le réglage voisin, **Délai des produits spatiaux**, décide si un produit de renseignement arrive après un délai qui dépend de sa priorité ou dès la prise de vue.

Un scénario peut aussi exclure l'espace, quel que soit votre réglage (volume 4, section 11.2). Quand l'espace n'est pas calculé, la fenêtre Espace affiche « L'espace est désactivé pour cette simulation (Options › Réalisme › Espace). », et le même message s'affiche une fois quand vous allumez la couche Espace.

### 14.1.1 Les orbites des satellites

Les orbites publiques des satellites ne sont pas fournies avec STORM : vous les téléchargez depuis CelesTrak, le catalogue public tenu par T. S. Kelso. Elles font correspondre les passages des satellites à la réalité à la date du scénario.

- **Au premier lancement**, si aucune orbite n'a encore été téléchargée, STORM vous le propose dans la fenêtre **Orbites des satellites** : **Télécharger** les récupère tout de suite (environ 50 Ko, quelques dizaines de secondes) ; **Plus tard** ferme la fenêtre, qui ne s'affiche plus.
- **Ensuite**, à tout moment, ouvrez **Options › Espace** : la ligne **Orbites des satellites** indique « CelesTrak du JJ/MM/AAAA » ou « orbites de référence STORM (aucun fichier téléchargé) », et le bouton **Mettre à jour les orbites** lance un nouveau téléchargement. L'avancement, puis le résultat, s'affichent sous le bouton ; un système dont aucune orbite n'a été reçue y est nommé et vole sur son orbite de référence.
- **Sans orbites téléchargées**, STORM fonctionne entièrement hors connexion : chaque satellite vole sur l'**orbite de référence** de son système (périgée, apogée, inclinaison et plans donnés par la base). Ses passages ont une fréquence réaliste, mais leurs heures ne sont pas réelles.

Les orbites téléchargées valent pour les scénarios que vous chargez ensuite. Une simulation déjà en cours garde les siennes, et une sauvegarde contient toujours les orbites de ses satellites : la reprendre ne demande aucun téléchargement et donne les mêmes passages.

:::attention
CelesTrak demande de ne pas télécharger les mêmes données plus d'une fois toutes les deux heures. STORM respecte cette règle : un nouveau téléchargement moins de deux heures après le précédent est refusé, avec le nombre de minutes à attendre.
:::

Pour rappel des règles en vigueur, ouvrez **Aide › Espace et satellites…**, ou le bouton **?** de la fenêtre Espace : l'aide intégrée s'ouvre à la page consacrée à l'espace.

## 14.2 Sur la carte

### 14.2.1 La couche Espace et le globe

**Affichage › Espace (satellites)** allume la couche des satellites. La carte change alors de forme : elle quitte les limites du théâtre et devient un **globe**, que vous pouvez faire tourner et dézoomer jusqu'à voir la Terre entière. Un contour simplifié des continents complète le fond de carte hors du théâtre, et les noms du fond de carte (pays, villes) s'estompent pour ne pas masquer les satellites. Éteignez la couche, et la carte redevient plate, cadrée sur le théâtre.

Sur le globe, chaque satellite est un point à la couleur de son camp, accompagné de son nom :

- le point est **plein** quand le satellite est au-dessus du théâtre, **pâle** sinon ;
- sa **trace au sol** est dessinée en tirets de la même couleur : les dernières minutes et la révolution à venir ;
- le satellite **sélectionné** a un point plus gros cerclé de blanc et une trace plus marquée.

Vous ne voyez que les satellites connus de votre camp ; en mode Ares (chapitre 10), tous les satellites s'affichent. Les familles montrées sur la carte sont celles que vous cochez dans la fenêtre Espace (section 14.3) : par défaut, **Renseignement** et **Alerte avancée**. L'option **Seulement sur la carte** de la même fenêtre limite aussi la carte aux satellites qui voient ou traversent la zone affichée.

![Le globe avec la couche Espace : un satellite radar sélectionné, sa zone vue (gris) et la bande qu'il couvrira dans les dix prochaines minutes (jaune). Capture en anglais, en mode Ares.](img/space-globe.webp)

### 14.2.2 Sélectionner un satellite

Un clic sur un satellite le sélectionne ; ce clic ne donne aucun ordre à vos unités. Deux surfaces apparaissent alors autour de lui :

- en gris clair, la zone qu'il voit à plus de 10° au-dessus de l'horizon ;
- en jaune, la bande que son capteur couvrira dans les dix prochaines minutes.

La fenêtre **Fiche d'unité** affiche la fiche du satellite : catégorie et nations, système et nombre de satellites du système, position et altitude, période et inclinaison de l'orbite, périgée et apogée, rayon de la zone vue, résolution au sol et fauchée pour un satellite d'observation, origine de ses éléments orbitaux, puis ses prochains passages au-dessus du théâtre (heure de début, heure de fin, élévation maximale). Une ligne « publics (CelesTrak…) : connus des deux camps » ou « non publiés : orbite de référence, inconnue de l'adversaire » vous dit si l'adversaire connaît ce satellite.

Choisir un satellite dans la fenêtre Espace a le même effet ; si la couche Espace était éteinte, elle s'allume.

### 14.2.3 Les zones de renseignement

Les demandes de prise de vue et les produits reçus se dessinent sur la carte que la couche Espace soit allumée ou non :

| Dessin | Ce qu'il montre |
|---|---|
| cercle en tirets, couleur sable, étiqueté « Demande N · satellite heure » | une demande en attente, avec le satellite et l'heure prévus |
| cercle plein, couleur sable, étiqueté « Produit N (heure) » | la scène d'un produit reçu dans les douze dernières heures |
| point cyan | un objet repéré |
| point ambre | un objet reconnu |
| point rouge | un objet identifié |
| cercle ambre pâle | la zone d'erreur d'un émetteur ou d'un navire localisé par l'écoute ou la surveillance océanique (dernier produit de chaque sorte) |

Les noms des objets reconnus et identifiés apparaissent quand la carte est assez rapprochée. Un clic sur un objet ouvre le produit qui l'a vu (section 14.4.4). La légende (section 5.8) reprend ces dessins.

## 14.3 La fenêtre Espace : l'onglet Satellites

**Fenêtres › Espace (satellites)** ouvre la fenêtre. Elle a deux onglets, **Satellites** et **Renseignement** ; elle rouvre le dernier consulté.

![L'onglet Satellites en mode Ares : familles, camp, option « Seulement sur la carte », contre-espace, frise des passages et liste (capture en anglais : Intelligence, Early warning, Counter-space…).](img/space-sats.webp)

### 14.3.1 L'en-tête et les filtres

L'en-tête donne le nombre de satellites affichés sur le total (« 8 affichés sur 163 »), et « mode Ares » quand il est actif. Dessous, trois réglages filtrent la fenêtre :

- les **familles** : Renseignement, Alerte avancée, Navigation, Télécoms, Autres. Chaque bouton s'allume ou s'éteint ; ce choix vaut aussi pour la carte et il est conservé d'une session à l'autre ;
- le **camp** : Tous, bleu, rouge ;
- **Seulement sur la carte** : cochée par défaut, elle ne garde que les satellites dont la zone vue à plus de 10° touche la carte affichée, ou dont la trace la traverse.

Le bouton **?** ouvre l'aide sur l'espace. Quand un satellite de renseignement adverse passe ou va passer au-dessus du théâtre, une ligne d'alerte s'affiche sous les filtres : « N passage(s) de renseignement adverse imminent(s) ou en cours ».

La section **Contre-espace** vient ensuite ; elle est décrite à la section 14.6.3.

### 14.3.2 La frise des passages

La frise montre, pour chaque satellite affiché, ses passages au-dessus du théâtre avec une élévation d'au moins 10°, d'une heure en arrière à vingt-quatre heures devant :

- une ligne par satellite, avec son nom à gauche, à la couleur de son camp ;
- une barre par passage, pâle s'il est terminé ;
- un trait vertical pour l'instant présent, et les heures toutes les trois heures en bas.

Le pointeur posé sur une barre donne le satellite, les heures de début et de fin et l'élévation maximale. Un clic sur une ligne sélectionne le satellite et centre la carte sur lui.

### 14.3.3 La liste des satellites

La liste reprend les satellites affichés, triés par prochain passage. Ses colonnes :

| Colonne | Contenu |
|---|---|
| Satellite | le nom, à la couleur du camp ; un losange ◆ signale un satellite sans élément orbital public, inconnu de l'adversaire |
| Système | le système et, dessous, la catégorie (satellite optique, satellite radar, satellite d'écoute électronique, satellite d'alerte avancée…) |
| Camp | bleu ou rouge |
| Altitude | l'altitude actuelle |
| Prochain passage | « en permanence » pour un satellite toujours visible, « en cours jusqu'à HH:MM » pendant un passage, sinon l'heure du prochain passage et le temps qui reste |
| Élév. max. | l'élévation maximale de ce passage |

En bas, le lien **Éléments orbitaux du … · notes** déplie les notes sur l'origine des orbites. Quand le scénario a été chargé sans orbites téléchargées, il s'intitule **Orbites de référence STORM · notes** (section 14.1.1).

:::attention
Les heures de la fenêtre Espace, de la fiche d'un satellite et des produits de renseignement sont toujours données en temps universel (UTC), même si vous avez choisi l'heure locale dans les Options.
:::


:::conseil
Le menu **Passages sur** de l'onglet Satellites calcule les passages sur la zone d'un de vos objectifs au lieu du point de référence du théâtre : utile sur un grand théâtre, où un satellite peut passer sur un secteur sans passer sur un autre. Le bandeau d'alerte, l'alerte de passage du journal, l'arrêt automatique « Satellite adverse » et les sons suivent alors cette zone. Le choix est retenu, même après le chargement d'une sauvegarde ; une nouvelle partie repart du point de référence.
:::

## 14.4 Le renseignement spatial

### 14.4.1 L'onglet Renseignement

L'onglet **Renseignement** sert à demander des prises de vue et à suivre ce qui en sort. En haut :

- trois boutons de priorité, **Urgent**, **Prioritaire** et **Routine**. Le pointeur posé sur chacun donne son délai (« Produit N min après la prise de vue »). La priorité choisie est retenue pour la demande suivante ;
- le bouton **Désigner une zone sur la carte…**.

Si votre camp n'a aucun satellite d'imagerie, ces boutons sont remplacés par « Le camp n'a pas de satellite d'imagerie. ». Une ligne d'aide rappelle le geste de désignation et les limites de prise de vue.

![L'onglet Renseignement avant toute demande (capture en anglais : Urgent, Priority, Routine, Mark an area on the map…).](img/space-intel.webp)

### 14.4.2 Désigner une zone

Après **Désigner une zone sur la carte…**, le pointeur de la carte devient une croix et le message « Renseignement spatial : cliquez au centre de la zone et tirez pour son rayon (Échap pour annuler) » s'affiche. Cliquez au centre de la zone et tirez : une étiquette donne le rayon en cours (« Zone de prise de vue : rayon N km »). Un clic seul demande une zone de 5 km de rayon. **Échap** annule.

Au relâchement, le message « Demande de prise de vue n° N envoyée » confirme la demande, qui apparaît sur la carte en cercle de tirets (section 14.2.3) et dans la liste des demandes.

### 14.4.3 Suivre une demande

Le tableau **Demandes** a quatre colonnes : **N°**, **Zone** (latitude, longitude et rayon), **Priorité** et **État**. L'état passe par ces libellés :

| État affiché | Signification à l'écran |
|---|---|
| Prévue : *satellite* à HH:MM UTC | un satellite est choisi ; « (nuit, infrarouge) » s'ajoute pour une prise de vue de nuit |
| En attente d'un satellite libre | aucun satellite n'est encore choisi |
| Prise de vue faite ; produit n° N attendu à HH:MM UTC | le produit est en cours d'exploitation |
| Produit n° N reçu : cliquez pour l'ouvrir | le produit est disponible |
| Refusée : aucun satellite ne voit la zone sous 24 h | la demande n'aboutira pas |
| Abandonnée : pas servie en 24 h | la demande a expiré |
| Annulée | vous l'avez annulée |

Une seconde ligne, « N prise(s) de vue gâchée(s) par les nuages », s'ajoute quand des prises de vue ont échoué. Une demande en attente porte un bouton **Annuler**. Un clic sur une demande servie ouvre son produit.

Le tableau **Produits reçus** donne, pour chaque produit, son numéro, le satellite et le capteur (optique, radar, écoute électronique, radar de surveillance océanique, avec « infrarouge de nuit » le cas échéant), l'heure de prise de vue et l'heure de réception, et son contenu : « N repéré(s), N reconnu(s), N identifié(s) » pour une image, « N émetteur(s) » pour une écoute, « N navire(s) » pour la surveillance océanique, ou la raison d'un échec (« Nuages : rien vu », « Ébloui : rien vu », « Brouillé : rien reçu », « Pas de station : perdu »).

Les satellites d'écoute électronique et de surveillance océanique livrent leurs produits à chaque passage, sans demande. Le tableau n'en garde que les deux derniers de chaque sorte ; cochez **toutes les écoutes électroniques** pour les voir tous.

Le journal des engagements annonce l'arrivée des produits et les prises de vue perdues ; son filtre **Espace** les isole (chapitre 8).

### 14.4.4 La fenêtre Produit spatial

Un clic sur un produit, dans l'onglet ou sur la carte, ouvre la fenêtre **Produit spatial n° N**. Son en-tête donne le satellite et son système. Dessous, un compte rendu :

| Ligne | Contenu |
|---|---|
| Capteur | optique, radar, écoute électronique ou radar de surveillance océanique, et « infrarouge de nuit » le cas échéant |
| Prise de vue | l'heure de prise de vue (UTC), l'heure de réception et le numéro de la demande |
| Scène | le centre et le rayon couvert (et le rayon demandé), la portée d'écoute, ou la largeur de la bande pour la surveillance océanique |
| Résolution | la résolution au sol, l'élévation du satellite et la couverture nuageuse ; pour l'écoute et la surveillance océanique, la précision de localisation |
| Résultat | le décompte des objets, ou une phrase qui explique un échec |

Le bouton **Centrer la carte** cadre la carte sur la scène.

Pour une image optique ou radar, la fenêtre montre ensuite une **image composée** : STORM dessine la scène à partir des données de la carte (occupation du sol, relief, routes, bâtiments) et des objets du produit, floutée à la résolution de la prise de vue, en gris pour un radar, en tons de chaleur pour l'infrarouge de nuit. La case **Annotations** affiche ou masque les repères des objets. Si les données géographiques du théâtre manquent, la fenêtre l'indique (« Image indisponible (données de carte absentes) »).

Enfin, un tableau liste les objets : **Objet** (avec « en mouvement » s'il y a lieu), **Niveau** (repéré, reconnu, identifié), **Position** et **Erreur** en mètres.

Si la prise de vue est faite mais le produit pas encore reçu, la fenêtre l'annonce avec l'heure prévue, et rappelle le réglage **Délai des produits spatiaux** des Options.

:::conseil
Gardez la fenêtre Produit spatial ouverte à côté de la carte : elle suit le dernier produit choisi, et un clic sur un objet de la carte la met à jour.
:::

### 14.4.5 Les passages adverses

Deux aides signalent les satellites adverses :

- le journal des engagements note chaque passage d'un satellite adverse au-dessus du théâtre, avec ses heures et son élévation maximale ;
- l'arrêt automatique **Satellite adverse** arrête l'horloge peu avant un passage (« Satellite adverse … au-dessus du théâtre dans N min »). Il est réglé sur « non » par défaut ; activez-le dans **Temps › Arrêts automatiques…** ou dans les Options (sections 4.2 et 17.4.1).

Ce qu'un satellite adverse peut voir de vos unités, et comment lui échapper, relève du volume 2, sections 7.2 et 7.3.

## 14.5 Brouillage GNSS et leurrage

### 14.5.1 La couche Brouillage

**Affichage › Brouillage (GNSS et satellites)** allume la couche de la navigation par satellite. À l'allumage, un message rappelle sa légende. La couche dessine :

| Dessin | Ce qu'il montre |
|---|---|
| disque foncé | la zone de plein effet d'un brouilleur ou d'une zone de brouillage |
| disque clair autour | le rayon d'effet au sol |
| cercle en tirets | le rayon d'effet en vol, plus grand |
| bleu, rouge, violet | un brouilleur de votre camp, un brouilleur ennemi connu, une zone fixée par le scénario |
| contour violet en tirets | une zone de brouillage des liaisons satellite |
| cases orange | précision moyenne de la navigation de votre camp |
| cases rouges | précision mauvaise |
| anneau orange autour d'une unité | drone ou navire de votre camp sans position satellite |
| anneau rouge | position douteuse : un leurrage a été repéré |
| anneau violet | drone dont la liaison satellite est coupée |

![La couche Brouillage sur le scénario « Espace sur la Baltique » : fond de brouillage de Kaliningrad (plein effet foncé, rayon au sol clair, rayon en vol en tirets) et anneau orange autour d'un drone privé de position satellite. Capture en anglais, en mode Ares.](img/gnss.webp)

Si le scénario n'a aucune source de brouillage, la légende de la carte l'indique : « Brouillage GNSS : aucune source de brouillage dans ce scénario. »

### 14.5.2 Sur la fiche et au journal

Une unité concernée par la navigation par satellite porte une ligne **GNSS** dans sa fiche. Elle affiche l'un de ces états : « bon », « moyen (précision réduite) », « perdu : navigation inertielle », « position douteuse (leurrage repéré) » ou « brouillé ». En mode Ares, une unité trompée sans le savoir apparaît « leurré (non repéré) ».

Le journal des engagements note les changements :

- « *unité* : plus de position satellite, navigation inertielle » ;
- « *unité* : position satellite retrouvée » ;
- « *unité* : position douteuse (leurrage GNSS repéré), navigation inertielle ».

Les brouilleurs de votre camp s'allument et s'éteignent depuis la ligne **Brouillage** de leur fiche (sections 6.7 et 13.2). Leur effet sur les armes, les drones et les navires est décrit au volume 2, section 8.3.

## 14.6 Communications, alerte avancée, contre-espace

### 14.6.1 Les communications par satellite

Un drone piloté par satellite porte une ligne **Liaison satellite** dans sa fiche : « établie », « coupée (hors couverture ou brouillée) » ou « coupée, retour ». Le journal note la coupure, le retour du drone après deux minutes sans liaison, le rétablissement, ou l'abandon de la mission après une deuxième coupure. Sur la couche Brouillage, un anneau violet entoure le drone coupé. Le chapitre 13 (section 13.5) montre ces liaisons du côté des réseaux.

### 14.6.2 L'alerte avancée

Quand les satellites d'alerte avancée de votre camp détectent un tir de missile balistique ennemi :

- le journal l'annonce : « Alerte avancée : tir de missile balistique (…) détecté par satellite ; point de lancement estimé à N km près, contact N » ;
- un nouveau contact marque le point de lancement estimé ;
- l'arrêt automatique **Tir balistique détecté** arrête l'horloge ; le bouton **Aller à** de l'encart d'arrêt centre la carte sur le point de lancement. Cet arrêt se règle dans le menu **Temps › Arrêts automatiques…** (section 4.2).

### 14.6.3 Le contre-espace

La section **Contre-espace** de l'onglet Satellites rassemble les armes spatiales de votre camp :

- **Armes spatiales :** trois boutons, **Interdites**, **Réversibles** et **Tout**, fixent la règle d'engagement de votre camp pour ces armes. Le pointeur posé sur le libellé rappelle ce que couvre chaque niveau ;
- pour chaque lanceur antisatellite, une ligne donne son nom et son nombre de missiles, une liste des satellites ennemis (avec leur altitude) et un bouton **Viser**. Le lanceur tire de lui-même au prochain passage à portée du satellite choisi, à condition que la règle soit sur **Tout** ;
- chaque ordre de tir s'affiche ensuite avec son état : « en attente du prochain passage à portée » (avec un bouton **Annuler**), « missile en vol, interception à HH:MM », « satellite détruit », « manqué », « annulé » ou « impossible (lanceur perdu ou satellite déjà détruit) » ;
- une ligne « Satellites détruits : … » récapitule les pertes.

Le journal note les tirs, les destructions et les échecs, ainsi que les satellites éblouis ou brouillés pendant leur passage. Côté renseignement, une prise de vue perdue de cette façon s'affiche « Ébloui : rien vu » ou « Brouillé : rien reçu » (section 14.4.3).

Les effets de ces armes et les conditions de leur emploi sont décrits au volume 2, section 7.5.
