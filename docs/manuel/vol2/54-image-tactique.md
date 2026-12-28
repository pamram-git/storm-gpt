## 5.4 L'image tactique

L'image tactique est ce que votre camp croit savoir de l'ennemi : une liste de **contacts**, chacun avec une position estimée, une zone d'incertitude, une vitesse, un cap et un niveau de connaissance. Elle est construite une fois par seconde à partir des seules détections, sans jamais consulter la position vraie des unités. C'est sur elle que vous donnez vos ordres, que vos unités tirent d'elles-mêmes et que l'IA planifie.

### 5.4.1 Une image par camp

Chaque camp a **une seule image**, alimentée par toutes ses unités. La détection d'une unité y entre :

- **immédiatement**, si le camp n'a aucun moyen de communication dans le scénario, ou si le réglage « Réseaux de commandement » est sur « désactivés » (partage parfait) ;
- sinon, **après le délai de transmission** du chemin de l'unité vers la racine du réseau de son camp, avec une erreur élargie (8.0.8) ;
- **jamais**, si l'unité est hors du réseau (isolée, en silence radio, ou sans aucun moyen de communication) : elle garde ce qu'elle a vu dans sa **mémoire locale** pendant 30 s, pour son propre usage (tir, réflexes), mais rien n'arrive à l'image du camp.

Les numéros de contact (« C12 ») sont propres à chaque camp et ne disent rien de l'objet réel. Un contact ne reçoit son numéro qu'une fois confirmé (5.4.2) : les numéros montrés se suivent, un par contact que vous avez pu voir. Les comptes rendus d'un objet détruit entre-temps, arrivés en retard par les réseaux, sont écartés.

### 5.4.2 Naissance d'un contact

Une fois par seconde, les détections de la seconde sont d'abord regroupées : le camp corrèle ses propres capteurs dans la seconde, et les positions mesurées d'un même objet sont moyennées en pondérant chacune par l'inverse de sa variance (la plus précise compte le plus). Les relèvements sont gardés à part.

Chaque groupe est ensuite **associé** au contact le plus proche, mesuré en unités de sa **porte** :

- la porte vaut 4 écarts types de la mesure et du contact réunis (une mesure correcte en sort une fois sur trois mille environ) ;
- seuls les contacts d'un milieu compatible sont candidats (un écho aérien n'est jamais associé à un contact de surface) ;
- un contact confirmé est préféré à un contact naissant ;
- la continuité des capteurs est respectée : le contact alimenté par le même objet dans la dernière demi-minute (2 minutes pour un avion), qu'il le nomme ou qu'il le compte parmi les objets fondus en lui (une colonne vue au radar), est repris d'office si la mesure tombe bien à l'intérieur de sa porte ;
- si la mesure d'un objet tombe **hors de la porte** du contact que cet objet alimentait, et que rien d'autre ne l'alimente dans la seconde, ce contact la prend quand même et repart d'elle (position remise sur la mesure, vitesse gardée ; pour un relèvement, le contact localisé depuis moins de 2 minutes n'est pas déplacé, un autre repart de ce relèvement) : le capteur suivait toujours l'objet, seule l'estimation l'avait perdu (un chasseur qui esquive entre deux passages du radar garde son numéro). Deux émetteurs entendus dans des directions distinctes restent deux contacts ;
- les objets vus séparément dans la même seconde (avions localisés, véhicules vus par des viseurs) se partagent les contacts en une seule affectation : les paires (objet, contact dans sa porte) sont prises par nombre d'avions décroissant puis par distance croissante ; un objet qui perd son contact le plus proche prend le suivant dans sa porte, et n'ouvre le sien que s'il n'en reste aucun.

Aucun contact dans la porte : un **nouveau contact** est ouvert. Il est **naissant** tant qu'il n'a pas été vu **trois fois** ; un contact naissant n'est montré ni à vous ni à l'IA, n'a pas encore de numéro, et il disparaît s'il n'est pas revu dans les 30 s (c'était du bruit ou un doublon). À la troisième détection, il est **confirmé**, reçoit le numéro suivant et apparaît.

