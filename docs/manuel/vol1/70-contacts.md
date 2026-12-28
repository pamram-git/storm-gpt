# 7. Contacts

Vous ne voyez jamais l'adversaire tel qu'il est. La carte et les fenêtres montrent ce que votre camp en sait : des **contacts**, c'est-à-dire des objets que vos capteurs ont détectés, avec une position plus ou moins précise et une identité plus ou moins établie. Ce chapitre décrit comment ces contacts apparaissent à l'écran, comment lire la fenêtre **Contacts** et la fiche d'un contact identifié, et ce que change, à l'écran, chaque stade de classification.

Il ne dit pas comment un contact est obtenu, entretenu ou identifié : la portée des capteurs, la fusion des détections et le passage d'un stade à l'autre sont expliqués au volume 2, chapitre 5, et en particulier à la section 5.4 « L'image tactique ».

Chaque contact porte un **numéro** précédé de la lettre C : C1, C2, C19… Ce numéro le suit partout, sur la carte, dans la fenêtre Contacts, dans le journal des engagements, dans les arrêts automatiques (« nouveau contact C12 ») et dans les menus d'attaque. C'est par lui que vous désignez un contact. Les numéros se suivent : un contact reçoit le sien quand il apparaît, et un objet revu, ou vu par un autre capteur, garde normalement le même (volume 2, 5.4.2).

## 7.1 Les contacts sur la carte

### 7.1.1 Le symbole

Le symbole d'un contact suit la symbologie choisie dans **Affichage › Symboles**, NTDS ou APP-6 (chapitre 5, section 5.3), et il change à mesure que votre camp en apprend davantage :

| Ce que sait votre camp | Symbole affiché |
|---|---|
| Une présence, sans plus (**détecté**) | le symbole de l'inconnu, dans la couleur « inconnu » : ni le milieu ni l'appartenance ne sont établis |
| Le milieu (**classé**) | le symbole hostile du milieu : aérien, surface, sous-marin ou terrestre |
| Le matériel exact (**identifié**) | le symbole hostile propre à ce matériel, celui qu'aurait la même unité dans votre camp, aux couleurs de l'adversaire |

La taille du symbole suit le zoom : petit sur une carte éloignée, plein quand vous vous rapprochez. Les couleurs exactes dépendent du thème de carte ; la légende (section 5.8) rappelle toujours les couleurs ami, hostile et inconnu.

### 7.1.2 L'étiquette

À partir d'un zoom moyen, une étiquette apparaît sous le symbole. Elle commence par le numéro du contact, puis ajoute :

- le nom du matériel, dès que le contact est identifié : « C12 Su-35S (Flanker-E) » ;
- la mention « (position estimée) » pour un contact connu par sa seule direction (section 7.1.4) ;
- l'ancienneté de la dernière détection, entre parenthèses, quand elle dépasse trente secondes : « C5 (3 min) ».

La touche **\*** masque ou rétablit les étiquettes des contacts en même temps que les noms de vos unités (chapitre 5, section 5.3.3).

### 7.1.3 La zone d'incertitude

La position d'un contact est une estimation. Quand l'erreur estimée dépasse 200 mètres, la carte dessine autour du symbole un **cercle d'incertitude** : un contour en pointillés, à peine teinté à l'intérieur. Son rayon est l'erreur de position que la fenêtre Contacts affiche dans la colonne **Erreur**. Plus le cercle est grand, moins la position est sûre ; un contact suivi de près n'en a pas.

### 7.1.4 Le contact connu par son seul relèvement

Certains capteurs, comme les détecteurs d'émissions, donnent une direction sans distance. Tant que votre camp n'a pas pu calculer sa position, un tel contact n'a qu'une **position estimée** : son symbole, dessiné plus pâle, est posé sur le dernier relèvement, à une distance supposée, et son étiquette porte la mention « (position estimée) ». L'objet se trouve quelque part dans la direction mesurée, sans que la carte puisse dire à quelle distance.

