## 5.3 L'optique et l'infrarouge

L'œil, les jumelles, les viseurs de jour, les nacelles de désignation et les caméras thermiques ne rayonnent rien : ils voient sans se trahir. Ils donnent une position précise et, de près, le type exact de la cible. Ils dépendent en revanche de la lumière (pour le visible), de la visibilité, des nuages et de la chaleur des cibles (pour l'infrarouge). STORM traite tous ces capteurs avec un même modèle : des **portées de référence** propres à la cible, corrigées par des **facteurs physiques**.

### 5.3.1 Les portées de référence

Chaque cible porte, pour chacun des quatre aspects (face, flanc, arrière, dessus), quatre portées mesurées **de jour, par temps clair, à l'œil nu** :

- portée de **détection** visuelle et portée de **classement** visuel ;
- portée de détection infrarouge et portée de classement infrarouge.

| Cible | Détection visuelle | Classement | Origine |
|---|---|---|---|
| Matériel de la base reconstruite | hauteur ÷ 2 minutes d'arc (critère de Johnson : un cycle résolu sur la dimension critique, à l'acuité visuelle normale) | un quart de la détection | estimation |
| Véhicule terrestre | 600 m par classe de taille | 30 % de la détection | estimation |
| Aéronef sans donnée | 7 km de face et de l'arrière, 14 km de flanc, 18 km de dessus | 3 / 7 / 3 / 9 km | hypothèse STORM |
| Navire sans donnée | 15 km de face et de l'arrière, 25 km de flanc, 30 km de dessus | 6 / 10 / 6 / 11 km | hypothèse STORM |

Exemple du critère de Johnson : un hélicoptère de 4,5 m de haut est détectable à l'œil nu à environ 7,7 km, classé à environ 2 km ; un bâtiment de 30 m de haut, à environ 50 km (mais l'horizon intervient bien avant, 5.1.4). Les véhicules terrestres dotés d'une fiche de combat prennent la règle de la classe de taille (ligne suivante) à la place du critère de Johnson.

**Grossissement.** Un instrument grossissant (jumelles, viseur, caméra) multiplie ces portées par la **racine carrée de son grossissement** : un grossissement pour la détection, un autre pour le classement.

| Capteur des véhicules terrestres | Grossissement (détection / classement) | Portée maximale |
|---|---|---|
| Œil nu (tout équipage) | 1 / 1 | 6 km |
| Viseur de jour (véhicule armé) | 8 / 12 | 8 km |
| Caméra thermique de 1ʳᵉ génération | 6 / 10 | 10 km |
| Caméra thermique de 2ᵉ génération | 8 / 14 | 10 km |
| Caméra thermique de 3ᵉ génération | 10 / 18 | 10 km |

Une **nacelle de désignation** a un grossissement calculé à partir de son champ étroit et du nombre de pixels de son détecteur (pour qu'elle discerne une cible aussi finement que l'œil à sa propre portée, toujours selon les critères de Johnson) ; elle ne regarde que vers le sol et la mer, balaie toutes les 10 s et porte à 40 km en distance oblique.

**Distance oblique.** Les capteurs optiques utilisent la distance réelle en trois dimensions : un avion à 9 000 m d'altitude voit un char situé 3 km devant lui à plus de 9 km, et non à 3 km.

### 5.3.2 Du facteur à la probabilité

La portée de référence de l'aspect présenté est multipliée par le grossissement, la lumière et la signature du moment, puis bornée par la visibilité (5.3.4). Sur la portée de détection ainsi obtenue, notée R_d :

| Distance | Probabilité par regard |
|---|---|
| jusqu'à ½ R_d | certitude |
| ¾ R_d | ≈ 64 % |
| R_d | 10 % |
| au-delà de R_d | rien |

Si la cible est **plus près que la portée de classement** (corrigée de la même manière), elle est **identifiée** (son type exact est connu) ; sinon, elle est **classée** (son milieu est connu).

:::fiche Observation optique
**Déclenchement** : à chaque regard d'un capteur visuel ou infrarouge (toutes les 2 s pour les capteurs des véhicules, selon la base pour les autres), contre chaque cible d'un milieu qu'il voit, dans sa portée maximale (30 km si la base n'en publie pas), au-dessus de l'horizon.
**Ce que fait l'unité** : elle calcule la portée de détection et de classement du moment, tire au sort, et obtient une **position** précise si le relief, la fumée et les nuages ne la masquent pas.
**Valeurs** : voir 5.3.1 à 5.3.6 ; erreur de position des viseurs de véhicules : 100 m, 5 m avec un télémètre laser, 200 m à l'œil nu, plus 0,1° de précision angulaire.
**Réglage** : aucun ; les capteurs optiques fonctionnent dans toutes les postures d'émission.
**IA** : identique.
**Journal** : aucun ; colonne Capteurs : « visuel » ou « IR ».
**Limites** : pas de contraste ni de fond (un avion contre la mer et contre le ciel se voient de même) ; pas de champ de vue limité ni de recherche par secteurs : le capteur regarde partout à chaque fois ; pas d'éblouissement par le soleil.
:::

