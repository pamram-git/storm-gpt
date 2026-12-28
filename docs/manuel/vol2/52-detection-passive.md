## 5.2 La détection passive des émissions

Un radar qui émet porte bien plus loin qu'il ne voit : son signal, qui n'a à faire que l'aller, est entendu par un récepteur passif à des distances où son propre écho serait imperceptible. STORM simule ces **détecteurs d'émissions** (désignés ESM dans l'interface : détecteurs de radar des avions, centrales d'écoute des navires, goniomètres terrestres) par un bilan de liaison à sens unique. Ils ne donnent qu'une **direction** ; la position vient de la trajectographie de l'image tactique.

### 5.2.1 Ce qu'un détecteur entend

| Source | Qui l'entend |
|---|---|
| Radar allumé (navire, aéronef en vol, unité au sol) | tout détecteur d'émissions |
| Brouilleur de radar allumé | tout détecteur d'émissions |
| Radio ou liaison de données qui vient d'émettre | seulement les détecteurs capables d'écouter les communications |
| Brouilleur de communications, brouilleur GNSS allumé | seulement les détecteurs capables d'écouter les communications |
| Liaison par fibre optique, sonar actif | personne |

Un détecteur **capable d'écouter les communications** est un détecteur dont la bande publiée descend à 500 MHz ou moins (centrales d'écoute de navires, goniomètres de communications). Les détecteurs d'alerte radar des avions, qui commencent plus haut, n'entendent que les radars et les brouilleurs de radar.

Le détecteur voit les milieux air, surface et terre ; il est soumis à l'horizon et au relief comme le radar (5.1.4, 5.1.5). Un sous-marin le garde à toute immersion (3.3.7).

### 5.2.2 Le bilan de liaison

Pour chaque émetteur de la cible, le moteur calcule la puissance reçue (en dBm) :

P reçue = P crête (dBm) + gain de l'antenne d'émission dans la direction du récepteur + 20 log(λ / 4πR)

et retient l'émetteur le plus fort. La **marge** est la différence entre cette puissance et la sensibilité du détecteur (donnée de la base, sinon −65 dBm, sensibilité maximale typique d'un détecteur d'alerte radar selon le manuel de guerre électronique de la Marine américaine, NAWCWD TP 8347). La probabilité d'interception par balayage croît linéairement de 0 à 1 entre une marge de −3 dB et une marge de +3 dB.

**Le lobe principal.** Une antenne tournante balaie tout l'horizon : son lobe principal passe sur le récepteur à chaque tour, et c'est son gain qui compte. Un radar de conduite de tir aéroporté ne balaie qu'un secteur de ±60° devant l'avion ; un récepteur hors de ce secteur ne reçoit que les lobes secondaires, 30 dB plus bas.

| Paramètre de l'émetteur | Origine |
|---|---|
| Puissance crête | donnée de la base, sinon gabarit par rôle (10 kW pour un radar aéroporté, 100 kW pour un radar de veille, 1 MW pour un radar de guet lointain) |
| Gain d'antenne | calculé d'après les ouvertures de faisceau ou le diamètre publiés (rendement 0,6), sinon 30 dBi relevé avec la fréquence |
| Fréquence | donnée de la base, sinon bande X pour un radar aéroporté, bande S pour les autres |
| Brouilleur de radar | sa puissance et son gain, en bande X, rayonnement sur tout l'horizon |
| Radio | puissance supposée (hypothèse STORM) : 50 W pour une radio tactique, 200 W pour une liaison de données, 400 W pour un poste HF, 1 W pour la radio de commande d'un drone FPV ; antenne omnidirectionnelle ; −20 dB pour un moyen à faible probabilité d'interception |

**Ordres de grandeur.** Un radar de veille de 100 kW et 33 dBi en bande S donne −38,5 dBm à 300 km : un détecteur de sensibilité −65 dBm l'entend avec certitude à n'importe quelle distance jusqu'à l'horizon. En pratique, **l'interception d'un radar n'est limitée que par l'horizon et par la portée maximale du détecteur**. Une radio de 50 W en VHF basse (60 MHz) s'entend à environ 50 km avec la même sensibilité ; un poste HF de 400 W, jusqu'à l'horizon.

