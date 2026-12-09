# Espace et satellites

Les satellites existent dans STORM : on voit passer ceux de son camp et, s'ils sont publics, ceux de l'adversaire. On peut **observer** les orbites et les passages, recevoir des alertes et **demander des prises de vue** à ses satellites d'imagerie. Plus bas : la navigation par satellite et son brouillage, les communications par satellite, l'alerte avancée des tirs balistiques, le contre-espace et ce que fait l'IA.

Le scénario intégré **« Espace sur la Baltique »** réunit tout cela autour de Kaliningrad : passages et discrétion de la colonne rouge, nuages, brouillage GNSS, tir d'Iskander, antisatellite, laser et drone coupé par brouillage.

## Activer l'espace

- **Options › Options… › Réalisme › Espace (satellites)** : activé par défaut. Le réglage s'applique à la **prochaine** simulation. Désactivé, STORM ne calcule rien de spatial.
- Les orbites viennent des éléments publics de CelesTrak, que vous téléchargez au premier lancement ou dans Options › Espace (« Mettre à jour les orbites », pas plus d'une fois toutes les deux heures) ; sans eux, tous les satellites volent sur leur orbite de référence, hors connexion. Les satellites militaires sans éléments publiés (CSO, SARah, CERES, KH-11, une partie des SAR-Lupe) volent toujours sur une orbite de référence. Une sauvegarde garde ses orbites.

## Sur la carte

- **Affichage › Espace (satellites)** allume la couche. La carte passe alors en **globe** : dézoomez pour voir la Terre entière et les orbites. Les noms des pays et des villes y sont estompés pour laisser lire les satellites. Éteinte, la carte redevient plate, limitée au théâtre.
- Chaque satellite est un point à la couleur de son camp (gris : sans camp). Plein : il est au-dessus du théâtre en ce moment.
- Les **traces au sol** (pointillés) montrent les 10 dernières minutes et la révolution à venir.
- **Clic sur un satellite** : sa fiche s'ouvre dans la fenêtre « Fiche d'unité », et la carte montre
  - en gris, la **zone qu'il voit** à plus de 10° au-dessus de l'horizon ;
  - en jaune, la **bande qu'il couvre** pendant les 10 prochaines minutes, quand sa fauchée est connue.

## La fenêtre Espace

Menu **Fenêtres › Espace (satellites)**.

La fenêtre a deux onglets : **Satellites** (ci-dessous) et **Renseignement** (section suivante).

- **Familles** : Renseignement (optique, radar, écoute), Alerte avancée, Navigation, Télécoms. Par défaut, renseignement et alerte seulement ; le choix vaut aussi pour la carte.
- **Camp** : tous, bleu ou rouge.
- **Seulement sur la carte** (coché par défaut) : ne garder que les satellites qui voient la partie de la Terre affichée sur la carte, ou dont la trace la traverse. Décochez pour tout voir.
- **Frise** : une ligne par satellite, une barre par passage au-dessus du théâtre (plus de 10° d'élévation), d'une heure en arrière à 24 h devant ; le trait blanc est l'heure actuelle. Survolez une barre pour ses heures.
- **Liste** : système, camp, altitude, prochain passage. « en permanence » : un satellite géostationnaire toujours visible. ◆ : satellite sans élément public, inconnu de l'adversaire.
- Un clic sur une ligne sélectionne le satellite, ouvre sa fiche et centre la carte dessus.

## Le renseignement spatial

Onglet **Renseignement** de la fenêtre Espace.

1. Choisissez la **priorité** : *Urgent* (produit 15 min après la prise de vue), *Prioritaire* (1 h) ou *Routine* (4 h). Les demandes urgentes passent avant les autres quand les satellites sont pris. Avec **Options › Réalisme › Délai des produits spatiaux : aucun**, le produit arrive dès la prise de vue, quelle que soit la priorité (réglage pris à la prochaine simulation).
2. **Désigner une zone sur la carte…** : cliquez au centre de la zone et tirez pour son rayon (un clic seul : 5 km, de 0,5 à 50 km). Échap annule.
3. STORM choisit le premier satellite de votre camp qui passera assez haut au-dessus de la zone (45° pour l'optique, 35° pour le radar) et qui a encore une vue libre sur ce passage (**3 vues optiques ou 2 vues radar par satellite et par passage**). La demande affiche le satellite et l'heure prévus. Aucun satellite sous 24 h : la demande est refusée.

Ce que voit le satellite :

- **Optique** : de jour. **La nuit, seuls les satellites à voie infrarouge** (CSO, KH-11) prennent la vue, avec une résolution plus grossière (2,2 m pour CSO au lieu de 0,35 m). **Les nuages** (plus de la moitié du ciel couvert) gâchent toute vue optique : le journal le signale et la demande repart au passage suivant. Un laser ou un brouilleur adverse peut aussi faire perdre une prise de vue (voir « Contre-espace ») : le produit indique alors **Ébloui** ou **Brouillé** ; **Pas de station** si le camp n'a plus de station sol pour recevoir les images.
- **Radar** : de jour comme de nuit, à travers les nuages ; un véhicule en mouvement n'y est que repéré.
- La scène couvre au plus la fauchée du satellite : une zone demandée plus grande n'est vue qu'en son centre.
- Un objet est **repéré**, **reconnu** (char, camion, navire…) ou **identifié** (son type exact) selon la résolution ; sous les arbres, l'optique le rate le plus souvent. Sa position est donnée avec une erreur de quelques mètres à quelques dizaines de mètres.

Le produit arrive après son délai :

- le journal l'annonce (filtre « Espace ») ;
- sur la carte, la scène est un cercle jaune et les objets des points (cyan repéré, orange reconnu, rouge identifié) ; les demandes en attente sont des cercles en pointillés ;
- un clic sur un objet, ou sur la ligne du produit, ouvre la fenêtre **Produit spatial** : le compte rendu, la liste des objets et une **image composée** de la scène, floutée à la résolution de la prise de vue (grise et granuleuse pour un radar, objets « chauds » en blanc pour l'infrarouge de nuit). Zoomez dans l'image pour voir les objets. L'image suit la **saison** et la **neige** au moment de la prise de vue (champs labourés en automne, nus en hiver, sol blanc par temps de neige) et reprend l'occupation du sol WorldCover installée avec les données du théâtre.

Les **satellites d'écoute électronique** (CERES, Lotos-S1) n'ont pas besoin de demande : à chaque passage, ils entendent les **radars, brouilleurs, radios et liaisons de données en émission** des autres camps, selon un bilan de liaison (puissance, antenne et fréquence de l'émetteur, distance au satellite ; un radar n'envoie vers un satellite haut dans le ciel que ses lobes secondaires). Un radar est reconnu par son signal (le genre de plateforme qui le porte s'affiche), une radio seulement repérée. La position est donnée à 1 à 10 km près selon la force du signal ; produit au bout d'une heure. **Couper ses radars et passer en silence radio avant leur passage, c'est leur échapper.**

Le **satellite de surveillance océanique** russe Pion-NKS écoute de la même façon et cherche en plus les **navires au radar**, de jour comme de nuit et par tout temps, dans une bande de 500 km le long de sa trace : plus le navire est gros, plus il est sûrement repéré ; position à 1 km près. Il ne fait un produit que s'il a trouvé des navires.

Les produits ne sont pas des contacts tactiques : ils restent sur la carte comme une photo à un instant donné, qui vieillit.

## Les alertes

- Le **journal des engagements** annonce chaque passage d'un satellite de renseignement adverse **10 minutes avant** (filtre « Espace »).
- **Temps › Arrêts automatiques › Satellite adverse** met la simulation en pause à chaque alerte. Désactivé par défaut : il y en a plusieurs dizaines par jour.

## Ce que sait chaque camp

- Le catalogue public est connu des deux camps : l'adversaire prévoit les passages de vos satellites publics, comme vous les siens.
- Un satellite sans élément public n'est connu que de son camp. L'IA adverse ne le voit pas non plus.
- En **mode Ares**, on voit tout, des deux côtés.

## Navigation par satellite et brouillage (GNSS)

STORM traite le brouillage GNSS comme une **approximation simplifiée**, pas comme une simulation radioélectrique.

- **Qualité de fond** : chaque camp utilise ses propres constellations (GPS et Galileo pour le camp bleu, GLONASS pour le camp rouge dans les scénarios baltes). Selon le nombre de satellites vus, la qualité est **bonne**, **moyenne** (précision réduite) ou **mauvaise** (pas de position : navigation inertielle). Elle est recalculée chaque minute.
- **Brouilleurs** (R-330Zh, Pole-21) : le bouton **Brouillage** de la fiche d'unité les allume. Effet plein jusqu'au tiers du rayon, puis décroissant jusqu'au rayon maximal ; le rayon est plus grand contre les récepteurs en vol (aéronefs, munitions) que contre ceux au sol. **Un brouilleur gêne tous les camps**, le sien compris. Un brouilleur allumé émet : l'écoute électronique adverse, au sol et depuis l'espace, peut le repérer.
- **Zones du scénario** : le brouillage de fond de Kaliningrad (option du scénario, sans leurrage) et des zones dessinées par l'auteur du scénario.
- **Armes guidées par satellite** (JDAM, GMLRS, Excalibur…) : sous brouillage, ou sans position, leur précision glisse vers celle de leur centrale inertielle, d'autant plus que le vol est long (30 m pour 100 s de vol). Les armes qui ont un recalage sur le terrain résistent mieux.
- **Drones et navires** : sans position satellite, ils continuent en navigation inertielle et dérivent (1 % de la distance parcourue) ; ils reprennent leur route d'eux-mêmes au retour du signal. Le journal l'annonce (filtre « Espace »).
- **Leurrage** (Pole-21) : un drone ou un navire leurré est entraîné hors de sa route sans le savoir. Son équipage ou son opérateur finit par s'en apercevoir (environ une chance sur cinq par minute, une sur deux pour un navire) : le journal annonce alors une **position douteuse** et l'unité passe en navigation inertielle. Une arme leurrée vise un faux point, à une distance tirée au hasard.

**Sur la carte**, la couche **Affichage › Brouillage (GNSS et satellites)** montre :
- les zones de brouillage connues : plein effet (foncé), rayon au sol (clair), rayon en vol (tirets) ; bleu pour vos brouilleurs, rouge pour les brouilleurs ennemis repérés, violet pour les zones du scénario ;
- les cases de qualité dégradée de votre camp (orange : moyenne, rouge : mauvaise) ;
- un anneau orange autour de vos drones et navires sans position satellite, rouge en cas de position douteuse.

La fiche d'unité indique l'état **GNSS** des drones, des navires et des unités sous brouillage.

**L'IA** ne connaît que ce que vous verriez à sa place : les zones du scénario, ses propres brouilleurs et les brouilleurs ennemis qu'elle a repérés. Elle :
- allume ses brouilleurs quand un contact ennemi approche, et les éteint dès qu'il s'éloigne ;
- les laisse éteints tant que ses propres drones volent ou que ses frappes se déroulent à portée, sauf menace aérienne ;
- n'envoie pas de drone en mission au-dessus d'une zone brouillée connue (un avion piloté le remplace, ou la mission attend) ;
- ajoute un avion à une frappe dans la zone de plein effet d'un brouillage, si ses avions emportent des armes guidées par satellite (elles y sont moins précises).

**Éditeur de scénario** : onglet Général, section « Espace et brouillage GNSS » (espace selon les Options, activé ou désactivé ; brouillage de fond de Kaliningrad). Les zones dessinées se saisissent dans le fichier (bloc `[[space.gnss_zone]]`). Les scénarios intégrés « Tempête sur la Baltique » et « Espace sur la Baltique » utilisent le fond de Kaliningrad.

## Communications par satellite

- **Satellites de télécommunications** : WGS, Skynet 5, Sicral 2 et Syracuse 4 pour le camp bleu ; Blagovest et Meridian pour le camp rouge. Les alliés mettent leurs satellites en commun.
- **Terminal satellite militaire** (grands navires, postes de commandement, drones MALE) : il relie son unité au réseau du camp seulement si un satellite de télécommunications de son camp est à plus de 10° au-dessus de l'horizon. Hors couverture, l'unité garde ses autres moyens (radio). Au-dessus de la Baltique, la couverture est permanente ; elle manque près du pôle pour les satellites géostationnaires.
- Un camp sans satellite de télécommunications dans le scénario garde une couverture permanente.
- **Starlink** (option du scénario) : désactivée, tous les terminaux Starlink fonctionnent comme avant ; activée, seuls ceux du camp bleu fonctionnent, partout. Un drone rouge privé de Starlink repasse sur la liaison radio de son opérateur.

### Brouillage des communications par satellite

- **Brouilleurs** : certaines plateformes de la base en portent un (Tirada-2S russe, portée 25 km). Bouton **Brouillage** de la fiche d'unité pour l'allumer ou l'éteindre (une ligne par brouilleur si l'unité en porte plusieurs). Allumé, il émet : les satellites d'écoute peuvent le repérer. Le scénario peut aussi poser des **zones** de brouillage satellitaire.
- Jusqu'aux deux tiers de la portée d'un brouilleur ou d'une zone (là où son intensité atteint 0,5), les **terminaux satellites militaires** et, avec l'option Starlink, les **terminaux Starlink** perdent leur liaison.
- Si la règle « armes spatiales » de son camp autorise les armes réversibles, chaque brouilleur d'unité neutralise en plus **un satellite** : le satellite de télécommunications militaire adverse le plus haut dans son ciel. Les terminaux qui n'ont plus d'autre satellite de leur camp en vue perdent la liaison, même loin du brouilleur.
- **Drones guidés par satellite** (MQ-9, Magura…) : liaison coupée **plus de 2 minutes**, le drone quitte sa mission et rentre à sa base, ou à son point de départ s'il n'en a pas. La liaison revenue **depuis 2 minutes**, il reprend sa mission. Coupé une **deuxième fois**, il abandonne et continue de rentrer. Le journal l'annonce (filtre « Espace »).
- **Carte** : la couche **Affichage › Brouillage (GNSS et satellites)** montre aussi les zones de brouillage satellitaire (contour violet) et un anneau violet autour de vos drones sans liaison satellite. La fiche d'unité indique l'état de la **liaison satellite**.
- **L'IA** allume son brouilleur satellitaire quand un contact ennemi approche (1,5 fois la portée), le laisse éteint tant que ses propres drones guidés par satellite sont à portée (sauf menace aérienne) et n'envoie pas en mission un drone privé de liaison.
- **Éditeur** : onglet Général, choix de l'option Starlink. Les zones se saisissent dans le fichier (bloc `[[space.satcom_zone]]` : `name`, `center = [lat, lon]`, `radius_km`).

## Alerte avancée des tirs balistiques

- **Satellites d'alerte** : SBIRS (camp bleu, géostationnaires) et EKS Kupol (camp rouge, orbites Tundra). Ils ne voient que les **missiles balistiques** (Iskander, ATACMS…) : ni les roquettes, ni l'artillerie, ni les missiles sol-air.
- **Détection** : 30 s après le départ du missile, chaque camp qui a un satellite d'alerte à plus de 10° au-dessus du point de lancement est prévenu. La couverture est réelle, avec ses trous éventuels (au-dessus de la Baltique, les deux camps sont couverts en permanence).
- **Préavis à la défense antimissile** : le missile devient une piste du camp jusqu'à son impact. Un Patriot, un SAMP/T ou un S-400 peut tirer avant que son propre radar le voie, même radar éteint pour les missiles à autodirecteur. Contre un missile balistique, la défense tire dans les **40 % de la portée** de son intercepteur (un tir trop lointain manque).
- **Point de lancement** : localisé à **2 km près** environ ; il devient un contact terrestre de votre camp, que vous pouvez frapper (ordre d'attaque : contre-batterie). Le journal l'annonce (filtre « Espace »).
- **Temps › Arrêts automatiques › Tir balistique détecté** met la simulation en pause à chaque alerte (activé par défaut).
- **L'IA** répond à une alerte par une contre-batterie : l'unité terrestre la plus proche qui peut atteindre le point de lancement (artillerie, roquettes, missiles) reçoit l'ordre de le frapper, si elle est joignable par le réseau.

## Contre-espace

- **Règle d'engagement « armes spatiales »** (panneau Espace, section Contre-espace ; dans le scénario : `[space]` puis `roe = { red = "tout" }`) : **interdites** (par défaut), **réversibles seulement** (laser d'éblouissement, brouillage des satellites d'observation), **tout** (missile antisatellite en plus).
- **Missile antisatellite** (Nudol, camp rouge seulement) : choisissez le satellite et cliquez **Viser**. Le lanceur tire de lui-même au prochain passage à portée (satellite sous 480 km d'altitude et à plus de 10° au-dessus du lanceur à l'arrivée du missile, 5 min après le tir). Touché (8 chances sur 10), le satellite est **détruit** pour les deux camps : plus de passages, plus d'images, plus de couverture. Un missile par lanceur. Les débris ne sont pas simulés.
- **Laser d'éblouissement** (Peresvet), éteint au début de la simulation : un satellite optique (200 à 1 100 km d'altitude) qui prend une image à moins de **90 km** du laser ne rapporte rien ; ce passage est perdu, la demande est replanifiée. Le bouton **Brouillage** de la fiche l'allume ou l'éteint ; l'IA l'allume pour les passages adverses qu'elle connaît si sa règle le permet.
- **Brouillage des satellites d'observation** : un brouilleur de communications par satellite allumé (Tirada-2S) dans la scène d'une prise de vue (rayon de la scène plus sa portée) fait perdre ce passage, radar comme optique.
- **Stations sol** (installation « Station sol de satellites » placée par le scénario) : si une partie des stations d'un camp est détruite ou hors service, ses produits (images, écoute, surveillance océanique) arrivent **2 h** plus tard ; si toutes le sont, il n'en reçoit plus. Un camp sans station dans le scénario n'est pas concerné.
- Le journal (filtre « Espace ») annonce les tirs, les satellites détruits et les prises de vue perdues.

## L'IA et l'espace

- **Discrétion** : pendant le passage d'un satellite d'observation ou d'écoute adverse qu'elle connaît, l'IA arrête ses unités terrestres sans mission ni contact et coupe leurs radars et leur radio, puis leur rend leur route et leurs émissions. En difficulté Expert à chaque passage, Vétéran un passage sur deux, Recrue jamais.
- **Prises de vue** : l'IA demande des images de ses objectifs au début, puis des groupes ennemis qu'elle n'a pas revus depuis environ 6 h (4 demandes en attente au plus). Elle lit les produits comme le joueur.
- **Brouilleurs** : elle allume ses brouilleurs GNSS et de communications par satellite face à une menace, et les éteint pour ses propres drones.
- **Frappe en zone brouillée** : elle ajoute un avion à une frappe dans une zone de plein brouillage GNSS seulement si ses avions emportent des armes guidées par satellite.
- **Antisatellite** : seulement en difficulté Expert et si le scénario autorise « tout » pour son camp ; elle vise le satellite d'observation adverse qui passe le plus souvent au-dessus du théâtre.