La carte dessine ce relèvement sous la forme d'un **secteur** qui part de votre unité qui l'a capté : sa largeur est celle de l'incertitude du relèvement (de 0,5° à 15°), et sa teinte s'estompe avec la distance. Jusqu'à trois relèvements plus anciens, pris à une minute d'intervalle, sont tracés en pointillés très fins : quand votre unité se déplace, leurs croisements montrent où se trouve l'émetteur. L'infobulle le rappelle : « position estimée (relèvement 047°), non mesurée ; un aéronef ne peut être visé par un missile air-air qu'une fois sa position mesurée ».

:::conseil
Pour donner une position à un contact connu par relèvement, faites-le entendre par deux unités éloignées l'une de l'autre, ou faites manœuvrer l'unité qui l'entend : le volume 2 (section 5.2.4) explique ce calcul.
:::

![Un contact connu par son seul relèvement (Aérien 5) : le secteur qui part de l'avion d'écoute et s'estompe avec la distance, et le contact marqué « position estimée » avec l'âge de son relèvement](img/contact-bearing.webp)

### 7.1.5 Le contact qui vieillit

Un contact que plus aucun de vos capteurs ne détecte n'est pas effacé tout de suite. Il reste à sa dernière position estimée et s'**estompe** peu à peu : son symbole et son secteur de relèvement pâlissent au fil des minutes, jusqu'à ne garder qu'une faible opacité au bout d'une dizaine de minutes. Son étiquette affiche l'ancienneté de la dernière détection. Quand votre camp abandonne la piste, le contact disparaît de la carte et de la fenêtre Contacts.

:::attention
Un contact estompé indique où se trouvait l'objet lors de sa dernière détection, pas où il est maintenant. Un avion rapide a pu parcourir des dizaines de kilomètres depuis.
:::

### 7.1.6 Les contacts aériens en vue inclinée

Quand la carte est inclinée et que **Affichage › Avions en altitude (vue inclinée)** est cochée, les contacts aériens sont dessinés à leur altitude, reliés au sol par un fil léger, comme vos propres aéronefs (chapitre 5, section 5.5).

### 7.1.7 L'infobulle

Survoler un contact affiche une infobulle de trois lignes :

1. le titre « Contact C12 », suivi du stade de classification et, selon ce qui est connu, du nom du matériel ou du milieu : « Contact C12 — identifié : Su-35S (Flanker-E) », « Contact C7 — classé : surface ». Pour un contact pas encore identifié qui ne répond pas à l'interrogation d'identification, la ligne ajoute « hostile (IFF sans réponse) » ; pour un raid, le nombre d'avions (« 3 avions », section 7.1.9) ;
2. l'erreur de position, la vitesse en nœuds et le cap : « erreur ± 240 m · 477 kt · cap 340° » ; pour un contact connu par son seul relèvement, la phrase du relèvement (section 7.1.4) ;
3. les capteurs qui le suivent à cet instant (radar, ESM, visuel, IR, sonar passif, sonar actif), ou « aucun capteur à l'instant », puis l'ancienneté : « vu il y a 45 s ».

L'infobulle disparaît dès que le pointeur quitte le contact.

### 7.1.8 Cliquer sur un contact

Un clic sur un contact n'est jamais un ordre de déplacement, même si une de vos unités est sélectionnée.

Le clic ouvre la fenêtre **Fiche d'unité** et y affiche la fiche du contact (section 7.3) : une fiche complète pour un contact **identifié**, une fiche courte pour un contact qui ne l'est pas encore. La sélection de vos unités est levée. L'entrée **Fiche du contact** de son menu fait de même.

Le clic droit et l'appui long ouvrent les menus d'un contact, décrits au chapitre 6 (section 6.3.1).

### 7.1.9 Les raids

Des avions qui volent plus près les uns des autres que vos capteurs ne savent les séparer ne forment qu'un seul contact : un **raid**. L'infobulle, la fiche du contact et la colonne **Type** de la fenêtre Contacts donnent alors le nombre d'avions qu'il réunit : « 2 avions », « 3 avions », puis « 4+ avions ». Le nombre suit les avions qui rejoignent le raid ou le quittent ; un avion qui s'en écarte devient un nouveau contact. Les règles de ce regroupement sont au volume 2 (section 5.4.4).