### 5.3.3 La lumière : soleil et lune

Le **visible** dépend de l'éclairement au lieu du capteur, calculé à partir de la position réelle du Soleil et de la Lune à la date et à l'heure du scénario :

- **Soleil au-dessus de l'horizon** : modèle d'éclairement direct et diffus, plus de 10 000 lux dès que le soleil dépasse une dizaine de degrés ;
- **crépuscule** : décroissance par paliers, environ 400 lux au coucher, 3,4 lux à la fin du crépuscule civil (−6°), 0,008 lux à la fin du crépuscule nautique (−12°), presque rien au-delà de −18° ;
- **Lune** : jusqu'à 0,27 lux à la pleine lune haute dans le ciel, proportionnellement à la fraction éclairée du disque et à sa hauteur ;
- **fond du ciel nocturne** : 0,0005 lux ;
- **nuages** : l'éclairement est multiplié par 1 − 0,9 × (couverture)^3,4 : un ciel à moitié couvert ne retire presque rien, un ciel couvert ne laisse que 10 %.

L'éclairement est converti en un **facteur de portée** : 0,3 + 0,175 × log₁₀(lux), borné entre 0,05 et 1.

| Situation | Éclairement | Facteur de portée |
|---|---|---|
| Plein jour | ≥ 10 000 lux | 1 |
| Jour couvert | ≈ 1 000 lux | 0,83 |
| Coucher du soleil | ≈ 400 lux | 0,75 |
| Fin du crépuscule civil | ≈ 3 lux | 0,39 |
| Pleine lune haute | ≈ 0,27 lux | 0,20 |
| Quartier de lune | ≈ 0,1 lux | 0,13 |
| Nuit sans lune | < 0,01 lux | 0,05 |

**Les caméras thermiques n'ont pas besoin de lumière** : leur facteur vaut toujours 1.

:::conseil
**La nuit appartient aux caméras thermiques.** Par une nuit sans lune, l'œil nu ne voit plus un char qu'à une centaine de mètres ; une caméra thermique de 3ᵉ génération le voit jusqu'à sa portée maximale de 10 km, comme en plein jour. Un camp équipé de caméras thermiques a tout intérêt à attaquer de nuit. Vérifiez la ligne des capteurs de la fiche d'unité : « caméra thermique gén. 1, 2 ou 3 ».
:::

### 5.3.4 La visibilité et les nuages

**Visibilité.** La visibilité météorologique au milieu du trajet borne la portée. Une visibilité de 10 km ou plus dans le scénario signifie « air clair » et vaut 40 km. Une **caméra thermique** voit **1,5 fois plus loin** que la visibilité dans la brume ou le brouillard, mais n'a aucun avantage sous la pluie ou la neige.

La combinaison n'est pas un simple minimum, mais un minimum adouci :

portée = 1 / (R_éclairée⁻⁴ + visibilité⁻⁴)^¼

Quand la portée éclairée et la visibilité sont égales, la portée vaut 84 % de chacune.

**Nuages.** Une couche nuageuse **épaisse** (couverture de 75 % ou plus) cache la cible quand le capteur et la cible sont de part et d'autre de toute la couche : l'un sous sa base, l'autre au-dessus de son sommet. Cela vaut pour le visible comme pour l'infrarouge.