:::fiche Interception d'un radar
**Déclenchement** : à chaque balayage d'un détecteur d'émissions, contre chaque unité ennemie dont un radar ou un brouilleur de radar est allumé, dans la portée maximale du détecteur et au-dessus de l'horizon.
**Ce que fait l'unité** : elle calcule la marge de l'émetteur le plus fort, tire au sort, et obtient un **relèvement** de la cible si le relief ne la masque pas. Si le détecteur identifie précisément les émetteurs (donnée de la base), la cible est **identifiée** (son type est connu) ; sinon elle est **classée**.
**Valeurs** : sensibilité (donnée de la base, sinon −65 dBm) ; certitude à +3 dB, rien sous −3 dB (hypothèse STORM) ; lobes secondaires −30 dB (hypothèse STORM) ; précision du relèvement : donnée de la base, au moins 1°.
**Réglage** : aucun. Un détecteur passif n'est jamais coupé par la posture d'émission.
**IA** : identique.
**Journal** : aucune ligne ; le contact apparaît avec « ESM » dans la colonne Capteurs, d'abord sous forme de relèvement.
**Limites** : pas d'analyse des impulsions ni de bibliothèque de menaces : un détecteur « précis » reconnaît tout émetteur ; pas d'interception des sonars actifs ; un détecteur ne distingue pas deux émetteurs du même relèvement ; entendus dans deux directions nettement différentes, ils font deux contacts.
:::

:::fiche Écoute des communications
**Déclenchement** : à chaque balayage d'un détecteur capable d'écouter les communications, contre chaque unité ennemie qui a émis à la radio dans les **10 dernières secondes**, ou dont un brouilleur de communications ou GNSS est allumé.
**Ce que fait l'unité** : elle calcule la marge du meilleur émetteur dont la bande recoupe la sienne, tire au sort et obtient un relèvement. Une radio est reconnue comme radio : le contact reste au niveau « détecté » par cette voie (si la même unité est aussi entendue au radar, le niveau de classement vient du radar).
**Valeurs** : puissances supposées du tableau ci-dessus ; fenêtre d'émission de 10 s (hypothèse STORM).
**Réglage** : réglage de réalisme « Réseaux de commandement » : seulement en mode « complets » (8.0.7).
**IA** : identique.
**Journal** : aucun.
**Limites** : le contenu des messages n'est pas exploité ; l'écoute HF obéit à l'horizon comme les autres bandes (pas de propagation ionosphérique pour l'interception).
:::

**Qui émet à la radio ?** Une unité reliée au réseau de son camp émet chaque fois qu'elle **transmet une détection** à son camp et chaque fois qu'elle **relaie** pour une autre unité. Une unité qui voit l'ennemi et le signale se fait donc entendre. Seul le **silence radio** (8.0.6) la rend muette : elle reçoit, mais ne transmet ni ne relaie.

### 5.2.3 Le relèvement

Une détection passive donne la **direction** de la cible depuis la position du capteur, entachée d'une erreur aléatoire (écart type : la précision du capteur). Elle ne donne ni la distance ni l'altitude.

Pour lisser le bruit, l'image tactique regroupe les relèvements successifs d'un **même observateur** : ceux pris à moins de 200 m et à moins de 15 s du précédent sont moyennés en un seul, dont l'erreur diminue comme la racine du nombre de relèvements moyennés (un pisteur de relèvement). Un contact garde au plus 80 relèvements moyennés, sur 20 minutes au plus.

Tant que la position n'est pas résolue :

- le contact est posé **sur son dernier relèvement**, à mi-portée du capteur (au plus 100 km), avec une zone d'incertitude aussi grande que cette distance supposée ;
- c'est une **position estimée** : l'étiquette et la colonne Erreur de la fenêtre Contacts l'indiquent (« position estimée »), et la vitesse n'est pas affichée ;
- l'infobulle affiche « position estimée (relèvement {0}°), non mesurée ; un aéronef ne peut être visé par un missile air-air qu'une fois sa position mesurée » ;
- la carte trace le dernier relèvement en **secteur**, de la largeur de son incertitude (deux écarts types de chaque côté, de 0,5° à 15°), qui s'estompe avec la distance, et jusqu'à trois relèvements plus anciens, pris à une minute d'intervalle, en pointillés fins (légende « Relèvement passif (direction seule) »).