Les marques qui apparaissent sous un contact que vos armes ont frappé (évaluation des coups) sont décrites au chapitre 8.

## 7.2 La fenêtre Contacts

### 7.2.1 Ouvrir la fenêtre

La fenêtre **Contacts** s'ouvre par **F3** ou par **Fenêtres › Contacts**. La touche **O** ouvre ensemble l'ordre de bataille et les contacts. Comme les autres fenêtres de STORM, elle se déplace, se redimensionne et se ferme librement (chapitre 3, section 3.5).

Son titre est suivi du nombre de contacts que votre camp tient à cet instant. La liste se met à jour toutes les secondes. Sans aucun contact, elle affiche « Aucun contact ».

![La fenêtre Contacts : six contacts aériens identifiés, triés par numéro ; les colonnes sont N° (No.), Type, Classe (Class), Vitesse · cap (Speed · heading), Erreur (Error), Capteurs (Sensors) et Âge (Age)](img/contacts.webp)

### 7.2.2 Les colonnes

| Colonne | Ce qu'elle affiche |
|---|---|
| **N°** | le numéro du contact (C1, C2…), dans une couleur qui suit son stade : gris pour un contact détecté, couleur « inconnu » pour un contact classé, couleur hostile pour un contact identifié |
| **Type** | le nom du matériel pour un contact identifié ; le milieu (aérien, surface, sous-marin, terrestre) pour un contact classé ; « inconnu » sinon ; pour un raid, le nombre d'avions (« · 3 avions ») |
| **Classe** | le stade de classification : « détecté », « classé » ou « identifié » (section 7.4) |
| **Vitesse · cap** | la vitesse estimée et le cap, par exemple « 477 kt · 340° » ; un tiret pour un contact immobile ou connu par son seul relèvement |
| **Erreur** | l'erreur estimée de la position, en mètres ou en kilomètres ; « position estimée » pour un contact sans position mesurée |
| **Capteurs** | les capteurs de votre camp qui le suivent à cet instant ; un tiret si aucun |
| **Âge** | « actif » quand le contact vient d'être mis à jour, sinon le temps écoulé depuis la dernière détection, en secondes puis en minutes |

Les vitesses suivent les unités de mesure choisies dans les Options (chapitre 17) : nœuds, kilomètres par heure ou miles par heure. En unités mixtes, la vitesse d'un contact terrestre s'affiche en kilomètres par heure, celle des autres en nœuds.

Une ligne dont la dernière détection remonte à plus d'une minute est affichée en plus pâle : le contact vieillit (section 7.1.5).

### 7.2.3 Trier la liste

À l'ouverture, la liste est triée par numéro croissant. Un clic sur le titre d'une colonne triable trie la liste sur cette colonne ; un second clic inverse l'ordre. Une petite flèche après le titre indique la colonne et le sens du tri.

Quatre colonnes sont triables :

- **N°** : par numéro de contact ;
- **Classe** : les contacts identifiés d'abord, puis les classés, puis les détectés (ou l'inverse au second clic) ;
- **Erreur** : des positions les plus sûres aux plus incertaines ;
- **Âge** : des contacts les plus frais aux plus anciens.

À valeur égale, les contacts restent rangés par numéro.

:::conseil
Triez par **Âge** pour repérer d'un coup d'œil les pistes que vos capteurs ne tiennent plus, ou par **Classe** pour faire remonter les contacts que vous pouvez désigner par leur nom.
:::

### 7.2.4 Agir depuis la liste

Un clic sur une ligne **centre la carte** sur le contact, en la rapprochant si elle était trop éloignée. Le clic ne sélectionne rien et n'ouvre pas de fiche : pour la fiche, cliquez ensuite sur le contact dans la carte ; pour l'attaquer, utilisez ses menus sur la carte (section 7.5).

