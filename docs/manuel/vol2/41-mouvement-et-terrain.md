## 4.1 Mouvement et terrain

Un véhicule terrestre de STORM roule sur le terrain réel du théâtre : relief numérique, carte d'occupation du sol (forêts, cultures, zones bâties, eau…) et réseau routier. Sa vitesse est sa **vitesse sur route** (donnée de la base) multipliée par un facteur qui dépend de ce qu'il a devant lui : la classe de la route s'il en suit une, l'occupation du sol et la pente s'il roule en tout-terrain. Les chenillés et les véhicules à roues ne se valent pas partout : ce sont les deux seules familles de train de roulement distinguées. L'infanterie à pied a ses propres facteurs de terrain (4.7.6).

### 4.1.1 Le principe : la vitesse sur route et le facteur de mobilité

:::fiche Lecture du terrain devant le véhicule
**Déclenchement** : à chaque seconde, pour tout véhicule terrestre qui roule ou a reçu un ordre de mouvement.
**Ce que fait l'unité** : elle lit le terrain **50 m devant elle**, dans la direction qu'elle suit et dans celle vers laquelle elle tourne ; la plus difficile des deux compte. Elle en tire un facteur de mobilité (entre 0 et 1) et vise une vitesse égale à la plus petite de trois valeurs : la vitesse ordonnée, sa vitesse maximale, et sa vitesse sur route multipliée par le facteur. Un facteur nul (eau, pente trop forte) l'arrête au bord de l'obstacle, qu'elle cherche alors à contourner (4.1.5).
**Valeurs** : lecture à 50 m, plus que la distance d'arrêt depuis 60 km/h (environ 27 m à l'échelle d'une seconde) ; accélération d'au plus 1,5 m/s², adoucie à l'approche de la vitesse visée ; freinage à 4 m/s² (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : fiche d'unité, tâche « en route · hors route » ou « sur route · {classe} ».
**Limites** : le terrain n'est lu qu'en un point, 50 m devant : une haie ou un fossé plus étroit que la maille de la carte d'occupation du sol (environ 30 m) peut passer inaperçu. Sans données terrestres pour le théâtre, le sol est plat, au niveau de la mer, et la vitesse sur route s'applique partout.
:::

Le facteur conditionne aussi la **consommation** : le moteur travaille comme si le véhicule roulait sur route à sa vitesse divisée par le facteur. Un char qui avance à 15 km/h dans des cultures (facteur 0,7) consomme comme s'il roulait à environ 21 km/h sur route. Le terrain difficile coûte donc du carburant au kilomètre, comme il coûte du temps.

### 4.1.2 Le tout-terrain : occupation du sol

La carte d'occupation du sol distingue onze classes. Le facteur est la part de la vitesse sur route conservée (hypothèses STORM) :

| Occupation du sol | Chenillés | Roues | Obstacle à la vue |
|---|---|---|---|
| Prairie | 0,80 | 0,60 | — |
| Sol nu | 0,80 | 0,65 | — |
| Cultures | 0,70 | 0,45 | 1 m |
| Broussailles | 0,60 | 0,40 | 2 m |
| Mousses et lichens | 0,50 | 0,30 | — |
| Neige et glace | 0,50 | 0,35 | — |
| Zone bâtie | 0,50 | 0,60 | 10 m |
| Forêt | 0,25 | 0,10 | 15 m |
| Zone humide | 0,20 | 0,05 | 0,5 m |
| Mangrove | 0,20 | 0,05 | 8 m |
| Eau | 0 | 0 | — |

La zone bâtie est la seule où un véhicule à roues va plus vite qu'un chenillé : on y roule dans des rues, plus lentement que sur une route dégagée. La colonne « obstacle à la vue » est la hauteur ajoutée au relief pour les lignes de vue entre unités au sol (4.3.1) : un bois masque, une culture presque pas.

Exemple : un char dont la vitesse sur route est de 60 km/h roule à 48 km/h en prairie, 42 km/h dans des cultures, 15 km/h en forêt. Un camion de même vitesse sur route ne fait que 6 km/h en forêt et 3 km/h dans un marais.

### 4.1.3 Le relief : la pente

:::fiche Effet de la pente
**Déclenchement** : en tout-terrain, à chaque seconde ; la pente est mesurée entre le sol sous le véhicule et le sol 50 m devant.
**Ce que fait l'unité** : en montée, elle ralentit d'autant plus que la pente approche la limite de son train de roulement ; au-delà de la limite, elle s'arrête au pied. En descente, elle ne freine qu'au-delà de la moitié de la limite, sans descendre sous 40 % de sa vitesse ; au-delà de la limite, elle ne s'engage pas.
**Valeurs** :