### 5.4.3 Le filtrage

Un contact confirmé est suivi par un **filtre de Kalman** (position et vitesse sur chaque axe) :

- chaque seconde, il est **prédit** selon sa vitesse estimée, et son erreur croît selon l'accélération de manœuvre supposée de son milieu ;
- chaque position mesurée le **corrige**, d'autant plus que la mesure est précise par rapport à l'estimation ;
- un relèvement seul le corrige en travers de la ligne de visée tant qu'il a une position mesurée de moins de 2 minutes, sinon c'est la trajectographie qui reprend la main (5.2.4).

| Milieu | Accélération de manœuvre supposée | Vitesse maximale admise |
|---|---|---|
| Air | 15 m/s² | 650 m/s |
| Terre | 1,5 m/s² | 30 m/s |
| Surface et sous-marin | 0,3 m/s² | 20 m/s |

La vitesse estimée est bornée par la vitesse maximale admise du milieu : une mauvaise association ne peut pas lancer un contact à une vitesse absurde.

**L'erreur affichée.** La colonne Erreur et l'infobulle (« erreur ± … ») donnent le **rayon de la zone d'incertitude**, soit environ deux écarts types : la cible est dans ce cercle environ neuf fois sur dix.

### 5.4.4 Fusion et doublons

**Raids.** Des avions plus proches les uns des autres que les capteurs ne savent les séparer forment un seul contact, un **raid**, qui porte le nombre d'avions qu'il réunit (volume 1, 7.1.9). Deux avions localisés par le camp dans la même seconde sont mesurés comme un seul quand moins de 1,5 km les sépare, ou moins de 3 km s'ils étaient déjà dans le même contact : une paire à la limite ne se sépare pas et ne se rejoint pas à chaque seconde. La position du raid est la moyenne des leurs, pondérée par leur précision ; son niveau de classement, le meilleur des leurs. Quand un avion quitte le raid, le groupe le plus nombreux garde le numéro, et l'avion parti ouvre un nouveau contact.

**Contact aérien et avions couverts.** Un contact aérien localisé, d'une erreur inférieure à 5 km, ne suit que l'avion ou le raid qu'il couvre ; il ne passe à un autre avion que si celui-ci est dans sa porte (3 km au moins). Un contact plus imprécis est partagé, comme avant, par les avions qui tombent dans sa porte. Un relèvement venu d'un émetteur que le contact ne couvre pas ne le déplace pas et ne lui donne pas son objet.

**Avions rapides.** Le contact d'un avion rapide admet deux fois l'accélération ordinaire du milieu au-dessus de 400 m/s (à partir de 200 m/s, progressivement) : un chasseur qui vire à 1 500 km/h entre deux passages de radar garde son contact.

**Continuité des radars de veille.** Un radar de veille aérienne garde sa propre piste d'un avion pendant 2 minutes de balayages manqués (une demi-minute dans les autres milieux) : un avion à la limite de portée garde son numéro.

**Véhicules au sol.** Les viseurs optiques et thermiques séparent chaque véhicule (5.3.6) : quand deux véhicules vus par eux dans la même seconde choisiraient le même contact, le plus proche le garde et l'autre prend le contact suivant dans sa porte, ou ouvre le sien s'il n'y en a pas. Un radar peut en revanche fondre une colonne en un seul contact ; chaque véhicule y revient ensuite au contact où il a été mesuré en dernier.

**Contact perdu puis retrouvé.** Un contact qui n'est plus alimenté dérive sur sa dernière estimation, avec une erreur qui grandit. Quand un nouveau contact apparaît là où l'ancien serait arrivé s'il avait gardé son cap et sa vitesse (à moins de deux écarts types, erreur de l'ancien jusqu'à 60 km), les deux sont fusionnés : l'objet retrouvé reprend son ancien numéro. Les missiles tirés sur le contact abandonné passent au contact gardé.