La palette de commandes (**Ctrl+K**, chapitre 3, section 3.6) liste aussi les contacts : taper leur numéro ou le nom de leur matériel centre la carte sur eux.

## 7.3 La fiche d'un contact

### 7.3.1 Ce qui a une fiche

Tout contact a une fiche. Un clic sur lui dans la carte, ou l'entrée **Fiche du contact** de son menu, ouvre la fenêtre **Fiche d'unité** (**F2**) et y affiche sa fiche à la place de celle de vos unités (section 7.1.8). La fiche se rafraîchit d'elle-même tant que le contact reste suivi. Elle n'a ni onglets ni commandes : seule votre **posture** envers le contact s'y modifie.

- Un contact **identifié** a une fiche complète, décrite ci-dessous, parce que son matériel est connu.
- Un contact **détecté** ou **classé** a une fiche courte : son milieu, la mention « contact non identifié », le bandeau de sa piste, puis les lignes **Posture**, **Contact** (numéro, stade et milieu) et **Position**. Une note dit comment l'identifier : « Pour l'identifier, approchez un avion à moins de 5 km, à la même altitude : un contact vu de loin ou par en dessous reste classé. »

Si le contact est perdu, la fiche est remplacée par le message « Contact perdu ou plus identifié. » Sélectionner une de vos unités rend à la fenêtre sa fiche habituelle (chapitre 6, section 6.2).

### 7.3.2 L'en-tête et le bandeau de la piste

L'en-tête porte une vignette du matériel, son nom et la mention « contact identifié », suivie du nombre d'avions pour un raid (section 7.1.9). Quand la base a une photo du matériel, elle s'affiche sous l'en-tête, avec son auteur et sa licence, comme sur la fiche de vos unités (chapitre 6, section 6.2).

Sous l'en-tête, un **bandeau** en lecture seule résume ce que dit la piste :

| Case | Contenu |
|---|---|
| **Altitude** | pour un aéronef : l'altitude estimée et le niveau de vol (FL) ; **Immersion** pour un sous-marin en plongée ; **Classe** (le stade de classification) pour les autres |
| **Vitesse** et **Cap** | la vitesse et le cap estimés ; un tiret, avec la mention « position estimée », pour un contact connu par son seul relèvement |
| **Piste** | l'erreur de position (« ± 240 m ») et l'ancienneté de la dernière mise à jour (« vu il y a 12 s ») |

### 7.3.3 Le tableau

Le tableau donne, de haut en bas :

| Ligne | Contenu |
|---|---|
| **Posture** | votre attitude envers ce contact, modifiable ici (volume 2, 6.1.9) |
| **Type** | le nom du matériel, suivi des pays qui l'emploient |
| **Classe** | la classe du bâtiment ou du véhicule, quand la base en donne une |
| **Contact** | le numéro du contact |
| **Position** | la position estimée, en latitude et longitude |
| **Capteurs** | les capteurs que la base attribue à ce matériel, avec leur nature |
| **Armement** | les armes que la base attribue à ce matériel, avec leur nature |
| **Communications** | les moyens de communication du matériel |

Pour un véhicule terrestre, la fiche ajoute les caractéristiques publiées du véhicule : blindage, protections, conduite de tir, armes de tir direct.

Les noms des matériels, des capteurs et des armes sont des **liens** : un clic ouvre la fiche correspondante dans la fenêtre **Recherche dans la base** (**Ctrl+I**).

:::attention
Les capteurs, armes et communications de la fiche sont ceux que la base de matériels attribue à ce type d'unité. Ils ne disent pas ce que cette unité précise emporte, ce qui lui reste, ni ce qu'elle fait. La fiche d'un contact ne montre jamais les munitions en soute, la tâche, la mission ni les règles d'engagement de l'adversaire.
:::

### 7.3.4 Les dégâts constatés

Sous le tableau, le bloc **Dégâts constatés** dit ce que votre camp a pu observer des coups de ses propres armes sur ce contact, munitions et mines :

