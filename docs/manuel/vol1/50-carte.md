# 5. La carte

La carte occupe tout l'écran sous le bandeau du temps. Elle montre le théâtre, vos unités, les contacts que votre camp a détectés et, à la demande, des couches d'information : nuit, météo, occupation du sol, réseaux, satellites, missions. Ce chapitre explique comment s'y déplacer, comment lire ce qu'elle affiche et comment régler ce qu'elle montre. Le menu **Affichage**, présenté au chapitre 3 (section 3.2.3), regroupe presque toutes ces commandes.

Ce que la météo et le relief changent pour les capteurs et le mouvement des unités n'est pas traité ici. Le volume 2 l'explique domaine par domaine (chapitres 4 et 5 notamment).

## 5.1 Se déplacer

### 5.1.1 À la souris

- **Glisser** sur une partie vide de la carte la déplace.
- **La molette** rapproche ou éloigne la carte autour du pointeur.
- **Ctrl + glisser** fait tourner la carte et l'incline.

En haut à droite, trois boutons complètent la souris : **+** et **−** pour le zoom, et une boussole. La boussole indique où se trouve le nord quand la carte a tourné ; un clic sur elle remet le nord en haut et la carte à plat. En bas à droite, une échelle graphique donne la distance représentée.

Glisser en maintenant **Maj** ne déplace pas la carte : cela trace un rectangle de sélection de vos unités (chapitre 6).

### 5.1.2 Au clavier

| Touche | Effet |
|---|---|
| Page préc. / Page suiv. | zoom avant / zoom arrière |
| Début / Fin | sélectionne votre unité suivante / précédente et centre la carte sur elle |
| T | la carte suit l'unité sélectionnée |
| Pavé numérique 1 à 9 | revient à une vue retenue |
| Ctrl + pavé numérique 1 à 9 | retient la vue actuelle sous ce chiffre |