| Grandeur | Chenillés | Roues |
|---|---|---|
| Pente limite (montée et descente) | 60 % | 45 % |
| Facteur en montée | 1 − 0,8 × pente / limite (0,2 à la limite) | idem |
| Facteur en descente | 1 jusqu'à la demi-limite, puis décroissant, plancher 0,4 | idem |

Le facteur de pente se multiplie par celui de l'occupation du sol : un chenillé en prairie sur une pente de 30 % garde 0,8 × 0,6 = 0,48 de sa vitesse sur route (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; la fenêtre Terrain (survol de la carte) affiche « pente {0} % vers le {1} » et « infranchissable » au-delà de la limite.
**Limites** : sur route, la pente ne compte pas (les routes sont tracées et ouvrées). La pente est celle du relief numérique, sans talus, murets ni berges abruptes plus petits que sa maille.
:::

### 4.1.4 L'eau, les gués et les ponts

:::fiche Franchissement de l'eau
**Déclenchement** : le point lu 50 m devant le véhicule est de l'eau (lac, lagune, rivière de la carte d'occupation du sol).
**Ce que fait l'unité** : si l'eau cesse dans les 50 m qui suivent, c'est un ruisseau ou un fossé : elle le passe à gué, à la vitesse d'une zone humide (facteur 0,20 chenillé, 0,05 roues). Plus large, l'eau est infranchissable : elle ne se traverse que par un **pont** du réseau routier. Un véhicule envoyé dans l'eau (lac, bras de mer) est dirigé vers la rive la plus proche, cherchée jusqu'à 3 km du point visé.
**Valeurs** : gué d'au plus 50 m de large (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; la fenêtre Terrain indique « eau (lac, lagune, rivière) : franchissable seulement par un pont ou un gué de moins de 50 m ».
**Limites** : pas de véhicules amphibies : un véhicule qui nage en réalité (BMP, AAV) s'arrête au bord comme les autres. Pas de profondeur ni de courant, pas de berges : le gué est une question de largeur seulement.
:::

:::fiche Charge limite des ponts
**Déclenchement** : le calcul d'un itinéraire routier (4.1.6) pour un véhicule dont la masse au combat est connue.
**Ce que fait l'unité** : elle n'emprunte pas un pont dont la charge limite est inférieure à sa masse ; l'itinéraire en cherche un autre ou renonce à la route.
**Valeurs** : la carte ne publie pas la charge des ponts ; elle est estimée d'après la classe de la route (hypothèses STORM) :

| Route portée par le pont | Charge limite |
|---|---|
| Autoroute, voie express, route principale, route secondaire | tout véhicule |
| Route locale | 50 t |
| Petite route | 40 t |
| Piste | 30 t |

Un char de 46 t passe donc les ponts des routes locales mais pas ceux des petites routes ni des pistes ; un véhicule de combat d'infanterie de 19 t passe partout.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun ; la fenêtre Terrain affiche « pont sur {0} à {1} m » et « charge limite {0} t » (ou « tout véhicule »).
**Limites** : un véhicule dont la base ne donne pas la masse passe sur tous les ponts. La charge limite ne joue que sur l'itinéraire routier : un véhicule envoyé tout droit en tout-terrain ne traverse de toute façon pas une rivière.
:::

:::fiche Pont détruit
**Déclenchement** : un pont du réseau est détruit : une unité terrestre l'a fait sauter (ordre « Faire sauter le pont » du menu de la carte, l'unité étant à moins de 300 m du pont), ou un événement l'a détruit.
**Ce que fait l'unité** : tout véhicule dont l'itinéraire passe encore par ce pont recalcule aussitôt sa route depuis sa position ; les itinéraires suivants l'évitent.
**Valeurs** : sans objet.
**Réglage** : automatique.
**IA** : identique ; l'itinéraire de l'IA évite les ponts détruits comme le vôtre.
**Journal** : la fenêtre Terrain marque le pont « détruit ».
**Limites** : les tirs ne détruisent pas les ponts : ni les bombes, ni les missiles, ni l'artillerie n'ont d'effet sur eux. La démolition prend 15 min après réception de l'ordre (reconnaissance du pont, mise en place des charges) ; elle n'a lieu que si l'unité est alors encore à moins de 300 m du pont, sinon l'ordre est refusé. L'IA ne fait pas sauter de ponts.
:::

### 4.1.5 Contourner un obstacle

