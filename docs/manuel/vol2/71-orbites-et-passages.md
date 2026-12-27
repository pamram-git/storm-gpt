## 7.1 Orbites et passages

Tout ce que fait un satellite dépend d'une seule question : où est-il, et le voit-on d'ici ? Ce sous-chapitre explique comment STORM place les satellites, ce qu'il appelle un **passage**, et comment vous suivez ces passages sur la carte et dans la fenêtre Espace.

### 7.1.1 Les orbites

Chaque satellite vole sur l'une de deux sortes d'orbites :

- **éléments orbitaux publics** : les éléments publiés par le catalogue public (CelesTrak), que vous avez téléchargés, à la date indiquée dans la fenêtre Espace (« Éléments orbitaux du … ») ; la position est calculée par le modèle de propagation de référence employé pour ces éléments (SGP4) ;
- **orbite de référence** : pour les satellites militaires dont les éléments ne sont pas publiés, et pour tous les satellites tant qu'aucune orbite publique n'a été téléchargée, la base donne le périgée, l'apogée, l'inclinaison et le nombre de plans du système ; STORM répartit les satellites régulièrement dans ces plans. Leur position est plausible, pas réelle.

**D'où viennent les éléments publics.** STORM ne les fournit pas : vous les téléchargez depuis CelesTrak (T. S. Kelso), soit quand STORM vous le propose au premier lancement, soit plus tard avec **Options › Espace › Mettre à jour les orbites** (volume 1, section 14.1.1). Le téléchargement est léger (environ 50 Ko) et ne peut pas être répété moins de deux heures après le précédent, à la demande de CelesTrak. Sans orbites téléchargées, STORM fonctionne hors connexion et tous les satellites volent sur leur orbite de référence ; la fenêtre Espace affiche alors « Orbites de référence STORM » au lieu de la date des éléments. Les orbites téléchargées valent pour les scénarios chargés ensuite ; une sauvegarde garde toujours les orbites de ses satellites, si bien qu'une partie reprise ou rejouée voit les mêmes passages, quelles que soient les orbites téléchargées depuis.

La position d'un satellite est une fonction pure de l'heure : rien n'est intégré pas à pas, et deux simulations lancées sur le même scénario voient les satellites exactement aux mêmes endroits.

:::fiche Orbite d'un satellite
**Déclenchement** : automatique, au chargement du scénario.
**Ce que fait l'unité** : le satellite suit son orbite sans jamais en changer. Si ses éléments publics datent de plus de 30 jours avant ou après la date du scénario, STORM le fait voler **sans freinage atmosphérique** : un satellite en service entretient son orbite, et un terme de freinage vieux d'un mois ne ferait que le faire redescendre à tort.
**Valeurs** : écart de 30 jours au-delà duquel le freinage est ignoré (hypothèse STORM) ; ellipsoïde terrestre WGS-84 pour les altitudes et les élévations.
**Réglage** : automatique. L'auteur du scénario choisit les systèmes de chaque camp.
**IA** : sans objet.
**Journal** : aucun ; la fenêtre Espace affiche la date des éléments (ou « Orbites de référence STORM ») et des notes sur les orbites de référence.
**Limites** : pas de manœuvre, pas de maintien à poste. Une orbite de référence ne reproduit pas l'orbite réelle du satellite : ses heures de passage sont fictives, même si leur fréquence est réaliste.
:::

### 7.1.2 Les passages au-dessus du théâtre

Un satellite est **au-dessus du théâtre** quand il est à plus de **10°** au-dessus de l'horizon, vu depuis le **point de référence** du théâtre. Ce point est fixé par l'auteur du scénario ; à défaut, c'est le centre des unités au début de la simulation.

:::fiche Calcul des passages
**Déclenchement** : au début de la simulation, puis chaque heure de temps simulé.
**Ce que fait l'unité** : STORM calcule, pour chaque satellite, les passages des **24 h à venir** : heure d'entrée au-dessus de 10°, heure de sortie (à 0,05 s près) et élévation maximale. Chaque heure, la fenêtre est prolongée pour garder toujours 24 h d'avance. Les passages terminés depuis plus de 48 h sont oubliés. Un satellite géostationnaire toujours visible a un passage « en permanence ».
**Valeurs** : élévation minimale 10° ; horizon de 24 h ; prolongation chaque heure ; mémoire de 48 h (hypothèses STORM).
**Réglage** : automatique.
**IA** : l'IA lit les mêmes passages, limités à ce que son camp connaît (7.0.4).
**Journal** : aucun directement ; voir l'alerte de passage (7.1.5).
**Limites** : un passage est défini pour le point de référence seul. Sur un théâtre très étendu, un satellite peut voir une unité éloignée de ce point sans être « au-dessus du théâtre », et inversement. Les fonctions qui visent un point précis (une prise de vue, l'écoute d'un émetteur, l'alerte avancée, la couverture d'un terminal) calculent, elles, la géométrie au point concerné. Le menu **Passages sur** de la fenêtre Espace (7.1.4) recalcule les passages sur la zone d'un objectif ; les alertes de votre camp suivent alors cette zone (7.1.5). L'IA surveille, en plus du point de référence, les zones de ses propres objectifs (7.6.2). L'élévation est calculée pour un observateur au niveau de la mer, sans masque du relief.
:::

:::attention
Le seuil de 10° sert aux passages, aux alertes et à la plupart des couvertures. Il ne suffit pas pour une prise de vue : un satellite optique doit monter à 45° au-dessus de la zone, un satellite radar à 35° (7.2). Un satellite peut donc passer au-dessus du théâtre sans pouvoir photographier votre objectif.
:::