**Suivre une unité.** Avec **T** (ou **Affichage › Suivre l'unité sélectionnée**), la carte se recentre en permanence sur la sélection ; si vous avez sélectionné plusieurs unités, elle suit leur position moyenne. Un message le confirme dans le bandeau. Le suivi s'arrête si vous appuyez de nouveau sur **T**, si vous faites glisser la carte, ou si l'unité suivie disparaît.

**Les vues retenues.** Une vue mémorise le centre de la carte, le zoom, l'orientation et l'inclinaison. **Ctrl** et un chiffre du pavé numérique la retiennent ; le chiffre seul y ramène la carte en un court mouvement. Les touches fonctionnent que le verrouillage numérique soit actif ou non, et même quand une autre fenêtre de STORM a le clavier. Les vues sont conservées d'une session à l'autre. Si aucune vue n'est retenue sous un chiffre, un message vous l'indique. **Affichage › Vol vers une vue mémorisée** règle la durée de ce mouvement : **Rapide (0,6 s)**, par défaut, ou **Cinématique (6 s)**, **(10 s)** ou **(15 s)**, un vol lent et adouci, pratique pour filmer. Le choix est conservé.

:::conseil
Retenez dès le début d'une simulation deux ou trois vues : l'ensemble du théâtre, votre zone principale, la zone ennemie. Le passage de l'une à l'autre devient instantané.
:::

### 5.1.3 Centrer la carte depuis une fenêtre

Plusieurs fenêtres centrent la carte pour vous : un double clic dans l'ordre de bataille (section 5.9), un clic sur une ligne de la fenêtre Contacts (chapitre 7) ou du journal des engagements (chapitre 8), le bouton **Aller à** d'un encart d'arrêt automatique (chapitre 4).

### 5.1.4 Interroger un point de la carte

Un **clic droit sur un point vide** de la carte ouvre une bulle d'information sur ce point :

- **à terre**, la bulle « Terrain » donne les coordonnées, l'altitude, la hauteur des arbres ou des toits s'il y en a, la nature du sol et l'obstacle qu'il oppose à la vue, la pente et sa direction, et la vitesse tout-terrain des chenillés et des véhicules à roues, en pourcentage de leur vitesse sur route ;
- **en mer**, la bulle « Célérité du son » trace le profil de la vitesse du son selon la profondeur pour le mois de la simulation, avec la valeur en surface, la température, la profondeur du fond, le minimum et la thermocline s'il y en a une.

Un clic droit sur une unité ou sur un contact ouvre, lui, le menu des ordres (chapitre 6). Ce que ces valeurs changent pour le sonar ou pour la progression au sol est expliqué dans le volume 2.

### 5.1.5 Rechercher un lieu, une unité ou des coordonnées

La case **Rechercher** en haut à droite de la carte (**Ctrl+F**, ou **Affichage › Rechercher sur la carte**) trouve trois sortes de choses. Un **lieu** des cartes installées : ville, village, région, pays, aérodrome, base navale ou port, avec ses noms d'OpenStreetMap (nom local, et nom français ou anglais quand il existe). Une **unité** ou une **base** du scénario que vous voyez, par son nom ou son numéro de coque (« F219 »). Des **coordonnées** : « 54.04 19.03 », « 54,04 19,03 », « 54.04N 19.03E », « 54°02'N 19°02'E », « 54 02 30 N 019 02 30 E » ; S et W (ou O) donnent le sud et l'ouest, un signe moins aussi. Les majuscules et les accents ne comptent pas (« gdansk » trouve Gdańsk), et une faute de frappe est pardonnée à partir de quatre lettres (« Malbrok » trouve Malbork). La liste propose jusqu'à huit résultats, les plus proches de ce que vous avez tapé d'abord, puis les unités et bases du scénario, puis les lieux les plus peuplés ; chaque ligne indique la nature du résultat et son pays. Les **flèches** choisissent, **Entrée** ou un clic y va : la carte s'y centre et un repère jaune avec le nom marque le point (une unité trouvée est aussi sélectionnée). **Échap** efface le repère, qui disparaît aussi à la recherche suivante.

Les noms de lieux viennent uniquement des packs de cartes installés (Options › Données géographiques), sans connexion : la première recherche après l'installation d'un pack prépare leur index (quelques secondes à une minute selon le pack, la case l'indique), qui est ensuite gardé dans le dossier des données géographiques. Hors des zones couvertes par un pack détaillé, seuls les lieux de la carte d'ensemble de l'Europe (villes principales) sont trouvés ; sans aucun pack, la case ne cherche que les unités, les bases et les coordonnées.

## 5.2 Thèmes de carte et d'interface

STORM distingue deux réglages d'apparence :

- **Affichage › Thème de l'interface** règle les couleurs des menus, des bandeaux et de toutes les fenêtres : **Graphite nuit** ou **Graphite jour**. **Ctrl+↑** et **Ctrl+↓** passent d'un thème à l'autre.
- **Affichage › Thème de la carte** règle le fond de carte : **Standard**, **Militaire moderne**, **Militaire futuriste**, **Jour (clair)**, **Graphite nuit** et **Graphite jour**. **Ctrl+→** et **Ctrl+←** les font défiler.

Les deux réglages sont indépendants : vous pouvez garder une interface sombre sur une carte claire. Le thème de carte change les couleurs de la terre, de l'eau, du relief et des noms de lieux, la couleur des symboles et celle des couches météo. Les thèmes Graphite emploient des couleurs plus sourdes. Tous les thèmes sauf Standard tracent un quadrillage de latitude et de longitude, avec ses valeurs à partir d'un zoom moyen : tous les degrés pour Militaire moderne et Jour (clair), tous les demi-degrés pour Militaire futuriste et les deux Graphite.

À la première installation, la carte et l'interface sont en Graphite nuit. Vos choix sont ensuite conservés d'une session à l'autre.

## 5.3 Symboles

### 5.3.1 NTDS ou APP-6

**Affichage › Symboles** propose deux symbologies :

- **NTDS**, des symboles sobres hérités des systèmes de combat navals : un petit signe par unité et, pour une unité qui se déplace, un **trait de vitesse** orienté dans le sens de sa marche ;
- **APP-6**, la symbologie de l'OTAN : un cadre dont la forme dit le milieu (air, surface, sous-marin, terre) et l'affiliation, et une icône qui précise la catégorie.

Le choix est conservé d'une session à l'autre.

![Symboles NTDS : les navires du joueur en cercles bleus, avec leur trait de vitesse, et des contacts aériens hostiles ; en haut, un encart d'arrêt automatique](img/combat.webp)

![La même situation en APP-6, noms affichés : Visby, Sachsen et Iver Huitfeldt, et les contacts C2 et C5](img/combat-app6.webp)

### 5.3.2 Couleurs de camp

Quel que soit le symbole, sa couleur donne l'affiliation : **ami** pour vos unités, **hostile** pour un contact ennemi, **inconnu** pour un contact dont l'appartenance n'est pas établie. Les teintes exactes suivent le thème de carte ; la légende (section 5.8) rappelle toujours les trois. Une unité sélectionnée est entourée d'un anneau ; une formation terrestre qui a subi des pertes porte un anneau fin dans la couleur de ce qui lui reste.

Comment un contact passe de « détecté » à « classé » puis « identifié », et ce que montrent son étiquette, son cercle d'incertitude ou sa ligne de relèvement, est décrit au chapitre 7.

### 5.3.3 Noms

Les noms des unités apparaissent sous leur symbole quand la carte est assez rapprochée ; les noms des formations terrestres apparaissent plus tôt. La touche **\*** (ou **Affichage › Afficher / masquer les noms**) les masque ou les rétablit tous, unités, formations et contacts.

### 5.3.4 Munitions, dégâts et épaves

Les munitions en vol sont dessinées comme un petit point suivi d'une traînée courte, dans la couleur de leur camp. Vous voyez vos propres munitions et celles que vos capteurs suivent. Survoler un point affiche ce que vous savez de la munition. Quand le tireur est sélectionné ou la munition survolée, un trait pointillé très fin peut relier la munition à son tireur ; l'option **Trait munition – tireur** (Options, chapitre 17) le règle.

Une de vos unités touchée porte sous son symbole une **barre d'état**, verte, jaune, orange ou rouge selon ce qui lui reste, et de petits pictogrammes pour les capacités perdues (radar, armes, mobilité, incendie, hors service). Une unité détruite laisse une **épave** barrée qui s'estompe en deux minutes. Sous un contact que vos tirs ont frappé, une évaluation des coups s'affiche. Ces marques sont décrites au chapitre 8 ; le fonctionnement des dégâts relève du volume 2.

### 5.3.5 Les piles d'unités

Quand plusieurs unités d'un même camp se recouvrent à l'écran (moins d'une quinzaine de pixels entre leurs symboles), la carte les réunit en une **pile** : un seul symbole porte le nom de la pile, et une marque donne le nombre d'unités.

- En **NTDS**, deux symboles au plus sont dessinés en décalé derrière le premier, et la marque s'écrit « ×3 ». En **APP-6**, rien n'est décalé : un disque compteur porte le nombre.
- Le symbole du dessus est une unité sélectionnée de la pile s'il y en a une, sinon celle de plus petit numéro. Quand une partie seulement de la pile est sélectionnée, la marque l'indique : « 2/5 ».
- Le nom de la pile est celui de leur mission commune suivi de la racine commune de leurs noms (« CAP-2 · Jastrząb »), sinon cette racine seule, sinon « 5 unités ».
- Le vecteur vitesse de la pile suit le cap moyen de ses unités en mouvement, à leur vitesse moyenne ; une pile à l'arrêt n'en a pas.

Un clic sur une pile de vos unités les sélectionne toutes ; un second clic ne sélectionne que celle du dessus. **Ctrl** + clic ajoute ou retire toute la pile. Zoomez pour séparer les symboles.

## 5.4 Les couches

Le menu **Affichage** allume ou éteint chaque couche ; la case est cochée quand la couche est affichée. Chaque choix est conservé d'une session à l'autre.

| Couche | Ce qu'elle montre | Détails |
|---|---|---|
| Nuit et crépuscules | une ombre sur la partie du théâtre où il fait nuit, plus légère dans les crépuscules | affichée par défaut |
| Météo | les précipitations, les nuages, le vent et les fronts | section 5.6 ; affichée par défaut |
| Occupation du sol | la couverture du sol en couleurs : forêts, cultures, zones bâties, eau… | sans effet si les données du théâtre ne la contiennent pas |
| Réseaux de communication | les liaisons de votre camp et leur qualité | chapitre 13 |
| Brouillage (GNSS et satellites) | les zones de brouillage connues et la précision de navigation dégradée | chapitre 14 |
| Espace (satellites) | les satellites et leurs traces au sol ; la carte passe en globe | chapitre 14 |
| Territoires | les territoires contrôlés par chaque pays | chapitre 15 |
| Missions | les zones des missions de l'adversaire, en mode Ares ; les zones de vos propres missions sont dessinées en permanence | chapitre 9 |
| Zones d'engagement | les zones d'engagement de votre camp, en tirets, vert pour Libres, ambre pour Restreintes, rouge pour Tenues, avec leur nom et leur règle | section 9.4 ; affichée par défaut |
| Portées de l'unité sélectionnée | les cercles de portée de ses capteurs et de ses armes | ci-dessous |

### 5.4.1 La ligne d'environnement

En haut à gauche de la carte, une ligne résume en permanence les conditions **au centre de la carte** : hauteur du soleil et moment de la journée (jour, crépuscule civil, nautique ou astronomique, nuit), lune (pourcentage éclairé et hauteur, ou « lune couchée »), vent, visibilité, précipitations éventuelles et température. Elle se met à jour quand vous déplacez la carte et quand le temps avance.

### 5.4.2 Les cercles de portée

Avec **Portées de l'unité sélectionnée** cochée, sélectionner une unité trace autour d'elle un cercle par capteur et par arme, chacun avec son étiquette. Un encadré en bas à droite de la carte récapitule les cercles affichés. L'option **Portées affichées** (Options, chapitre 17) choisit les armes, les capteurs, ou les deux.

![Les portées du Sachsen sélectionné : cercles et étiquettes sur la carte, récapitulatif dans l'encadré en bas à droite](img/ranges.webp)

Ces cercles sont une aide à la lecture de la carte. Ce qu'ils représentent exactement, et pourquoi une arme peut tirer moins loin que son cercle, est expliqué dans le volume 2, chapitre 6.

### 5.4.3 Couches et données géographiques

Deux éléments dépendent des données géographiques installées pour le théâtre (chapitre 1) : l'**occupation du sol** et le **relief en 3D**. Si ces données manquent, les commandes correspondantes restent sans effet ; la fenêtre **Options › Données géographiques…** permet d'installer ce qui manque (chapitre 1).

## 5.5 Le relief en 3D et les avions en altitude

**Affichage › Relief en 3D** incline la carte et montre le relief en volume, avec une exagération verticale qui rend les vallées et les crêtes lisibles. **Affichage › Exagération du relief** la choisit, de **×1** à **×5** (**×2** par défaut) ; le choix est conservé. Un second choix de la même commande remet la carte à plat et le nord en haut. Une fois en 3D, **Ctrl + glisser** change l'inclinaison et l'orientation, comme sur la carte plate.

**Affichage › Avions en altitude (vue inclinée)** agit seulement quand la carte est inclinée. Chaque aéronef (les vôtres, les groupes aériens et les contacts aériens) est alors dessiné à son altitude au-dessus du sol, relié au sol par un fil léger, avec son nom. La commande est cochée par défaut ; elle existe aussi dans les Options, sous le nom **Fil d'altitude des aéronefs**.

:::conseil
La vue inclinée donne une lecture immédiate de l'étagement d'un raid ou d'une patrouille. Pour donner des ordres précis, revenez à la carte plate : les distances et les caps s'y lisent sans déformation.
:::

## 5.6 La météo sur la carte

La météo de STORM varie dans l'espace et dans le temps : zones de mauvais temps à bord progressif, averses qui évoluent, fronts qui se déplacent. La carte montre exactement ce que le moteur calcule. Les zones et les fronts glissent en continu sur la carte, même à forte compression du temps.

La couche **Météo** (section 5.4) commande tout l'ensemble. Le sous-menu **Affichage › Couches météo** allume ou éteint chacune de ses quatre parties :

| Couche | Ce qu'elle montre |
|---|---|
| Précipitations | la pluie et la neige à la manière d'un radar météo, du clair (faible) au soutenu (forte) ; pluie et neige ont chacune leur dégradé |
| Nuages et brouillard | un voile pour les ciels nuageux à couverts (le ciel peu nuageux n'est pas dessiné) ; la brume et le brouillard à part |
| Vent (barbules) | des barbules de vent : une barbe pour 10 nœuds, une demi-barbe pour 5, un fanion pour 50 ; un petit cercle signale le calme |
| Fronts | la ligne du front avec ses symboles, triangles pour un front froid, demi-cercles pour un front chaud, les deux pour un front occlus ou stationnaire, tournés du côté où le front avance |

Chaque front porte une étiquette : son nom, son type et, s'il se déplace, sa direction et sa vitesse (« vers 075° à 20 kt »). Une ligne en tirets plus discrète montre sa position prévue dans trois heures.

**L'infobulle météo.** Laissez le pointeur immobile sur la carte un court instant, hors de toute unité : si le point a quelque chose de notable (une zone météo, des précipitations, un ciel au moins à moitié couvert ou une visibilité réduite), une bulle donne les précipitations en mm/h, la visibilité, la nébulosité en huitièmes et le vent.

Les couleurs des couches météo suivent le thème de la carte : vives sur les thèmes colorés, sourdes sur les thèmes Graphite.

![« Crépuscule sur la Baltique » : un front froid neigeux traverse l'ouest de la Baltique ; la légende (Legend) en bas à gauche, l'infobulle météo à droite et la ligne d'environnement en haut à gauche](img/weather-front.webp)

Les scénarios « Tempête sur la Baltique » et « Crépuscule sur la Baltique » montrent chacun un front froid (annexe B). Ce que la météo change pour la détection, les armes et le vol est décrit dans le volume 2.

## 5.7 Règle, compas et distance

La touche **R** (ou **Affichage › Règle, compas et distance**) prend la règle ; le pointeur devient une croix et un message rappelle son emploi.

1. **Cliquez** le point de départ. Un trait suit le pointeur, avec un cercle en tirets centré sur le dernier point placé, dont le rayon est la distance mesurée.
2. **Cliquez** d'autres points si vous voulez mesurer un trajet en plusieurs segments.
3. Un **clic droit** retire le dernier point placé.
4. **R** ou **Échap** range la règle.

Chaque segment porte son étiquette : la distance et le cap, suivi du cap inverse (« retour »). Au pointeur s'affiche la distance totale du trajet. Si une seule de vos unités est sélectionnée et qu'elle se déplace, l'étiquette ajoute le temps qu'il lui faudrait pour parcourir ce trajet à sa vitesse actuelle.

![La règle entre l'Iver Huitfeldt et un Su-35S : 52 NM, 97 km, cap 054° (cap inverse 234°), et le temps de trajet à la vitesse de l'unité (at its speed)](img/ruler.webp)

Les distances suivent l'unité de mesure choisie dans les Options (chapitre 17). Avec les unités mixtes, la règle affiche à la fois les milles nautiques et les kilomètres.

### 5.7.1 Ligne de vue et zone vue

La touche **V** (ou **Affichage › Ligne de vue et zone vue**) prend l'outil de ligne de vue ; le pointeur devient une croix. Il répond à deux questions : « ce point voit-il celui-là ? » et « que voit-on d'ici ? ».

1. **Cliquez** l'observateur, puis la **cible**. Le trait est **vert** si la cible est vue. Si elle ne l'est pas, il est vert jusqu'au premier obstacle, marqué d'un point rouge, puis **rouge** en tirets jusqu'à la cible. Un nouveau clic recommence avec un nouvel observateur.
2. Un **clic droit** (ou **Maj + clic**) trace la **zone vue** autour du point cliqué, sur 10 km : les parties de terrain visibles se couvrent d'une teinte verte transparente, les angles morts restent nus.
3. **V** ou **Échap** range l'outil et efface ses tracés.

Si **une seule de vos unités est sélectionnée**, c'est elle qui observe : un clic donne directement la cible, et la zone vue se trace autour d'elle. La hauteur de l'œil dépend de l'unité : 2,5 m pour un véhicule, 15 m pour un navire, l'altitude de vol pour un avion. Sans unité sélectionnée, l'œil est à 2 m du sol ; la cible est toujours prise à 2 m au-dessus de son sol.

Un encadré, en bas à gauche, donne le verdict (« Vue » ou « Masquée »), la distance, la cause et la distance de l'obstacle (relief, ou végétation et bâti), les altitudes de l'œil et de la cible, et le **profil** du terrain entre les deux : le sol en plein, la végétation et le bâti en trait fin, la ligne de visée en couleur. Le profil tient compte de la rotondité de la Terre, ce qui explique qu'une mer plate semble bombée sur une longue distance.

Le calcul suit les mêmes règles que celles qu'emploient les unités terrestres pour se voir : le relief, la hauteur typique de ce qui couvre le sol (forêt, bâti, cultures…), la courbure terrestre avec la réfraction normale. Un bois laisse voir sur une centaine de mètres avant de masquer. La zone vue est une approximation un peu plus grossière que la ligne de vue point à point : en cas de doute, vérifiez par un clic sur la cible. L'outil ne change rien à la partie : il ne révèle aucune unité ennemie et peut servir en pause.

## 5.8 La légende

La légende s'affiche par défaut en bas à gauche de la carte. Elle ne liste que ce que la carte montre au moment présent, avec les couleurs réellement employées : elle évolue quand vous allumez une couche, déplacez la carte ou changez de thème.

Elle commence toujours par les trois couleurs de camp (ami, hostile, inconnu), puis ajoute selon ce qui est visible :

- les zones d'incertitude et les relèvements passifs des contacts ;
- les zones de mission, d'attente et d'orbite, les hippodromes de ravitaillement et de guet aérien, les enchaînements entre missions ;
- les liaisons de données et de phonie ;
- les zones de brouillage GNSS et de précision dégradée ;
- les traces au sol des satellites, les fauchées des capteurs, les demandes d'imagerie et les scènes imagées ;
- les territoires contrôlés, les zones militaires de la carte, les mines, les munitions en vol ;
- les couches météo présentes à l'écran (pluie, neige, nuages, brume, vent, chaque type de front, position prévue).

Un clic sur le titre **Légende** la replie ou la déplie. **Affichage › Légende** la masque ou la rétablit. Ces deux choix sont conservés d'une session à l'autre. Quand les cercles de portée sont affichés, la légende renvoie à leur propre encadré, en bas à droite.

## 5.9 L'ordre de bataille

La fenêtre **Ordre de bataille** (**F6**, ou **Fenêtres › Ordre de bataille**) liste les unités de votre camp. Son titre rappelle le nombre d'unités encore en service sur le total.

![La fenêtre Ordre de bataille (Order of battle) : une branche aérienne et une branche surface, avec le nom et le type de chaque unité](img/oob.webp)

### 5.9.1 L'arborescence

Les unités sont rangées par milieu : **aérien**, **surface**, **sous-marin**, **terrestre**, **installation**. Chaque branche indique le nombre d'unités en service sur le total. Dans une branche, les unités d'une même formation sont regroupées sous le nom de la formation ; les autres apparaissent directement. Chaque ligne donne le nom de l'unité, suivi de son type quand le nom ne le contient pas déjà ; une unité perdue reste dans la liste avec la mention « détruit ».

Un clic sur une branche de milieu la replie ou la déplie ; pour une formation, c'est le petit triangle en début de ligne.

### 5.9.2 Rechercher et filtrer

- Le champ **Rechercher une unité ou un type** ne garde que les unités dont le nom ou le type contient le texte saisi. Pendant une recherche, toutes les branches sont dépliées.
- La case **vivantes seulement** masque les unités perdues.

### 5.9.3 Sélectionner depuis la liste

Comme le rappelle le pied de la fenêtre :

- **un clic** sur une unité la sélectionne, comme un clic sur la carte ;
- **un double clic** la sélectionne et centre la carte sur elle ;
- un clic sur le nom d'une **formation** sélectionne toute la formation ; un double clic centre en plus la carte sur ses unités.

La ligne de l'unité sélectionnée est mise en évidence, que la sélection ait été faite dans la liste ou sur la carte. La touche **O** ouvre à la fois l'ordre de bataille et la fenêtre Contacts. La sélection elle-même, les groupes et les ordres sont décrits au chapitre 6.
