# Espace et satellites

Depuis le lot P11, les satellites existent dans STORM : on voit passer ceux de son camp et, s'ils sont publics, ceux de l'adversaire. Pour l'instant (P11.3), on **observe** : orbites, passages au-dessus du théâtre, alertes. Le renseignement spatial (prises de vue, écoute), le brouillage GPS, les communications et l'alerte avancée viendront avec les lots suivants.

## Activer l'espace

- **Options › Options… › Réalisme › Espace (satellites)** : activé par défaut. Le réglage s'applique à la **prochaine** simulation. Désactivé, STORM ne calcule rien de spatial.
- Les orbites viennent des éléments publics (CelesTrak) ; les satellites militaires sans éléments publiés (CSO, SARah, CERES, KH-11, une partie des SAR-Lupe) volent sur une orbite de référence.

## Sur la carte

- **Affichage › Espace (satellites)** allume la couche. La carte passe alors en **globe** : dézoomez pour voir la Terre entière et les orbites. Les noms des pays et des villes y sont estompés pour laisser lire les satellites. Éteinte, la carte redevient plate, limitée au théâtre.
- Chaque satellite est un point à la couleur de son camp (gris : sans camp). Plein : il est au-dessus du théâtre en ce moment.
- Les **traces au sol** (pointillés) montrent les 10 dernières minutes et la révolution à venir.
- **Clic sur un satellite** : sa fiche s'ouvre dans la fenêtre « Fiche d'unité », et la carte montre
  - en gris, la **zone qu'il voit** à plus de 10° au-dessus de l'horizon ;
  - en jaune, la **bande qu'il couvre** pendant les 10 prochaines minutes, quand sa fauchée est connue.

## La fenêtre Espace

Menu **Fenêtres › Espace (satellites)**.

- **Familles** : Renseignement (optique, radar, écoute), Alerte avancée, Navigation, Télécoms. Par défaut, renseignement et alerte seulement ; le choix vaut aussi pour la carte.
- **Camp** : tous, bleu ou rouge.
- **Seulement sur la carte** (coché par défaut) : ne garder que les satellites qui voient la partie de la Terre affichée sur la carte, ou dont la trace la traverse. Décochez pour tout voir.
- **Frise** : une ligne par satellite, une barre par passage au-dessus du théâtre (plus de 10° d'élévation), d'une heure en arrière à 24 h devant ; le trait blanc est l'heure actuelle. Survolez une barre pour ses heures.
- **Liste** : système, camp, altitude, prochain passage. « en permanence » : un satellite géostationnaire toujours visible. ◆ : satellite sans élément public, inconnu de l'adversaire.
- Un clic sur une ligne sélectionne le satellite, ouvre sa fiche et centre la carte dessus.

## Les alertes

- Le **journal des engagements** annonce chaque passage d'un satellite de renseignement adverse **10 minutes avant** (filtre « Espace »).
- **Temps › Arrêts automatiques › Satellite adverse** met la simulation en pause à chaque alerte. Désactivé par défaut : il y en a plusieurs dizaines par jour.

## Ce que sait chaque camp

- Le catalogue public est connu des deux camps : l'adversaire prévoit les passages de vos satellites publics, comme vous les siens.
- Un satellite sans élément public n'est connu que de son camp. L'IA adverse ne le voit pas non plus.
- En **mode Ares**, on voit tout, des deux côtés.