:::fiche Visibilité et nuages
**Déclenchement** : à chaque regard optique.
**Ce que fait l'unité** : la portée est réduite par la visibilité du milieu du trajet ; la détection est impossible à travers une couche épaisse.
**Valeurs** : air clair 40 km (hypothèse STORM) ; ×1,5 pour l'infrarouge hors précipitations (hypothèse STORM) ; couche épaisse : couverture ≥ 75 % (hypothèse STORM).
**Réglage** : météo du scénario (zones, étapes) ; consultez le calque « Nuages et brouillard » de la carte.
**IA** : identique.
**Journal** : aucun.
**Limites** : un capteur ou une cible situé **dans** la couche nuageuse n'est pas masqué par elle ; une couverture de moins de 75 % ne masque jamais ; l'éclairement retenu est celui du lieu du capteur (un avion au-dessus des nuages subit la même réduction de lumière qu'au sol).
:::

### 5.3.5 Les caméras thermiques et la chaleur des cibles

Les portées infrarouges de référence sont multipliées par un **facteur de chaleur** qui dépend de l'état de la cible : la portée d'une source ponctuelle varie comme la racine carrée de son intensité rayonnée dans la bande 3–5 µm, calculée par la loi de Planck. Chaque cible est vue comme deux parties : des parties chaudes, dont la température change avec le régime, et le reste, à température ambiante.

**Aéronefs.** Décrit en 2.5.7 :

| Élément | Règle |
|---|---|
| Parties chaudes et panache | 750 K au ralenti, 1 200 K à plein gaz sec, 1 900 K en postcombustion (panache plus grand) |
| Régime | estimé par le carré du rapport entre la vitesse et la vitesse maximale sans postcombustion |
| Peau | échauffée par la vitesse : température de récupération T × (1 + 0,164 M²) |
| Part des parties chaudes | 30 % vu de face, 90 % vu de l'arrière |
| Postcombustion | portée par l'arrière × 2,85 |

**Navires.**

| Élément | Règle |
|---|---|
| Gaz de cheminée | de 420 K au ralenti à 650 K à pleine puissance |
| Puissance | cube du rapport de vitesse (loi d'hélice) |
| Parts | moitié cheminée et panache, moitié coque à température ambiante |
| Référence | portées de la base valables à 20 % de la puissance (environ 60 % de la vitesse maximale) |

**Véhicules terrestres.**

| Élément | Règle |
|---|---|
| Plage moteur et échappement | de 450 K au ralenti à 750 K à pleine charge |
| Charge | rapport de vitesse |
| Part des parties chaudes | 20 % vue de face, 60 % vue de l'arrière (moteur à l'arrière) |
| Référence | portées de la base (1,3 fois les portées visuelles) valables à mi-charge, en marche sur route |

Quelques facteurs de portée qui en résultent :

| Cible et état | Facteur |
|---|---|
| Navire à l'arrêt | 0,85 |
| Navire à 60 % de sa vitesse maximale | 1,0 |
| Navire à pleine vitesse | 2,2 |
| Véhicule à l'arrêt, vu de face / de l'arrière | 0,91 / 0,70 |
| Véhicule à pleine vitesse, vu de face / de l'arrière | 1,21 / 1,56 |
| Avion à mi-vitesse sans postcombustion, vu de face / de l'arrière | ≈ 0,9 / ≈ 0,6 |

**La cellule des aéronefs.** Une caméra thermique voit aussi la **cellule** d'un aéronef se détacher sur le ciel froid, aussi loin que l'œil la voit sur le ciel clair. Pour un aéronef, la portée d'une caméra thermique est donc la plus grande des deux : celle de la chaleur (moteurs et panache) et la portée visuelle de référence, sans besoin de lumière. Un autodirecteur infrarouge de missile, lui, ne s'accroche qu'à la chaleur.

:::fiche Signature des cibles au sol
**Déclenchement** : à chaque regard optique ou thermique sur un véhicule terrestre.
**Ce que fait l'unité** : les portées sont multipliées par un facteur de signature : ×1,5 si la cible roule (plus de 1 m/s) ; ×0,6 si elle est à l'arrêt sous les arbres ou parmi les bâtiments ; ×2 si elle a tiré dans les 10 dernières secondes (cumulable).
**Valeurs** : hypothèses STORM ci-dessus ; s'y ajoute, pour les caméras thermiques, le facteur de chaleur du moteur.
**Réglage** : par vos ordres : arrêtez vos véhicules dans les bois, limitez les tirs inutiles, employez les fumigènes (un écran de 60 m de rayon pendant 2 min, qui coupe la vue de toutes les unités au sol, thermique comprise).
**IA** : identique.
**Journal** : aucun.
**Limites** : pas de filets de camouflage ni de leurres thermiques ; pas d'échauffement solaire des blindages ; la fumée ne gêne que les vues entre deux unités au sol.
:::

### 5.3.6 Voir les véhicules un par un

Les viseurs optiques et thermiques séparent chaque véhicule de ses voisins : quand ils voient une colonne, chaque véhicule devient un contact distinct (5.4.4). Un radar de surveillance du sol, lui, peut fondre une colonne serrée en un seul contact.

### 5.3.7 Limites

- Pas de contraste ni de fond, pas d'effet du soleil dans les yeux.
- Pas de champ de vue : un capteur optique regarde tout autour de lui à chaque regard.
- Les portées de la base reconstruite reposent sur la seule hauteur des matériels ; elles ne tiennent pas compte de la couleur ni du camouflage.
- Les nuages ne masquent que les couches épaisses et seulement quand capteur et cible sont de part et d'autre.
- La lune n'éclaire pas davantage au-dessus des nuages ; l'éclairement est celui du lieu du capteur.