| Mention | Barre |
|---|---|
| aucun dégât constaté | aucune |
| touché, effet inconnu | barre aux trois quarts |
| endommagé | barre à moitié |
| détruit | barre pleine |

Quand des systèmes précis ont été vus touchés ou détruits, ils sont listés par groupe (**Propulsion**, **Capteurs**, **Armes**, **Commandement**), chacun suivi de « touché » ou « détruit ».

Une note au bas du bloc le rappelle : « Ce que votre camp a pu constater des coups de ses propres armes ; l'état réel de l'unité n'est pas connu. » Une unité adverse peut être plus ou moins atteinte que ne le dit sa fiche.

## 7.4 La classification affichée

L'interface connaît trois stades, dont les libellés apparaissent dans la colonne **Classe**, dans l'infobulle et dans la palette :

| Stade | Carte | Fenêtre Contacts | Fiche |
|---|---|---|---|
| **détecté** | symbole de l'inconnu, couleur « inconnu » ; étiquette réduite au numéro | numéro en gris, Type « inconnu » | aucune : « Contact non identifié : pas de fiche » |
| **classé** | symbole hostile du milieu | numéro dans la couleur « inconnu », Type = milieu | aucune |
| **identifié** | symbole hostile du matériel ; étiquette avec son nom | numéro dans la couleur hostile, Type = nom du matériel | fiche complète (section 7.3) |

Un contact peut aussi perdre son identification : le symbole et la ligne de la liste reviennent alors au stade inférieur, et sa fiche redevient la fiche courte d'un contact non identifié. Ce qui fait passer un contact d'un stade à l'autre relève du volume 2, section 5.4.

La mention « hostile (IFF sans réponse) », dans l'infobulle d'un contact détecté ou classé, signale un contact qui n'a pas répondu à l'interrogation d'identification ami-ennemi. Elle ne remplace pas l'identification : le contact garde son stade.

## 7.4 bis Les neutres

Un scénario peut placer des unités **neutres** (navires de commerce, forces d'un pays neutre). Elles forment un troisième camp passif :

- vos capteurs les voient comme n'importe quel contact (brouillard de guerre compris) ; une fois **identifié**, le contact prend le cadre neutre (carré vert, NTDS ou APP-6) et la mention « (neutre) » dans la fenêtre Contacts ; la légende de la carte porte une entrée « Neutre » ;
- aucune unité, ni la vôtre ni celles de l'IA, ne les engage d'elle-même, quelles que soient les règles d'engagement (hypothèse : les neutres s'annoncent par transpondeur et AIS) ; l'IA les ignore ;
- seul un ordre explicite (Attaquer, Tirer) tire sur un neutre ; avec la géopolitique active, ce tir compte comme une frappe sur un pays neutre (dépassement à tout niveau, chapitre 15) ;
- les neutres n'ont pas de commandant IA, suivent les ordres du scénario et ne tirent jamais ; leurs pertes ne comptent pour aucun camp.

Un missile ou une mine reste aveugle : un autodirecteur accroché sur le mauvais navire ou une mine posée sur une route commerciale peut toucher un neutre.

## 7.5 Agir sur un contact

Les contacts sont la cible de vos ordres d'attaque. Les gestes de l'interface sont décrits au chapitre 6, section 6.6 :

- **F1** avec le pointeur sur un contact, ou **Attaquer (N)** dans son menu contextuel ou radial, fait attaquer le contact par les unités sélectionnées ;
- **Maj+F1**, ou **Attaquer avec…**, choisit l'arme et la salve ;
- **Centrer**, dans les mêmes menus, centre la carte sur le contact ;
- quand la géopolitique est active, **Opération cyber** vise l'unité derrière le contact (chapitre 15).

Le bouton **Tirer** de la fiche d'une de vos unités liste aussi les contacts, du plus proche au plus éloigné, avec leur distance (chapitre 6, section 6.6).

Les règles qui autorisent vos unités à tirer d'elles-mêmes sur un contact, et le journal où s'inscrivent les tirs, sont décrits au chapitre 8. Ce que produisent les armes relève du volume 2, chapitre 6.