:::fiche Contournement
**Déclenchement** : la direction de l'objectif est barrée (eau, pente infranchissable) et l'objectif lui-même n'est pas dans l'eau.
**Ce que fait l'unité** : elle essaie des caps décalés par pas de 20° de part et d'autre de la direction de l'objectif, d'abord du côté vers lequel elle tourne déjà (pour longer l'obstacle sans changer de bord), jusqu'à 160° d'écart, et prend le premier cap praticable. En longeant une rive, elle tente à chaque seconde de revenir d'un pas vers l'objectif. Un véhicule déjà arrêté contre l'obstacle ne refait l'essai que toutes les 10 s.
**Valeurs** : pas de 20°, huit pas de chaque côté (hypothèses STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun.
**Limites** : ce n'est pas une recherche de chemin : le véhicule tâtonne devant lui. Au fond d'une anse ou face à un lac allongé, il peut rester bloqué ; donnez-lui alors un point intermédiaire, ou laissez-le prendre la route (4.1.6), qui contourne les lacs par les ponts.
:::

### 4.1.6 Le réseau routier et l'itinéraire

Le réseau routier du théâtre comprend les autoroutes, voies express, routes principales, secondaires et locales, petites routes et pistes. Sur une route, ni l'occupation du sol ni la pente ne comptent ; seule la classe de la route fixe la part de la vitesse sur route conservée (hypothèses STORM : une colonne militaire roule bien en dessous des limites civiles, les petites routes sont étroites et sinueuses) :

| Classe de route | Chenillés | Roues |
|---|---|---|
| Autoroute, voie express, route principale, route secondaire | 1,0 | 1,0 |
| Route locale | 0,9 | 0,9 |
| Petite route | 0,8 | 0,8 |
| Piste | 0,6 | 0,5 |

:::fiche Choix de l'itinéraire
**Déclenchement** : un véhicule terrestre reçoit l'ordre d'aller en un point, alors qu'il est autorisé à prendre les routes (réglage par défaut).
**Ce que fait l'unité** : elle calcule l'itinéraire le plus rapide : en tout-terrain jusqu'à la route la plus proche, puis par les routes, puis en tout-terrain jusqu'au point. Elle ne le prend que s'il est **plus rapide** que d'aller tout droit en tout-terrain ; sinon elle va tout droit. Elle évite les ponts détruits et ceux qui ne portent pas sa masse. Les tronçons isolés du réseau (chemin de ferme, parking, moins de 200 carrefours reliés) ne servent que si rien d'autre n'est à portée.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Distance maximale pour rejoindre la route | 3 km |
| Vitesse en tout-terrain supposée pour comparer | 45 % de la vitesse sur route |

La comparaison suppose 45 % de la vitesse sur route en tout-terrain ; une fois en route, la vitesse réelle hors route est celle du terrain traversé (hypothèses STORM).
**Réglage** : fiche d'unité, rubrique « Itinéraire » : boutons « routes » et « tout-terrain » ; même choix pour toute une formation. Un changement de choix en cours de route est pris en compte aussitôt.
**IA** : identique ; l'IA laisse ses véhicules prendre les routes.
**Journal** : fiche d'unité « sur route · {classe} » ou « en route · hors route ».
**Limites** : l'itinéraire est calculé une fois, à l'ordre (puis à nouveau si un pont tombe ou si le choix change) ; il ne tient compte ni de l'ennemi, ni des embouteillages, ni des autres véhicules sur la route. Aucune route à plus de 3 km : le véhicule va tout droit.
:::

:::conseil
Pour une approche discrète ou à travers une zone que l'ennemi tient sous ses feux le long des axes, passez la formation en « tout-terrain » : elle prendra la ligne droite, plus lente mais loin des routes que l'ennemi surveille.
:::

### 4.1.7 Giration et arrêt

Un chenillé pivote sur place à 30°/s ; un véhicule à roues tourne sur un rayon de 10 m et doit donc rouler pour tourner (hypothèses STORM). Arrivé à destination, le véhicule ralentit sur la fin du trajet et s'arrête exactement au point ; il ne ralentit pas au point où commence la route. Un véhicule arrêté sans ordre coupe son moteur et ne consomme plus.

### 4.1.8 Limites

- Pas de véhicules amphibies, pas de franchissement par bac ou pont d'assaut.
- Pas de collisions ni d'encombrement : plusieurs véhicules peuvent occuper le même point de route.
- Pas d'effet de la météo sur la mobilité (boue, neige fraîche, dégel).
- Pas de traction de remorques ni de pièces tractées distinctes : une pièce d'artillerie tractée se déplace comme un véhicule de la base.
- L'altitude d'un véhicule est toujours celle du sol sous lui ; le relief n'est lu qu'au rythme d'une seconde.