**Doublons.** Une mesure qui tombe juste hors de la porte d'un contact en ouvre un second sur le même objet. STORM fusionne chaque seconde deux contacts localisés qui décrivent manifestement le même objet :

| Règle | Valeur |
|---|---|
| Deux contacts alimentés tous deux récemment | fusionnés s'ils sont à moins de 2 écarts types l'un de l'autre |
| L'un des deux n'est plus alimenté depuis 30 s (il dérive) | fusionnés dans la porte d'association (4 écarts types) |
| Vitesses | différence inférieure à 10 m/s ou à 25 % de la plus grande vitesse |
| Deux contacts terrestres alimentés tous deux | jamais fusionnés (deux véhicules côte à côte) |
| Numéro conservé | celui qui a le plus de détections (le plus petit numéro à égalité) |
| Position conservée | celle du contact alimenté le plus récemment |
| Niveau conservé | le meilleur des deux |

:::fiche Fusion des contacts
**Déclenchement** : chaque seconde, pour chaque camp.
**Ce que fait l'unité** : rien : l'état-major du camp regroupe, associe, filtre et fusionne.
**Valeurs** : porte d'association 4 écarts types ; confirmation à 3 détections ; abandon d'un contact naissant après 30 s ; fusion à 2 écarts types (4 pour un contact qui dérive) ; seuils de vitesse ci-dessus. Toutes sont des hypothèses STORM.
**Réglage** : aucun.
**IA** : identique : l'image de l'IA est fabriquée de la même façon.
**Journal** : aucun ; un doublon fusionné disparaît de la fenêtre Contacts.
**Limites** : pas d'association multi-hypothèses ; deux navires côte à côte avec de petites erreurs restent distincts, une formation serrée d'avions fait un raid.
:::

### 5.4.5 Classement et identification

Un contact a l'un de trois niveaux, affichés dans la colonne Classe :

| Niveau | Ce que le camp sait | Comment on l'atteint |
|---|---|---|
| **détecté** | qu'il y a quelque chose | toute détection |
| **classé** | son milieu (aérien, surface, sous-marin, terrestre) | trois détections par n'importe quel capteur sur au moins 20 s, ou un regard optique au-delà de la portée de classement, ou un détecteur d'émissions non précis |
| **identifié** | son type exact (nom de la plateforme) | un regard optique dans la portée de classement, un détecteur d'émissions précis, un radar NCTR dans ses conditions (5.1.8) |

Un contact ne redescend pas de niveau, sauf dans un cas : quand son objet est détruit et que le contact est repris par un autre objet d'un autre type (5.4.6).

:::attention
Un contact est montré après trois détections et classé quand ces détections couvrent au moins 20 s : un contact nouveau reste donc « détecté » quelques secondes à quelques dizaines de secondes, selon la cadence de ses capteurs, sauf si un détecteur d'émissions ou un regard optique le classe d'emblée. La colonne Type affiche alors le milieu (« aérien », « surface »…) pour un contact classé, le nom de la plateforme pour un contact identifié, « inconnu » sinon.
:::

**Règles d'engagement et classement.** En règles « restreintes », un tir automatique exige un contact **identifié**, ou un contact aérien jugé **hostile par l'IFF** (5.1.8). Un ordre d'attaque passe outre (voir le chapitre consacré aux armes et aux règles d'engagement).

### 5.4.6 Contacts perdus

Un contact que plus aucun capteur ne voit continue à vivre :

- pendant 30 s, il est prédit à sa vitesse estimée ;
- au-delà, il **dérive** : sa vitesse s'amortit de 2 % par seconde (elle est divisée par deux en une demi-minute environ) et son erreur continue de croître ;
- il est **abandonné** après **30 minutes** sans détection, ou dès que son rayon d'incertitude dépasse **100 km**.

La fenêtre Contacts grise les contacts vus il y a plus de 60 s ; leur colonne Âge passe de « actif » (moins de 5 s) aux secondes, puis aux minutes. La colonne Capteurs indique les capteurs du **dernier** balayage qui l'a vu ; l'infobulle affiche « aucun capteur à l'instant » quand aucun ne le voit en ce moment.

