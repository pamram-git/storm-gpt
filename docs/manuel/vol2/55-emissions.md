## 5.5 Le contrôle des émissions

Tout ce qui rayonne se trahit : un radar allumé est entendu bien au-delà de sa propre portée (5.2), il attire les missiles antiradar, et une radio qui transmet se fait relever. Mais un camp qui se tait est aveugle. STORM vous laisse régler ce compromis unité par unité, par formation, par mission ou pour tout le camp, et prévoit quelques automatismes.

### 5.5.1 Les quatre postures d'émission

| Posture (bouton de la fiche) | Ce qui peut émettre | Usage |
|---|---|---|
| **silence** (« Silence ») | rien | sous-marin, embuscade, unité qui se cache |
| **navigation** (« Nav. ») | les radars de navigation seulement (radars de surface de 60 km au plus, aveugles aux aéronefs) | navire qui se fait discret sans renoncer à la sécurité de route |
| **radars** (« Radars ») | tous les radars ; sonars actifs coupés | veille normale d'un navire, d'un aéronef ou d'une batterie sol-air |
| **tout actif** (« Tout actif ») | tout, sonars actifs compris | chasse anti-sous-marine active |

Les **capteurs passifs** (détecteurs d'émissions, optique, infrarouge, sonars passifs) fonctionnent dans toutes les postures : la posture ne coupe que ce qui rayonne.

La posture ne concerne ni les **brouilleurs** (bouton « Brouillage » de la fiche, 8.2) ni la **radio** (bouton « Silence radio », 8.0.6), qui se règlent à part.

**Posture de départ.** Faute d'indication dans le scénario (clé `emcon` d'une unité ou d'une formation : `silence`, `navigation`, `radars`, `actif`) :

| Unité | Posture de départ |
|---|---|
| Sous-marin | silence |
| Unité terrestre sans radar de veille aérienne | silence |
| Toutes les autres (navires, aéronefs, batteries sol-air, radars terrestres) | radars |

### 5.5.2 Régler les émissions

**Unité par unité.** Ligne « Émissions » de la fiche d'unité, quatre boutons. L'ordre est transmis comme les autres ordres, avec les délais d'ordres (8.1).

**Par niveau.** Dans la fenêtre « Doctrine et ROE », vous fixez une posture pour le camp, une mission ou une formation. Le réglage est appliqué **aussitôt** à toutes les unités du niveau (c'est un travail d'état-major, sans délai d'ordre) ; une unité qui rejoint plus tard une mission dotée d'une posture la prend en arrivant. Le niveau le plus proche l'emporte : formation, puis mission, puis camp. La fiche d'unité rappelle la consigne en vigueur : « consigne : {posture} ({niveau}) ».

:::attention
Une posture de niveau est appliquée **au moment où vous la fixez** (et à l'arrivée dans une mission). Une unité que vous réglez ensuite une par une garde son réglage jusqu'au prochain changement de niveau. Retirer la posture d'une mission ou d'une formation ne remet pas ses unités dans leur état antérieur.
:::

:::fiche Posture d'émission
**Déclenchement** : ordre du joueur, réglage de niveau, arrivée dans une mission, ou automatisme (5.5.3).
**Ce que fait l'unité** : elle allume ou éteint chacun de ses capteurs émetteurs selon la posture : un radar de navigation reste allumé en « navigation » ; tout radar en « radars » ; les sonars actifs seulement en « tout actif ».
**Valeurs** : définition du radar de navigation : radar de surface, 60 km au plus, ne voyant pas les aéronefs.
**Réglage** : fiche d'unité (« Émissions ») ; fenêtre « Doctrine et ROE » ; clé `emcon` du scénario.
**IA** : les unités de l'IA gardent la posture de départ du scénario ; ses avions appliquent le silence par menace (5.5.3) et ses unités terrestres se taisent au passage des satellites adverses (5.5.4).
**Journal** : aucune ligne pour un ordre manuel.
**Limites** : pas de réglage capteur par capteur dans l'interface ; pas de secteur d'émission (un radar allumé rayonne sur tout son secteur) ; pas de radar en émission intermittente.
:::

### 5.5.3 Couper selon la menace

Les **avions** dotés d'un radar air peuvent couper d'eux-mêmes leurs radars quand ils se savent dans une menace (défense sol-air connue, chasse adverse à moins de 150 km, détecteur de radar adverse) et les rallumer pour tirer. Ce comportement, « Silence par menace », est décrit en détail au chapitre 2.5.6 avec ses seuils et ses lignes de journal. Il se règle dans la fenêtre « Doctrine et ROE » › Tactiques aériennes.

Les navires et les unités terrestres n'ont pas d'automatisme équivalent : leur posture ne change que par vos ordres (ou par ceux de l'IA).

### 5.5.4 Se taire au passage des satellites (IA)

Quand le domaine spatial est activé, l'IA connaît les passages des satellites d'observation et d'écoute adverses. Une minute avant un passage, ses **unités terrestres** sans mission, sans ordre d'attaque et sans contact ennemi à moins de 15 km **s'arrêtent et se taisent** : posture « silence » et silence radio. Elles reprennent leur route et leurs émissions 30 s après la fin du passage, ou plus tôt si elles reçoivent une mission ou entrent au contact.

| Difficulté | Discrétion au passage |
|---|---|
| Expert | à chaque passage |
| Vétéran | un passage sur deux |
| Recrue | jamais |

Journal des décisions : « Passage d'un satellite d'observation adverse : {n} unités terrestres s'arrêtent et se taisent (environ {min} min) », puis « Fin du passage : {n} unités reprennent leur route et leurs émissions ».

### 5.5.5 Conséquences d'une émission

| Ce qui émet | Conséquence |
|---|---|
| Radar allumé | relevé par tous les détecteurs d'émissions ennemis jusqu'à l'horizon (5.2), et identifié par les détecteurs précis ; cible possible pour les missiles **antiradar**, qui ne s'accrochent qu'à un radar allumé ; il déclenche la coupure des radars des avions ennemis qui le savent à portée (2.5.6) |
| Radar éteint | aucune détection radar ; une batterie sol-air dont **aucun** radar de veille aérienne n'est allumé n'a plus de canaux de conduite de tir : ses missiles à guidage semi-actif ou par commande ne partent plus (les missiles autoguidés infrarouges ou à radar actif restent utilisables) |
| Sonar actif (« tout actif ») | position des navires et sous-marins au lieu d'un relèvement (3.3) ; il **n'est pas intercepté** par l'adversaire |
| Brouilleur allumé | entendu comme un émetteur par les détecteurs d'émissions ; cible pour les missiles qui se guident sur le brouilleur (8.2) |
| Radio qui transmet | entendue pendant 10 s par les détecteurs capables d'écouter les communications (5.2.2) |

Un **missile antiradar** tiré sur un radar qui s'éteint perd sa cible : son autodirecteur ne trouve plus d'émetteur.

**Navire privé d'énergie.** Un navire dont les avaries coupent l'énergie éteint ses radars et ses sonars actifs ; il les rallume si l'énergie revient (3.2).

:::conseil
**Allumer tard, éteindre tôt.** Une frégate en posture « navigation » reste invisible aux détecteurs qui cherchent ses radars de veille, tout en entendant elle-même les radars ennemis. Gardez un piquet radar (avion de guet aérien, navire avancé) qui émet pour tout le groupe, et laissez les autres écouter : l'image tactique est partagée (8.0.8). Passez en « radars » quand la menace est confirmée ; une batterie sol-air ne peut tirer ses missiles semi-actifs que radar allumé.
:::

:::fiche Silence radio
**Déclenchement** : bouton « Silence radio » de la fiche d'unité (« Émettre » pour le lever) ; IA : passages de satellites adverses.
**Ce que fait l'unité** : elle reçoit toujours les ordres et l'image de son camp, mais ne transmet plus ses détections et ne relaie plus pour les autres. Les détecteurs ennemis capables d'écouter les communications ne l'entendent plus (sauf si l'un de ses brouilleurs est allumé). Ses propres détections restent dans sa mémoire locale (30 s).
**Valeurs** : sans objet.
**Réglage** : fiche d'unité ; le réseau est recalculé dans la seconde.
**IA** : voir 5.5.4.
**Journal** : aucun ; ligne « Réseau » de la fiche : « silence radio ».
**Limites** : une unité en silence radio qui était un relais coupe les unités qui passaient par elle (8.0.5) ; il n'y a pas de discipline intermédiaire (comptes rendus groupés, émissions brèves).
:::

### 5.5.6 Limites

- Pas de basse probabilité d'interception pour les radars ; une émission radar est entendue en entier ou pas du tout.
- Pas d'interception des sonars actifs.
- Pas de réglage capteur par capteur ; une posture concerne tous les émetteurs de l'unité.
- Les navires et unités terrestres n'adaptent pas d'eux-mêmes leur posture à la menace.
