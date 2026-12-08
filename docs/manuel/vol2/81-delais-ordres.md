## 8.1 Les délais d'ordres

Dans STORM, un ordre ne se téléporte pas : quand les délais d'ordres sont activés, il part du poste de commandement, suit le réseau jusqu'à l'unité, et l'échelon qui le reçoit met un certain temps à le mettre en œuvre. Ce sous-chapitre décrit ces délais, ce qui y échappe et comment les régler.

### 8.1.1 Les trois réglages

| Réglage | Délai d'un ordre |
|---|---|
| **aucun** | aucun : l'ordre est appliqué au pas suivant |
| **simplifiés** | le délai de transmission du chemin de la racine du réseau (le poste de commandement) jusqu'à l'unité |
| **réalistes** | ce délai de transmission, plus le temps de l'échelon qui exécute (8.1.3) |

Le réglage se choisit dans Options › Réalisme › « Délais d'ordres » : « selon le scénario », « aucun », « simplifiés », « réalistes ». « Selon le scénario » reprend le choix de l'auteur ; sans indication, c'est « aucun ». Comme le réglage des réseaux, il est fixé au lancement de la simulation et enregistré avec elle. La fiche d'unité rappelle le réglage en vigueur (« Délais d'ordres »).

Les délais d'ordres n'existent que si les réseaux sont actifs : avec « Réseaux de commandement : désactivés », tous les ordres sont immédiats.

### 8.1.2 Le délai de transmission

C'est le **délai du chemin** calculé pour l'unité dans le réseau de son camp (8.0.5) : la somme des délais des bonds entre la racine et l'unité, plus 30 s si l'unité appartient à un groupe hors du réseau principal. Il est affiché sur la fiche d'unité (« relié · {qualité} · {délai} s »).

| Exemple de chemin | Délai |
|---|---|
| Liaison de données quasi instantanée, un bond | 4 s |
| Deux bonds de liaison rapide | 24 s |
| Un bond de radio phonie | 60 s |
| Poste HF à latence normale (60 s partagés de part et d'autre du nœud), puis un bond phonie | 120 s |
| Compagnie sur son réseau phonie, hors du réseau principal | 30 s + ses bonds |

:::fiche Ordre retenu
**Déclenchement** : un ordre donné à une unité hors de portée du réseau de son camp (isolée, sous-marin profond, unité hors service), avec un réglage de délais autre que « aucun ».
**Ce que fait l'unité** : rien tant qu'elle est hors de portée. L'ordre est **retenu** ; chaque seconde, STORM vérifie si l'unité a rejoint le réseau, et l'envoie alors avec son délai du moment.
**Valeurs** : vérification toutes les secondes.
**Réglage** : « Délais d'ordres ».
**IA** : différent : un ordre de l'IA à une unité hors de portée est **perdu** ; le commandant voit qu'il n'a pas été exécuté et décide à nouveau au cycle suivant. L'IA vérifie d'ailleurs qu'une unité est joignable avant de lui confier certaines tâches (brouilleurs, contre-batterie, discrétion au passage des satellites).
**Journal** : fenêtre « Raisonnement de l'unité » : « {n} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. »
**Limites** : un ordre retenu est appliqué tel quel à son arrivée, même si la situation a changé ; il n'y a pas d'expiration.
:::

### 8.1.3 Le temps de l'échelon

En réglage « réalistes », s'ajoute le temps que met l'échelon destinataire à comprendre, préparer et lancer l'ordre :

| Destinataire | Temps ajouté |
|---|---|
| Formation de plus de 20 véhicules (bataillon) | 15 min |
| Formation de 6 à 20 véhicules (compagnie) | 5 min |
| Formation de 1 à 5 véhicules (section) | 2 min |
| Véhicule terrestre seul | 1 min |
| Aéronef, navire, sous-marin, autre unité seule | aucun |

Pour un ordre à une formation, le délai de transmission est celui du premier véhicule vivant de la formation.

:::fiche Délai d'un ordre
**Déclenchement** : tout ordre à une unité ou à une formation d'un camp relié, avec un réglage autre que « aucun ».
**Ce que fait l'unité** : elle exécute l'ordre quand il lui parvient : délai de transmission, plus le temps de l'échelon en réglage « réalistes », plus les délais cyber (8.1.5).
**Valeurs** : voir les tableaux ci-dessus (hypothèses STORM pour les temps d'échelon).
**Réglage** : Options › Réalisme › « Délais d'ordres » ; clé `delays` de la table `[[command]]` du scénario (`none`, `simplified`, `realistic`), avec le poste de commandement du camp (clé `post`).
**IA** : identique : les ordres de l'IA subissent les mêmes délais.
**Journal** : la fiche d'unité indique « ordre envoyé : appliqué à la reprise du temps si la simulation est en pause » ; l'ordre est journalisé quand il est appliqué.
**Limites** : le temps d'échelon ne dépend que de la taille de la formation, ni de sa nature ni de son entraînement ; un ordre en route ne peut pas être rattrapé ni annulé.
:::

### 8.1.4 Ce qui échappe aux délais

Tout ce qui relève de l'**état-major** est immédiat, quel que soit le réglage :

- définir, modifier ou annuler une mission, ses liens, sa planification, son plan de vol, sa logistique ;
- fixer les règles d'engagement du camp, d'un milieu, d'une mission ou d'une formation ;
- fixer une posture d'émission de niveau (camp, mission, formation) ;
- définir des objectifs.

Échappent aussi aux délais :
- les ordres donnés à une unité qui ne porte **aucun** moyen de communication (elle obéit comme si les réseaux n'existaient pas) ;
- tous les ordres d'un camp qui n'a aucun moyen dans le scénario ;
- les ordres programmés par le scénario.

Sont en revanche soumis aux délais : les ordres de mouvement, d'arrêt, d'altitude ou d'immersion, de tir, d'attaque, les règles d'engagement d'une unité, sa posture d'émission, son brouillage, son silence radio, et l'**affectation** d'une unité à une mission (2.0.5).

:::conseil
**Planifier en pause, déléguer aux missions.** Une mission bien définie conduit ses unités seconde après seconde, sans délai : seul l'ordre d'affectation voyage. En réglage « réalistes », préférez des missions et des itinéraires préparés à l'avance aux ordres de mouvement donnés au fil de l'eau, surtout pour les bataillons (15 min par ordre).
:::

### 8.1.5 Les délais dus aux opérations cyber

Quand le module de géopolitique est actif, deux effets cyber s'ajoutent au délai d'un ordre :

| Cause | Délai ajouté |
|---|---|
| Opération ennemie « brouillage du commandement » réussie contre votre camp, pendant sa durée | 5 min |
| Votre posture de défense cyber « renforcée » | 1 min |
| Votre posture de défense cyber « maximale » | 3 min |

Ces délais ne s'appliquent que lorsque les délais d'ordres sont activés. Les opérations cyber elles-mêmes sont décrites au chapitre consacré à la géopolitique.

### 8.1.6 Limites

- Pas de perte ni de déformation d'un ordre en route.
- Un ordre n'expire pas : un ordre retenu est appliqué tel quel au retour de la liaison.
- Le temps d'échelon ne concerne que les unités terrestres ; un navire ou un avion exécute un ordre dès qu'il lui parvient.
- Le délai d'une formation est celui de son premier véhicule vivant, non celui du plus mal relié.