Un avion ne tire pas de missile air-air sur un contact dont la position n'est pas mesurée, même sur ordre d'attaque (2.8).

### 5.2.4 La trajectographie

STORM calcule la position d'un contact passif par une **analyse du mouvement de la cible** sur les relèvements gardés (moindres carrés pseudo-linéaires, puis ajustement de vraisemblance maximale). Deux modèles sont essayés à chaque nouveau relèvement ; le meilleur est retenu.

| Modèle | Conditions | Usage typique |
|---|---|---|
| **Cible fixe** (recoupement) | relèvements des 10 dernières secondes, pris depuis au moins deux points distants de plus de 1 km | deux avions ou deux navires qui entendent le même radar |
| **Cible à vitesse constante** | au moins 6 relèvements couvrant au moins 3 minutes, et des observateurs qui s'écartent d'au moins 300 m d'une route droite à vitesse constante | un seul navire ou avion qui manœuvre |

Une solution n'est acceptée que si elle est cohérente :

- les relèvements s'ajustent à la solution (écart moyen de l'ordre de leur précision) ;
- la cible est devant le dernier relèvement, à moins de 1,5 fois la portée du capteur ;
- sa vitesse est inférieure à 400 m/s ;
- son erreur (deux écarts types, tirée de la covariance de la solution) est inférieure à 30 % de sa distance.

**L'erreur dit la géométrie.** Une branche rectiligne ne fixe pas la distance d'une cible mobile : elle pourrait être n'importe où sur la ligne de visée, avec la vitesse qui convient. C'est pourquoi la règle de manœuvre existe, et pourquoi l'erreur reste grande tant que la géométrie est pauvre. Deux capteurs bien espacés fixent une cible en quelques secondes.

Une fois la position résolue, un relèvement seul **corrige** la position en travers de la ligne de visée tant que le contact a eu une position mesurée (radar, optique, sonar actif) dans les 2 dernières minutes ; au-delà, c'est de nouveau la trajectographie qui décide.

:::fiche Trajectographie passive
**Déclenchement** : à chaque nouveau relèvement d'un contact sans position mesurée récente.
**Ce que fait l'unité** : rien : c'est l'état-major du camp qui calcule. Le contact passe de « relèvement » à une position avec une zone d'incertitude dès qu'une solution est acceptée ; sa vitesse et son cap deviennent visibles.
**Valeurs** : voir les deux tableaux ci-dessus (hypothèses STORM) ; maintien d'une position mesurée 2 min (hypothèse STORM).
**Réglage** : par vos manœuvres. Pour fixer un émetteur avec un seul porteur, faites-lui quitter sa route : un changement de cap de 30 à 60°, tenu quelques minutes, suffit en général.
**IA** : identique : l'image de l'IA est calculée de la même façon, mais ses unités ne manœuvrent pas exprès pour résoudre un contact passif.
**Journal** : aucun.
**Limites** : la cible est supposée fixe ou à vitesse constante : un émetteur qui manœuvre fausse la solution jusqu'à ce que les anciens relèvements sortent de la fenêtre ; pas d'estimation de l'altitude par les relèvements (un contact aérien purement passif est placé à l'altitude 0).
:::

:::conseil
**Chasser en silence.** Deux chasseurs radar coupé, espacés de 20 à 30 km, qui entendent le radar d'un avion de guet aérien ou d'une frégate en obtiennent une position en quelques secondes par recoupement. Le contact « identifié » par un détecteur précis peut être attaqué sans jamais allumer un radar, si l'arme le permet (missile antiradar, ou missile à autodirecteur actif tiré sur la position estimée).
:::

### 5.2.5 Limites

- Un détecteur ne mesure que la direction ; pas de mesure de distance par l'amplitude, pas de géolocalisation par différence de temps d'arrivée.
- Pas de bibliothèque de menaces ni d'erreur de classement : le classement dépend du seul niveau de précision du détecteur.
- Un sonar actif n'est jamais intercepté (3.3).
- L'écoute des radios suppose qu'elles émettent à chaque compte rendu : il n'y a pas de discipline d'émission plus fine que le silence radio.
- La sensibilité par défaut (−65 dBm) est généreuse : la quasi-totalité des radars sont entendus jusqu'à l'horizon.
