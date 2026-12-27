## 3.3 Sonar et acoustique sous-marine

Sous l'eau, presque tout se joue au son. STORM calcule chaque détection sonar par l'**équation du sonar**, avec une propagation tirée de la mer réelle du théâtre et du mois, le bruit ambiant de l'état de la mer, le bruit propre du porteur et le bruit rayonné de la cible. Ce chapitre explique ces ingrédients et ce que vous pouvez en tirer.

### 3.3.1 L'équation du sonar

Chaque seconde où le sonar balaie, le moteur calcule un **excès de signal** (en dB) :

- **sonar passif** : niveau rayonné par la cible − perte de propagation − (bruit − gain d'antenne) − seuil de reconnaissance ;
- **sonar actif** : niveau d'émission − 2 × perte de propagation + indice de cible − (bruit dans la bande du récepteur − gain d'antenne) − seuil de reconnaissance.

L'excès de signal est converti en probabilité de détection par une courbe en S qui représente les fluctuations du milieu (environ 6 dB) :

| Excès de signal | Probabilité de détection par balayage |
|---|---|
| −7 dB | ≈ 10 % |
| 0 dB | 50 % |
| +7 dB | ≈ 90 % |
| +15 dB | ≈ 99 % |

Un tirage décide de la détection. Le passif ne donne qu'un **relèvement** ; l'actif donne une **position**. Le classement du contact suit la règle commune à tous les capteurs : il est classé après trois détections, quel que soit le capteur (voir 5.4.5).

Le passif teste plusieurs bandes de fréquence et retient la meilleure : très basses fréquences (200 Hz), basses (3 kHz), moyennes (7,5 kHz), hautes (20 kHz). Chaque type d'antenne n'écoute que certaines bandes (3.3.4).

### 3.3.2 La propagation dans la mer réelle