### 7.1.3 Sur la carte

- **Affichage › Espace (satellites)** allume la couche. La carte passe alors en **globe** : dézoomez pour voir la Terre entière et les orbites. Les noms des pays et des villes sont estompés pour laisser lire les satellites. Couche éteinte, la carte redevient plate et limitée au théâtre.
- Chaque satellite est un point à la couleur de son camp (gris : sans camp). Le point est **plein** quand le satellite est au-dessus du théâtre en ce moment.
- Les **traces au sol** (pointillés) montrent les 10 dernières minutes et la révolution à venir.
- Un **clic sur un satellite** ouvre sa fiche dans la fenêtre « Fiche d'unité », et la carte montre en gris la **zone qu'il voit** à plus de 10° au-dessus de l'horizon et, en jaune, la **bande qu'il couvre** pendant les 10 prochaines minutes lorsque sa fauchée est connue.

### 7.1.4 La fenêtre Espace, onglet Satellites

Menu **Fenêtres › Espace (satellites)**.

- **Familles** : Renseignement (optique, radar, écoute, surveillance océanique), Alerte avancée, Navigation, Télécoms (militaires et constellations commerciales), Autres. Par défaut, renseignement et alerte seulement ; ce choix vaut aussi pour la carte.
- **Camp** : tous, bleu ou rouge.
- **Passages sur** (seulement si votre camp a des objectifs à zone) : « le point de référence du théâtre » par défaut, ou la zone d'un de vos objectifs. La frise et la liste montrent alors les passages au-dessus de 10° vus depuis le centre de cette zone ; le bandeau d'alerte, l'alerte de passage du journal, l'arrêt automatique et les sons suivent aussi cette zone (7.1.5). Le choix est retenu, même après le chargement d'une sauvegarde ; une nouvelle partie repart du point de référence.
- **Seulement sur la carte** (coché par défaut) : ne garder que les satellites dont la zone vue à plus de 10° touche la partie de la Terre affichée, ou dont la trace la traverse.
- **Frise** : une ligne par satellite, une barre par passage au-dessus du théâtre, d'une heure en arrière à 24 h devant ; le trait blanc est l'heure actuelle. Survolez une barre pour ses heures.
- **Liste** : satellite, système, camp, altitude, prochain passage, élévation maximale. « en permanence » désigne un satellite géostationnaire toujours visible ; ◆ marque un satellite sans élément public, inconnu de l'adversaire.
- En tête de fenêtre, un bandeau compte les passages de renseignement adverse imminents (dans les 10 minutes) ou en cours.
- Un clic sur une ligne sélectionne le satellite, ouvre sa fiche et centre la carte dessus.

La **fiche d'un satellite** donne son système (nombre en service, nombre à éléments publics, nombre de plans), sa position et son altitude, sa période et son inclinaison, le périgée et l'apogée de référence, le rayon de la zone qu'il voit à plus de 10°, sa résolution au sol et sa fauchée pour un satellite d'imagerie, la nature de ses éléments orbitaux (publics, connus des deux camps ; non publiés, inconnus de l'adversaire), puis ses passages au-dessus du théâtre.

### 7.1.5 L'alerte de passage

:::fiche Alerte de passage d'un satellite adverse
**Déclenchement** : un passage au-dessus du théâtre d'un satellite de **renseignement** (optique, radar, écoute électronique ou surveillance océanique) d'un autre camp, connu de votre camp, commence dans 10 minutes. Le passage est celui du point de référence ou, si vous avez choisi une zone dans **Passages sur** (7.1.4), celui de cette zone.
**Ce que fait l'unité** : rien par elle-même ; le journal l'annonce et, si vous l'avez demandé, la simulation se met en pause. Un passage qui commence moins de 10 minutes après le début de la simulation est annoncé dès le début.
**Valeurs** : préavis de 10 minutes (hypothèse STORM).
**Réglage** : **Temps › Arrêts automatiques › Satellite adverse** met la simulation en pause à chaque alerte. Désactivé par défaut : il y a plusieurs dizaines de passages par jour.
**IA** : l'IA se cache pendant les passages sur le point de référence et sur les zones de ses objectifs, avec un préavis plus court (7.6.2).
**Journal** :
- Journal des engagements, filtre Espace : « Satellite adverse {0} ({1}) au-dessus du théâtre de {2} à {3} UTC, élévation max. {4}° » — {1} est la catégorie (satellite optique, satellite radar, satellite d'écoute électronique, satellite de surveillance océanique) ;
- arrêt automatique : « Satellite adverse {0} au-dessus du théâtre dans {1} min » ;
- en mode Ares, le journal écrit « Satellite bleu … » ou « Satellite rouge … » au lieu de « Satellite adverse … ».
**Limites** : aucune alerte pour les satellites adverses sans élément public. Les satellites d'alerte avancée, de navigation et de télécommunications ne sont jamais annoncés. Avec une zone choisie, les passages sur le point de référence qui ne survolent pas cette zone ne sont plus annoncés ; le journal garde le texte « au-dessus du théâtre ».
:::

:::conseil
Pour faire passer une colonne inaperçue, ouvrez la frise de la fenêtre Espace avec la famille Renseignement seule et le camp adverse : les trous entre les barres sont vos fenêtres de mouvement. Pensez aux satellites radar, qui voient de nuit et à travers les nuages, et aux satellites d'écoute, qui ne voient rien mais entendent vos radars.
:::
