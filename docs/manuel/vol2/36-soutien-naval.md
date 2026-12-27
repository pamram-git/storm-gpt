## 3.6 Soutien et missions navales

Ce chapitre réunit ce qui fait durer une force navale et ce qui l'organise : le ravitaillement à la mer, les pétroliers, les missions de patrouille de surface et anti-sous-marine, les hélicoptères à sonar trempé, l'escorte des transports et, vu du navire, le fonctionnement d'un pont d'envol.

### 3.6.1 Ravitaillement à la mer

Un **pétrolier**, au sens de STORM, est tout navire de votre camp qui porte une **cargaison de carburant** (donnée de la base : soutes de cargaison du bâtiment). Sa fiche affiche « Cargaison de carburant : {0} t ».

:::fiche Ravitaillement à couple
**Déclenchement** : sélectionnez les navires à ravitailler, puis clic droit sur le pétrolier : « Ravitailler {0} bâtiment(s) à couple ». La notification confirme « {0} bâtiment(s) vont se ravitailler sur {1} ». Seuls les navires de surface de la sélection sont envoyés. Le même ordre s'offre sur un ravitailleur qui ne porte que des munitions ; sa fiche affiche alors « Munitions à céder : {0} coup(s) ».
**Ce que fait l'unité** :
1. **Rejointe** : elle vise un poste à 60 m par le travers tribord du pétrolier (le deuxième receveur, bâbord ; les suivants attendent leur tour en file à 800 m sur l'arrière). Loin du poste (plus de 1,5 km), ou si le pétrolier est quasiment stoppé (moins de 2 kt), elle fait route droit sur le poste à pleine vitesse et ralentit à l'approche. Près du poste et le pétrolier faisant route, elle se cale sur la ligne du poste et règle sa vitesse sur celle du pétrolier, plus ou moins selon son avance ou son retard.
2. **Transfert** : dès qu'elle est à moins de 120 m du pétrolier et que celui-ci file 15 kt au plus, le carburant passe à 70 kg/s (environ 250 t/h, un poste de ravitaillement).
3. **Fin** : quand elle est pleine ou que la cargaison est vide, elle se dégage en gardant la route et la vitesse du pétrolier.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Poste | 60 m par le travers tribord |
| Distance de transfert | 120 m |
| Vitesse maximale du pétrolier | 15 kt |
| Pétrolier considéré stoppé | moins de 2 kt |
| Débit | 70 kg/s |

Hypothèses STORM.
**Réglage** : menu radial sur le pétrolier ; le pétrolier, lui, garde ses ordres (vous pouvez le faire filer en ligne droite à 12 kt pendant le transfert).
**IA** : l'IA ravitaille ses navires de surface sous 40 % de carburant et tient un pétrolier derrière chaque patrouille (3.6.2, 3.7).
**Munitions** : un ravitailleur peut aussi porter des munitions pour les autres (scénario : `supply = [{ weapon = "…", count = … }]` sur l'unité). À couple, un receveur de surface remplit, lanceur par lanceur, ceux d'une arme que porte le ravitailleur (navires compatibles : même arme), jusqu'à leur capacité ; la charge d'un lanceur passe d'un coup toutes les (masse des coups ÷ 8 kg/s) secondes (environ 30 t/h, hypothèse STORM). Un navire sans carburant à prendre se ravitaille alors en munitions seules ; le ravitaillement finit quand carburant et munitions sont faits. Journal : « {0} a reçu {1} {2} de {3} ». L'IA envoie aussi à couple un navire dont un lanceur est vide d'une arme portée par un ravitailleur du camp.
**Journal** : « {0} a reçu {1} t de carburant de {2} ».
**Limites** : ni vivres ni réserves des affûts et soutes (seuls les lanceurs sont remplis) ; un poste par bord (deux receveurs à la fois, les autres en attente sur l'arrière) ; pas d'effet de l'état de la mer sur le transfert. Le ravitaillement s'arrête si l'un des deux est perdu ou si le receveur reçoit un ordre de route (y compris l'esquive automatique d'une torpille).
:::

:::conseil
**Exemple.** Une frégate de 500 t de carburant tombée à 35 % doit embarquer 325 t : à 70 kg/s, il lui faut environ 77 minutes à couple. Faites filer le pétrolier en ligne droite à 10–12 kt, à l'écart des menaces, et ne donnez pas d'autre ordre de route à la frégate pendant ce temps.
:::

:::attention
Plusieurs navires envoyés sur le même pétrolier se rangent d'eux-mêmes : deux à couple, les autres en file sur l'arrière.
:::

### 3.6.2 Patrouilles de surface et anti-sous-marines

Deux missions navales se créent dans la fenêtre « Missions » ou par clic droit sur la carte (« Nouvelle mission ici ») : **patrouille de surface** et **patrouille anti-sous-marine**.

:::fiche Patrouille navale
**Déclenchement** : une mission de patrouille de surface ou anti-sous-marine active, avec des navires affectés.
**Ce que fait l'unité** : elle va de point en point dans la zone de mission : quatre points à 60 % du rayon, au nord, à l'est, au sud et à l'ouest du centre (ou, pour une zone tracée en polygone, un point à 60 % du chemin entre le centre et chaque sommet). Un point est atteint à moins de 3 km (ou de 30 % du rayon si la zone est petite).
**Valeurs** :

| Mission | Vitesse |
|---|---|
| Patrouille de surface | 9 m/s (≈ 17,5 kt), au plus la vitesse maximale |
| Patrouille anti-sous-marine | 5 m/s (≈ 9,7 kt), pour limiter le bruit propre des sonars de coque |

Hypothèses STORM.
**Réglage** : fenêtre « Missions » (zone, unités) ; règles d'engagement et émissions par la fenêtre « Doctrine et ROE » (une patrouille anti-sous-marine n'allume pas d'elle-même ses sonars actifs : passez-la en « tout actif » si vous le souhaitez).
**IA** : l'IA crée ses propres patrouilles ; elle y ajoute un pétrolier en station et, pour les patrouilles anti-sous-marines, des hélicoptères à sonar trempé (3.7). Elle n'y affecte ni pétroliers ni navires sans armes.
**Journal** : aucune ligne propre.
**Limites** : pas de formation de protection anti-sous-marine (écran) ni de zigzag ; chaque navire suit les mêmes points.
:::

### 3.6.3 Hélicoptères à sonar trempé

Le fonctionnement du sonar trempé est décrit en 3.3.6. En pratique :

- donnez l'ordre « Tremper le sonar ici » au point voulu ; l'hélicoptère s'y arrête et descend à 30 m ;
- il ne détecte rien en transit : le sonar ne marche qu'en stationnaire bas ;
- déplacez-le de station en station (un nouvel ordre « Tremper le sonar ici » à chaque fois) pour couvrir une zone ;
- surveillez son carburant : le stationnaire n'a pas de retour automatique particulier, c'est le seuil de retour (bingo) de l'appareil qui le ramène.

:::conseil
Autour d'un groupe, un anneau de stations à 15 km tenu par deux hélicoptères diamétralement opposés, changeant de station toutes les dix minutes, est la conduite que suit l'IA. Elle couvre la zone où un sous-marin se placerait pour tirer sur le groupe.
:::

### 3.6.4 Escorte des transports et convoyage

Vous escortez un transport en donnant à vos escorteurs des ordres de route qui le précèdent, ou par une patrouille sur sa route. Plus simplement, confiez le groupe à une **mission de convoyage**. L'IA, elle, a un comportement d'escorte automatique (3.7) : elle place ses escorteurs à 3 km devant le transport, étalés sur son avant, en choisissant d'abord des bâtiments anti-sous-marins si des sous-marins ennemis sont connus.

:::fiche Mission de convoyage
**Déclenchement** : fenêtre Missions, type « convoyage » (vitesse et seuil de pertes réglables) : appuyez au point de rassemblement, puis cliquez la destination ; dans le fichier du scénario, points de départ et d'arrivée et, au besoin, les points de l'itinéraire. Affectez-y les navires du convoi et leurs escorteurs.
**Ce que font les unités** :
- **Rôles** : les escorteurs sont ceux que le scénario désigne ; à défaut, les navires armés (armes contre la surface ou les sous-marins) qui ne portent pas de cargaison pour les autres. Les autres navires forment le convoi. Un groupe de navires tous armés forme le convoi sans escorte.
- **Rassemblement** : chaque navire du convoi rejoint sa place dans la formation au premier point ; quand tous y sont, le convoi part.
- **Route** : la formation (rangs de trois navires de front, 1 km d'intervalle) va de point en point jusqu'à la destination, à la vitesse de la mission, ou à celle du navire le plus lent si elle est plus basse.
- **Écran** : les escorteurs tiennent des postes régulièrement répartis sur un cercle autour du centre du convoi (le premier droit devant), à 4 km au-delà de la formation ; loin de leur poste, ils y vont à pleine vitesse, sinon à la vitesse du convoi plus 2 kt.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Vitesse commune | 1 à 40 kt (10 kt par défaut) |
| Seuil de pertes | 0 à 100 % (50 % par défaut) |
| Intervalle dans la formation | 1 km, trois navires de front |
| Rassemblement atteint à | 1,5 km de sa place |
| Rayon de l'écran | 4 km au-delà de la formation |

Hypothèses STORM.
**Fin** : réussie quand tous les navires du convoi encore à flot sont arrivés ; échouée dès que la part des navires du convoi perdus dépasse le seuil (avec 50 %, la perte d'un navire sur deux ne suffit pas, celle de deux sur trois si).
**Journal** : « Mission {0} : convoi arrivé, {1} navire(s) à destination, {2} perdu(s) sur {3} » ou « Mission {0} échouée : pertes du convoi au-delà du seuil (…) ». La carte trace l'itinéraire en tirets ; la fenêtre Missions montre « 3/4 navires, 1 perdu(s) ».
**IA** : avec l'option de doctrine `naval_missions`, l'IA met ses transports en route dans une mission de convoyage avec leurs escorteurs (3.7).
**Limites** : pas de zigzag ni de changement de route devant une menace ; un navire du convoi qui quitte la mission n'est pas compté comme perdu ; les escorteurs ne chassent pas d'eux-mêmes un contact (leurs règles d'engagement s'appliquent).
:::

### 3.6.5 Le pont d'envol vu du navire

Un navire doté d'un pont d'envol décrit dans la base (porte-avions, porte-hélicoptères d'assaut) est une **base qui se déplace**. Les règles d'emploi des aéronefs embarqués sont dans le chapitre aérien ; voici ce qui dépend du navire.

:::fiche Opérations du pont d'envol
**Déclenchement** : permanent pour un navire à pont d'envol portant des aéronefs.
**Ce que fait le navire** :
- **Base mobile** : la base de ses aéronefs est sa position du moment, à la hauteur du pont ; les appareils sur le pont se déplacent avec lui.
- **Catapultage** : un avion à voilure fixe ne décolle que lorsque les catapultes sont libres, un toutes les N secondes (intervalle de lancement du navire, donnée de la base : 30 s pour le Charles de Gaulle). Les hélicoptères décollent de leurs spots sans attendre.
- **Appontage** : un avion qui rentre tourne dans le circuit autour du navire (à moins de 10 km, en vitesse d'attente) et apponte quand le pont est libre, le moins pourvu en carburant d'abord, un toutes les 45 s, à moins de 3 km du navire. Lancements et appontages ne se chevauchent jamais. Les hélicoptères se posent sur leurs spots.
- **Pont fermé** : navire coulé, hors service, ou ayant perdu la moitié de ses points de dommage. Rien ne décolle ; les appareils qui rentrent vont vers un autre pont de leur camp, sinon vers la piste en service la plus proche, sinon tournent au-dessus du navire jusqu'à épuisement. Les appareils sur le pont d'un navire qui coule sont perdus avec lui.
- **État de la mer** : pas de catapultage ni d'appontage d'avion au-delà de la mer 6, ni d'hélicoptère au-delà de la mer 5 (au navire). Les appareils qui rentrent attendent au-dessus du navire que la mer se calme, ou se déroutent.
- **Soute** : le navire peut porter un stock de munitions (déclaré dans le scénario) ; ses appareils s'y réarment sur le pont comme sur une base aérienne.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Intervalle de lancement | donnée de la base |
| Intervalle d'appontage | 45 s (ordre de grandeur publié de l'US Navy) |
| Hauteur du pont | 20 m |
| Circuit / rayon d'appontage | 10 km / 3 km |
| Fermeture du pont | moitié des points de dommage perdus |
| Mer maximale | 6 (avions), 5 (hélicoptères) |

Hypothèses STORM sauf l'intervalle de lancement.
**Réglage** : automatique ; vitesse et cap du navire sont libres.
**IA** : identique pour ses porte-aéronefs.
**Journal** : voir le chapitre aérien.
**Limites** : le vent sur le pont n'est pas modélisé (le navire n'a pas besoin de se mettre face au vent) ; pas de limite de vitesse ni de cap pendant les opérations ; sans catapulte (tremplin ou pont plat), les décollages sont plus espacés et la masse au décollage est limitée (2.2.5).
:::

:::attention
Un porte-avions qui a perdu la moitié de ses points de dommage ferme son pont, même s'il reste rapide et à flot. Ses avions en vol doivent trouver un autre pont ou une piste : gardez une base de déroutement à portée de vos groupes aériens embarqués.
:::

### 3.6.6 Limites

- Munitions à la mer : lanceurs seulement (pas les réserves ni les soutes) ; pas de ravitaillement au port.
- Pas de ravitaillement en flèche (par l'arrière) ni par hélicoptère.
- Les patrouilles n'ont ni écran anti-sous-marin ni zigzag ; un convoi a un écran mais ne zigzague pas.
- Le vent sur le pont et l'orientation du navire pendant les opérations aériennes ne sont pas modélisés.