**Le calcul.** La perte de propagation est calculée par tracé de rayons sur le profil de célérité du son : un éventail de 121 rayons de −60° à +60° part de la source, se courbe selon la loi de Snell dans chaque couche d'eau, se réfléchit en surface (perte croissant avec l'état de la mer) et sur le fond (fond de sable silteux : presque rien n'est perdu sous l'angle critique d'environ 25°, beaucoup au-delà). L'absorption suit la formule de Thorp : négligeable à 200 Hz, environ 1 dB/km à 10 kHz.

**Ce que cela produit.** Sans règle spéciale, le calcul fait apparaître les phénomènes connus :
- **en eau peu profonde isotherme**, le son se propage entre sphérique et cylindrique : environ 60 dB de perte à 1 km, nettement moins que la sphérique (86 dB) à 20 km ;
- **en été**, une eau de surface chaude et rapide sur une couche froide courbe le son vers le bas : une source sous la couche est mal entendue par un récepteur près de la surface, tandis qu'un récepteur à la même profondeur qu'elle l'entend loin. C'est la **zone d'ombre** des sonars de coque ;
- **en hiver**, l'eau mélangée jusqu'au fond n'offre pas de couche : se cacher en profondeur ne sert à rien.

**Les données utilisées.**

| Élément | Règle |
|---|---|
| Profil | celui du milieu du trajet entre l'émetteur et la cible, supposé valable sur tout le trajet |
| Maille | 0,25° (environ 25 km) |
| Saison | quatre saisons représentées par un mois chacune : hiver (décembre à février, profil de janvier), printemps (mars à mai, avril), été (juin à août, juillet), automne (septembre à novembre, octobre) |
| Profondeurs | source et récepteur par pas de 10 m, ramenés au-dessus du fond |
| État de la mer | tables pour les états 0, 3 et 6, interpolées entre eux |
| Portée | tables jusqu'à 60 km ; au-delà, 20 log de distance supplémentaire |

Les tables sont précalculées au chargement du scénario (écran de chargement « Océan et tables sonar ») : aucune propagation n'est calculée pendant la simulation.

:::attention
La propagation utilise la saison, pas le mois exact : un scénario du 28 février utilise le profil de janvier, un scénario du 1er mars celui d'avril. Le choix d'immersion des sous-marins (3.4) lit, lui, la couche du mois exact.
:::

**La couche.** STORM appelle profondeur de couche la profondeur, cherchée dans les 400 premiers mètres, où la célérité du son est maximale. Il n'y a pas de couche si ce maximum est en surface (célérité décroissante dès la surface), à moins de 5 m, ou s'il touche le fond (eau mélangée jusqu'au fond). Sous la couche, le son se courbe vers le bas et s'éloigne des sonars de coque placés au-dessus.

### 3.3.3 Le bruit

**Bruit ambiant.** Il additionne :
- le bruit de vent, selon l'état de la mer (courbes de Knudsen : 44,5 dB à 1 kHz par mer calme, 64,5 par mer 3, 70 par mer 6, décroissant de 17 dB par décade au-dessus de 1 kHz, à peu près plat sous 500 Hz) ;
- le bruit de trafic maritime sous 1 kHz, selon le bassin (courbes de Wenz) : 75 dB à 100 Hz en Baltique (trafic intense), 70 dB en mer Noire, 65 dB en haute mer (hypothèses STORM pour les deux derniers), décroissant de 20 dB par décade.

L'état de la mer retenu est celui du milieu du trajet. Une mer forte rend tous les sonars passifs plus sourds, surtout en moyennes et hautes fréquences.

**Bruit propre du porteur.** Il s'ajoute au bruit ambiant :

| Antenne | Bruit propre (niveau spectral) | Effet de la vitesse |
|---|---|---|
| Coque ou étrave (navire ou sous-marin) | 55 dB à 5 kt | + 20 log(vitesse/5 kt) au-dessus de 5 kt |
| Antenne remorquée | 45 dB | aucun |
| Antenne à immersion variable | 48 dB | aucun |
| Sonar trempé | 40 dB | aucun |
| Antenne fixe | 40 dB | aucun |

:::conseil
**Écouter, c'est ralentir.** Une frégate qui patrouille à 10 kt ajoute 6 dB à son bruit propre de coque ; à 20 kt, 12 dB. Une patrouille anti-sous-marine avance à environ 10 kt (3.6) ; pour une écoute fine au sonar de coque, ralentissez encore. L'antenne remorquée n'est pas pénalisée par la vitesse dans STORM.
:::

### 3.3.4 Les antennes

Les caractéristiques des sonars que la base ne publie pas (gain d'antenne, seuils de reconnaissance) viennent de gabarits par type, tirés des ordres de grandeur des manuels (estimations). Le niveau d'émission d'un sonar actif est une donnée de la base quand elle est publiée, sinon 220 dB (milieu de la plage des sonars de coque moyenne fréquence) pour un sonar de coque et 217 dB pour un sonar trempé (environ 18 dB de moins qu'un sonar de navire de surface, selon la Marine américaine). La portée maximale est un plafond (donnée de la base, sinon 30 km pour une antenne de coque ou trempée, 60 km pour une antenne remorquée) ; en deçà, c'est la physique qui décide.

| Type | Bandes écoutées | Bande active | Gain d'antenne | Seuil passif / actif | Immersion de l'antenne |
|---|---|---|---|---|---|
| Coque, étrave, sous-marin | basses et moyennes | moyennes (7,5 kHz) | 18 dB | 6 / 12 dB | 5 m sous un navire ; immersion du sous-marin |
| Remorquée (passive) | très basses et basses | — | 20 dB | 0 dB | publiée (au plus 120 m), sinon 60 m |
| Immersion variable | basses et moyennes | moyennes | 18 dB | 3 / 10 dB | publiée (au plus 150 m), sinon 50 m |
| Trempée (hélicoptère) | moyennes et hautes | moyennes | 15 dB | 6 / 12 dB | publiée (au plus 150 m), sinon 50 m |
| Fixe | très basses et basses | — | 25 dB | 0 dB | 80 m |

Chaque sonar actif de coque ou trempé de la base est livré avec son mode d'écoute, qui apparaît comme un second capteur « (écoute) ». La base actuelle ne contient ni antenne à immersion variable ni antenne fixe ; le moteur sait les simuler si un scénario les introduit.

L'antenne est toujours ramenée au-dessus du fond : dans 40 m d'eau, une antenne remorquée réglée à 60 m écoute à 39,5 m.

:::fiche Écoute passive
**Déclenchement** : permanent pour tout sonar passif d'un navire, d'un sous-marin, ou d'un hélicoptère qui trempe ; à la cadence de balayage du capteur.
**Ce que fait l'unité** : elle calcule l'excès de signal dans chaque bande qu'elle écoute contre les navires et sous-marins ennemis à portée, et peut obtenir un relèvement. Les relèvements successifs alimentent l'analyse du mouvement de la cible du tableau tactique : la position d'un contact passif ne se précise que si plusieurs capteurs le relèvent ou si l'observateur manœuvre.
**Valeurs** : voir les tableaux de 3.3.3 et 3.3.4 ; précision du relèvement : donnée de la base, bornée entre 1° et 5° (2° par défaut).
**Réglage** : aucun. Les capteurs passifs ne sont jamais coupés par le contrôle des émissions.
**IA** : identique.
**Journal** : aucune ligne ; le contact apparaît dans la fenêtre Contacts, avec « relèvement {0}° seul : position inconnue, l'observateur doit manœuvrer » tant que la position n'est pas résolue.
**Limites** : pas de raies tonales, pas d'analyse spectrale permettant de classer la cible ; pas de zones de convergence (propagation au-delà de 60 km approximée).
:::

:::fiche Émission active
**Déclenchement** : un sonar actif allumé. Les sonars actifs ne fonctionnent qu'au niveau d'émissions « tout actif ».
**Ce que fait l'unité** : elle obtient une position (et non un simple relèvement) des navires et sous-marins dont l'écho dépasse le bruit dans la bande du récepteur. L'indice de cible dépend de l'aspect présenté (avant, travers, arrière).
**Valeurs** : niveau d'émission (donnée de la base, sinon 220 dB, 217 dB pour un sonar trempé) ; bande du récepteur de 500 Hz ; indice de cible (donnée de la base par aspect).
**Réglage** : contrôle des émissions de l'unité, de sa formation, de sa mission ou du camp (fenêtre « Doctrine et ROE », ligne « Émissions » de la fiche) : « silence », « navigation », « radars », « tout actif ». Par défaut, les navires sont en « radars » (sonar actif coupé) et les sous-marins en « silence ».
**IA** : l'IA suit les mêmes niveaux d'émission.
**Journal** : aucune ligne.
**Réverbération** : l'écho est comparé au bruit **et** à la réverbération de la même impulsion sur le fond (fond à moins de 200 m) ou sur la surface : en mer peu profonde comme la Baltique, un sonar actif est limité par elle à longue distance, et une impulsion plus forte y gagne moins qu'en eau profonde.
**Interception** : les impulsions d'un sonar actif s'entendent bien plus loin que leur écho (perte sur un seul trajet) : tout sonar passif adverse à portée qui écoute la bande de l'impulsion (ou une bande voisine, avec 15 dB de perte) relève un gisement sur l'émetteur. Émettre au sonar actif, c'est se dévoiler. Il en va de même pour le sonar trempé d'un hélicoptère, tant qu'il est descendu (vol stationnaire bas) et émet : l'hélicoptère est alors relevé par l'impulsion de son transducteur, pas par son bruit.
**Limites** : un navire privé d'énergie éteint ses sonars actifs ; l'interception des impulsions d'un sonar trempé n'est pas modélisée.
:::

### 3.3.5 Bruit rayonné des sous-marins

La base ne publie aucun niveau de bruit rayonné pour les sous-marins ni pour les drones sous-marins. STORM l'**estime** selon l'installation propulsive en service, la vitesse et, pour un nucléaire, la génération et l'immersion :

- un **plancher de machines**, qui ne dépend pas de la vitesse ;
- un **bruit d'hélice et d'écoulement** qui croît comme la puissance cinquième de la vitesse et égale le plancher sur batterie à 5,9 kt ;
- une décroissance de 20 dB par décade de fréquence (modèle de Miasnikov d'après Urick), le même niveau sur tous les aspects.

| Installation en service | Plancher à 1 kHz | À 200 Hz | Commentaire |
|---|---|---|---|
| Batterie (ou anaérobie) | 90 dB | 104 dB | sous-marin classique silencieux des années 1980 |
| Diesels (surface, schnorchel) | 110 dB | 124 dB | « acoustiquement très bruyants » : +20 dB, ordre de grandeur |
| Réacteur nucléaire, génération ancienne | 109,5 dB | 123,5 dB | entrée en service avant 1980 |
| Réacteur nucléaire, génération intermédiaire | 99,5 dB | 113,5 dB | entrée en service de 1980 à 1996 |
| Réacteur nucléaire, génération récente | 89,5 dB | 103,5 dB | entrée en service à partir de 1997 |

| Vitesse | Excès sur le plancher (batterie) |
|---|---|
| 3 kt | + 0,1 dB |
| 5,9 kt | + 3 dB |
| 8 kt | + 7,5 dB |
| 12 kt | + 15 dB |

**Sous-marins nucléaires.** Le réacteur et ses pompes de refroidissement tournent en permanence ; le plancher dépend de la génération acoustique de la classe, déduite de son année d'entrée en service (année inconnue : génération intermédiaire). Les trois niveaux sont espacés de 10 dB à l'intérieur de l'écart entre les modèles « bruyant », « silencieux » et « très silencieux » de Miasnikov (1994). Exemples : Rubis, Trafalgar, Akula, Los Angeles améliorés en génération intermédiaire ; Triomphant, Astute, Suffren, Virginia, Seawolf, Iassen, Boreï en génération récente.

**Cavitation (sous-marins nucléaires).** Au-delà d'une vitesse critique, l'hélice cavite et le bruit rayonné augmente de 15 dB sur toutes les bandes, progressivement sur 1,5 kt. La vitesse critique croît avec l'immersion comme la racine de la pression statique : v_c = v_c0 × √(1 + immersion / 10,3 m).

| Génération | v_c0 (surface) | À 18 m | À 100 m | À 300 m |
|---|---|---|---|---|
| Ancienne | 4 kt | 6,6 kt | 13,1 kt | 22,0 kt |
| Intermédiaire | 6 kt | 9,9 kt | 19,6 kt | 32,9 kt |
| Récente | 8 kt | 13,3 kt | 26,2 kt | 43,9 kt |

Un sous-marin nucléaire qui veut rester discret à vitesse élevée descend donc : la même vitesse, inaudible à 300 m, peut le trahir près de la surface. Les sous-marins classiques (batterie, anaérobie, diesels) n'ont pas de terme de cavitation.

**Drones sous-marins.** Un drone sous-marin (moteur électrique, petite hélice) rayonne un bruit qui dépend de sa longueur L et de sa vitesse v : 85 dB à 1 kHz pour un engin de 1 m à 3 kt (5 dB sous le plancher d'un sous-marin classique sur batterie), + 10 log L (en mètres), + 50 log (v / 3 kt), avec la même pente en fréquence. En dessous de 1 kt, il garde le niveau de 1 kt ; à l'arrêt, il est silencieux. Un drone de 1,6 m à 3 kt n'est entendu par une antenne remorquée qu'à courte distance : une chance sur deux vers 500 à 800 m dans un essai en eau isotherme.

:::conseil
**Ordres de grandeur.** Un sous-marin classique sur batterie à 4 kt, écouté par une antenne remorquée par mer 3 en Baltique, n'est entendu avec une chance sur deux qu'à quelques centaines de mètres : le trafic maritime et le vent couvrent son bruit. Le même bâtiment au schnorchel gagne une vingtaine de décibels et devient audible à plusieurs kilomètres. Un sous-marin nucléaire au ralenti se situe entre les deux, d'autant plus près du sous-marin sur batterie que sa génération est récente : à 5 kt et 100 m, dans un essai en eau isotherme, une antenne remorquée l'entend avec une chance sur deux vers 20 km (génération ancienne), 5 km (intermédiaire) ou 1 km (récente). Pour un sous-marin, la discrétion tient d'abord à l'installation qui tourne, ensuite à la vitesse.
:::

Les navires de surface gardent le bruit rayonné de leur fiche (estimation de la base par un modèle de bruit des navires) : une antenne remorquée entend typiquement un bâtiment de guerre à 30–40 km.

### 3.3.6 Les sonars aéroportés

:::fiche Sonar trempé
**Déclenchement** : un hélicoptère portant un sonar trempé reçoit l'ordre « Tremper le sonar ici » (clic droit sur la carte, l'hélicoptère seul sélectionné) ou une station de trempage de l'IA.
**Ce que fait l'unité** : il rejoint le point à pleine vitesse ; à moins de 300 m, il s'arrête et descend à 30 m. Son sonar (actif et écoute) ne fonctionne que tant qu'il est en vol stationnaire bas : moins de 150 m de hauteur et moins de 2,5 m/s. Il reste en station jusqu'au prochain ordre.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Distance d'arrêt sur le point | 300 m (hypothèse STORM) |
| Hauteur de trempage | 30 m (hypothèse STORM) |
| Conditions de fonctionnement | hauteur ≤ 150 m, vitesse < 2,5 m/s (hypothèses STORM) |
| Immersion de l'antenne | donnée de la base (au plus 150 m), sinon 50 m |

**Réglage** : ordre manuel ; la fiche affiche « Sonar trempé : en immersion » ou « relevé ». La partie active suit le contrôle des émissions (« tout actif »).
**IA** : l'IA fait tremper jusqu'à deux hélicoptères autour de chaque patrouille anti-sous-marine (3.6, 3.7).
**Journal** : « Hélicoptère envoyé tremper son sonar » (notification à l'ordre).
**Limites** : pas de délai de descente ni de remontée du dôme ; pas de consommation particulière du vol stationnaire au-delà du modèle de vol ; tout autre ordre de route met fin au trempage.
:::

Les **bouées acoustiques** ne sont pas modélisées comme capteurs (elles n'existent que comme moyen de communication), pas plus que la **détection d'anomalie magnétique**. Les avions de patrouille maritime ne détectent donc un sous-marin en plongée que par d'autres unités.

### 3.3.7 Ce que les autres capteurs voient d'un sous-marin

Un sous-marin à plus de 2 m d'immersion est un objet **sous-marin** : radars, optiques et infrarouge ne le voient pas, même au périscope ou au schnorchel. Seuls les sonars le détectent, avec une exception : à 20 m ou moins (mâts levés), un sous-marin **qui émet** (radar, radio) est entendu par les détecteurs de radar adverses.

À l'inverse, un sous-marin à 20 m ou moins utilise ses radars, ses optiques et ses détecteurs de radar (mât levé, 2 m au-dessus de l'eau pour l'horizon). Plus profond, il ne garde que ses sonars : ni radar, ni détecteur de radar, ni radio.

### 3.3.8 Le sonar latéral

Le sonar latéral, porté par les drones sous-marins, ne cherche que des **mines posées sur le fond** ; il ne détecte jamais d'unités. Son fonctionnement est décrit avec la guerre des mines (3.5.6).

### 3.3.9 Limites

- Profil unique (milieu du trajet) : pas de front, pas de changement de masse d'eau le long du trajet.
- Fond partout de sable silteux : pas de fond rocheux ni vaseux pour la propagation.
- Réverbération simplifiée (une seule force de diffusion pour le fond, une pour la surface) ; pas d'interception des impulsions d'un sonar trempé.
- Pas de classification par le sonar seul (pas de signature tonale).
- Pas de bouées acoustiques ni de détection magnétique.
- Les gabarits d'antennes sont des estimations par type, pas des caractéristiques de chaque matériel.
- Pas de bruit d'écoulement sur l'antenne remorquée ni de limitation de vitesse de remorquage.