**Objet détruit.** Un contact retient les objets dont il a reçu la dernière détection du camp (jusqu'à 32) : une image radar au sol regroupe par exemple une colonne de véhicules en un seul contact. Quand l'objet suivi par un contact est détruit, le contact passe d'abord au plus proche de son estimation parmi les autres objets vivants qu'il retient et qui ne sont pas déjà l'objet d'un autre contact confirmé : le contact reste sur la colonne. S'il n'en retient aucun, un contact localisé passe au plus proche autre objet vivant, du milieu du contact, situé dans sa porte et qui n'est pas déjà l'objet d'un autre contact confirmé : deux véhicules ou deux avions proches ne faisaient qu'un contact, le survivant le garde (numéro, nombre de détections, estimation). Dans les deux cas, son identification ne reste que si le nouvel objet est du même type ; sinon le contact redevient « détecté ». Faute de candidat, le contact disparaît. Un contact sans position (relèvement seul) qui ne retient aucun autre objet vivant disparaît avec son objet.

:::fiche Vieillissement des contacts
**Déclenchement** : chaque seconde, pour chaque contact non vu.
**Ce que fait l'unité** : rien : le contact est prédit, puis dérive, puis est abandonné.
**Valeurs** : 30 s de prédiction pleine ; amortissement de 2 % par seconde ensuite ; abandon à 30 min ou 100 km d'erreur ; 30 s pour un contact naissant (hypothèses STORM).
**Réglage** : aucun.
**IA** : identique ; l'IA garde en outre sa propre mémoire des forces ennemies (30 min pour un aéronef, 6 h pour le reste) dans sa carte de situation, distincte de l'image.
**Journal** : aucun.
**Limites** : un contact perdu n'est pas recherché d'office ; la dérive ne tient pas compte des routes ni du relief.
:::

### 5.4.7 Les objectifs planifiés

Une installation fixe que votre renseignement a localisée avant le début du scénario est un **objectif planifié** : un contact identifié, d'une erreur de 50 m, qui ne bouge pas, ne vieillit jamais et est connu de toutes les unités du camp, sans besoin de liaison. Il disparaît seulement quand l'installation est détruite. Il garde sa position relevée et son objet : les relèvements d'autres émetteurs, recoupés près de lui, ne le déplacent pas et ne le renomment pas. Les frappes le visent avant les autres contacts de leur zone (2.3.6).

### 5.4.8 Ce que l'IA voit

L'IA lit **les mêmes contacts confirmés** que vous, avec les mêmes positions estimées et les mêmes erreurs. Elle ne connaît le type d'un contact que s'il est identifié. Elle réagit avec un **délai** qui dépend de sa difficulté : un nouveau contact n'entre dans sa situation qu'après 90 s (recrue), 30 s (vétéran) ou 5 s (expert) en moyenne, chaque délai étant tiré entre la moitié et une fois et demie de cette valeur. Le journal des décisions de l'IA écrit à chaque cycle : « {n} nouveau(x) contact(s) pris en compte dans la situation (délai de réaction moyen {s} s, niveau {niveau}). »

Les unités de l'IA engagent d'elles-mêmes selon les mêmes règles que les vôtres : une unité tire sur ce qu'elle a vu elle-même dans les 30 dernières secondes, ou sur un contact qu'elle reçoit par une liaison de qualité « image tactique » au moins (8.0.5).

### 5.4.9 Limites

- Pas d'association multi-hypothèses ni de suivi de groupe : une formation serrée fait un contact.
- Pas de fausses pistes : chaque contact correspond à un objet réel (ou à un objet détruit, brièvement).
- L'altitude d'un contact purement passif n'est pas estimée.
- L'image ne distingue pas ce que chaque unité sait : vous voyez l'image du camp entière, même quand une unité isolée ne la reçoit pas (8.0.8).
- Les produits du renseignement spatial n'entrent pas dans l'image tactique.
