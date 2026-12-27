# 13. Réseaux et délais d'ordres

Dans STORM, vos unités ne partagent ni ce qu'elles voient ni les ordres que vous leur donnez par magie : tout passe par leurs moyens de communication. Une unité reliée à son réseau verse ses détections dans l'image tactique de votre camp et reçoit vos ordres ; une unité isolée garde ce qu'elle voit pour elle et attend que la liaison revienne pour exécuter ce que vous lui demandez.

Ce chapitre montre où l'interface vous donne ces informations : la couche **Réseaux de communication** de la carte, les lignes **Réseau**, **Délais d'ordres**, **Communications** et **Brouillage** de la fiche d'unité, la fenêtre **Raisonnement de l'unité**, et les réglages de réalisme qui décident si tout cela joue. Il ne décrit pas le fonctionnement des liaisons : la façon dont un réseau se forme, la portée et la qualité des moyens, le calcul des délais et les effets du brouillage sont expliqués au volume 2, chapitre 8 (8.0 Réseaux, 8.1 Délais d'ordres, 8.2 Guerre électronique). Le brouillage de la navigation par satellite fait l'objet du chapitre 14.

| Où regarder | Ce que vous y lisez |
|---|---|
| Couche **Réseaux de communication** | les liaisons de votre camp, la racine du réseau, les unités isolées, vos brouilleurs en marche |
| Fiche d'unité, ligne **Réseau** | l'état de l'unité dans le réseau, la qualité et le délai de son chemin |
| Fiche d'unité, ligne **Délais d'ordres** | le niveau de délai en vigueur dans la simulation |
| Fiche d'unité, ligne **Communications** | les moyens de liaison de l'unité |
| Fiche d'unité, ligne **Brouillage** | l'état du brouilleur de l'unité et le bouton pour le changer |
| Fenêtre **Raisonnement de l'unité** (Shift+F10) | les ordres en attente de transmission |
| Options › **Réalisme** | le niveau de calcul des réseaux et des délais |

## 13.1 La couche Réseaux de communication

### 13.1.1 L'afficher

La couche s'allume et s'éteint par le menu **Affichage › Réseaux de communication** (une coche indique qu'elle est visible). Votre choix est conservé d'une session à l'autre. Le dessin est mis à jour toutes les deux secondes environ, que le temps tourne ou non.

Hors mode Ares, la couche ne montre que les réseaux de votre camp. En mode Ares (chapitre 10), elle montre aussi ceux de l'adversaire et ses brouilleurs en marche.

![La couche Réseaux de communication : un trait bleu relie un aéronef en patrouille au navire Sachsen ; il signale une liaison de données (image tactique)](img/nets.webp)

### 13.1.2 Les liaisons

Chaque unité reliée est jointe par un trait fin à l'unité par laquelle passe son chemin vers la racine du réseau. Le réseau se lit donc comme un arbre : en suivant les traits de proche en proche, vous remontez de n'importe quelle unité jusqu'à la racine. Les traits passent sous les symboles des unités.

La couleur et le dessin du trait donnent la qualité du chemin :

| Trait | Qualité du chemin | Ce que cela signifie à l'écran |
|---|---|---|
| gris, en tirets | position générale | liaison phonie seule : la légende l'appelle « Liaison phonie seule » |
| bleu, continu | image tactique | liaison de données |
| vert, continu | défense aérienne déportée, défense antimissile ou vidéo | liaison de données de qualité supérieure |

Les traits continus figurent dans la légende sous le nom « Liaison de données », les traits en tirets sous « Liaison phonie seule ». Comme toute la légende, ces lignes n'apparaissent que si la couche est allumée et qu'un trait de ce type est visible à l'écran (section 5.8). Ce que chaque qualité permet de partager est expliqué au volume 2, chapitre 8.

### 13.1.3 Les cercles : racine, unités isolées, brouilleurs

Trois sortes de cercles vides s'ajoutent aux traits :

| Cercle | Désigne |
|---|---|
| cercle blanc, trait épais, de taille moyenne | la **racine** du réseau, l'unité vers laquelle remontent tous les chemins |
| petit cercle rouge | une unité **isolée** : elle n'a aucun chemin vers la racine |
| grand cercle orange | une unité dont un **brouilleur** est en marche |

Avec les thèmes de carte graphite, ces couleurs sont adoucies : gris clair pour la racine, brique pour les unités isolées, ocre pour les brouilleurs.

:::attention
La légende de la carte ne décrit que les traits de la couche. Les trois cercles n'y figurent pas : retenez leur sens à partir du tableau ci-dessus.
:::

### 13.1.4 Quand rien n'est dessiné

Si la couche est allumée mais que la carte reste vide de traits, plusieurs cas sont possibles :

- les réseaux sont **désactivés** dans les options de la simulation en cours (section 13.4) : votre camp partage alors parfaitement son image et rien n'est à dessiner ;
- votre camp n'a pas de moyens de communication décrits : la fiche de ses unités indique « partage parfait » ;
- toutes vos unités sont isolées ou en silence radio : vous ne voyez alors que des cercles rouges.

## 13.2 L'état d'une unité dans sa fiche

La fiche d'unité (F2, section 6.2) donne les communications d'une unité en quatre lignes, réparties dans ses onglets : **Réseau** et **Délais d'ordres** sous **Situation**, **Communications** sous **Matériel**, **Brouillage** sous **Tactique**. Elles n'apparaissent que si l'unité a des moyens de communication décrits.

### 13.2.1 La ligne Réseau

La ligne **Réseau** donne l'état de l'unité, en quatre mots possibles :

| Texte affiché | Signification |
|---|---|
| **relié · racine du réseau** | l'unité est la racine de son réseau |
| **relié · qualité · N s · par X** | l'unité est reliée ; la qualité de son chemin (position générale, image tactique, défense aérienne déportée, défense antimissile, vidéo), le délai de ce chemin en secondes, puis le nom de l'unité suivante sur le chemin vers la racine |
| **isolé** | aucun chemin ne relie l'unité à la racine |
| **silence radio** | vous avez imposé le silence radio à l'unité |
| **partage parfait** | votre camp n'utilise pas de réseau : son image est partagée sans délai |

Pour une unité de votre camp, la ligne porte en plus un bouton : **Silence radio** quand l'unité émet, **Émettre** quand elle est en silence. Le geste est décrit à la section 6.7 ; ce que le silence radio change à la détection et au partage de l'image est expliqué au volume 2, chapitres 5 et 8.

Le nom qui suit « par » vous dit à quelle unité votre unité est accrochée. En le comparant avec la couche de la carte, vous repérez les unités qui servent de relais à plusieurs autres : les perdre, ou les envoyer trop loin, peut isoler tout un groupe.

### 13.2.2 La ligne Délais d'ordres

La ligne **Délais d'ordres** n'apparaît que si la simulation applique des délais. Elle indique alors le niveau en vigueur : **simplifié** ou **réaliste**. Quand les délais sont réglés sur « aucun », la ligne disparaît et vos ordres sont appliqués dès que vous les donnez (ou dès la reprise du temps, si la simulation est en pause).

Ce que recouvre chaque niveau, et comment le délai d'un ordre se calcule, est expliqué au volume 2, section 8.1.

### 13.2.3 La ligne Communications

La ligne **Communications** dresse la liste des moyens de liaison de l'unité : radios, liaisons de données, liaisons par satellite, bouées. Chaque moyen est suivi de son rôle en italique, et de la mention « relais » si l'unité peut retransmettre pour les autres.

En laissant le pointeur sur un moyen, une bulle donne son rôle, sa portée en kilomètres (ou « sans limite »), sa qualité, son délai par relais en secondes, et, le cas échéant, « résiste au brouillage » et « relais ». Un clic sur le nom du moyen ouvre sa fiche dans la recherche dans la base (Ctrl+I).

Les liaisons propres aux armes (guidage d'un missile après son tir) ne figurent pas dans cette liste.

### 13.2.4 La ligne Brouillage

Une unité qui porte un brouilleur de communications a une ligne **Brouillage**. Pour une unité de votre camp, cette ligne est un bouton qui donne l'état du brouilleur et l'inverse au clic : « arrêté — mettre en marche » ou « en marche — arrêter » (section 6.7). Une unité qui porte plusieurs familles de brouilleurs a un bouton général (« tous arrêtés — tout mettre en marche » ou « en marche — tout arrêter »), puis une ligne et un bouton par famille. Pour une unité adverse vue en mode Ares, la ligne indique seulement « en marche » ou « arrêté ».

Un brouilleur mis en marche fait apparaître le grand cercle orange de la couche Réseaux autour de l'unité. Ce qu'il gêne, à quelle distance et à quel prix pour vos propres liaisons est expliqué au volume 2, section 8.2.

## 13.3 Les ordres en attente de transmission

### 13.3.1 Ce que vous voyez

Quand les délais d'ordres sont actifs, un ordre ne part pas instantanément : il met le temps de son chemin à atteindre l'unité, et une unité isolée ne le reçoit qu'au retour de la liaison. Vous ne perdez pas l'ordre : il est conservé et transmis dès que possible.

L'interface vous le signale de trois façons :

- **Dans la fenêtre Raisonnement de l'unité** (Shift+F10, section 9.6) : en tête de liste, une ligne d'avertissement « N ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. » C'est l'endroit le plus sûr pour savoir si une unité a reçu ce que vous lui avez demandé.
- **Sur la carte** : l'unité continue ce qu'elle faisait tant que l'ordre n'est pas arrivé. Une unité isolée est entourée du petit cercle rouge si la couche Réseaux est allumée.
- **Dans la fiche** : les boutons d'émission (section 6.7) restent marqués comme en attente, soulignés, tant que l'unité n'a pas pris l'état demandé. Une note « ordre envoyé : appliqué à la reprise du temps si la simulation est en pause » s'affiche sous la ligne des émissions pendant ce temps.

:::conseil
Avant de donner un ordre important à une unité éloignée, regardez sa ligne **Réseau** : si elle est « isolée » ou si le délai affiché est long, l'ordre partira en retard. Ouvrez ensuite la fenêtre **Raisonnement de l'unité** pour vérifier qu'il a bien été reçu.
:::

### 13.3.2 Silence radio et ordres

Une unité en silence radio n'émet plus sur ses liaisons : sa ligne **Réseau** affiche « silence radio ». Le bouton **Émettre** de la même ligne lève le silence. Ce que le silence radio change au partage de l'image et à la réception des ordres est expliqué au volume 2, chapitre 8.

## 13.4 Les réglages de réalisme

Deux réglages de la fenêtre Options, section **Réalisme (prochaine simulation)**, décident de tout ce qui précède (section 17.2) :

| Réglage | Choix | Effet sur l'interface |
|---|---|---|
| **Réseaux de commandement** | complets, simplifiés, désactivés | désactivés : la couche Réseaux reste vide, la ligne **Réseau** des fiches affiche « partage parfait », les ordres sont sans délai |
| **Délais d'ordres** | selon le scénario, aucun, simplifiés, réalistes | aucun : la ligne **Délais d'ordres** disparaît des fiches et aucun ordre n'attend |

Ces réglages sont fixés au lancement de la simulation et enregistrés avec elle : les changer pendant une simulation ne vaut que pour la suivante. Pour connaître ceux qui s'appliquent à la simulation ouverte, lisez la ligne « Simulation en cours : réseaux…, délais…, réflexes… » en bas de la section Réalisme des options ; le briefing la reprend sous l'intitulé du réalisme.

Le menu **Options › Réalisme (délais, réseaux, réflexes)…** ouvre la fenêtre des options, dont la section Réalisme est la première.

:::conseil
Si vous découvrez STORM, passez les réseaux sur « désactivés » le temps de vous familiariser avec l'interface : vos ordres seront appliqués sans délai et vous n'aurez pas à surveiller les liaisons. Revenez ensuite aux réseaux complets, qui sont le réglage par défaut.
:::

## 13.5 Les liaisons par satellite des drones

Certains drones sont pilotés par une liaison satellite. Leur fiche porte alors une ligne **Liaison satellite**, qui affiche « coupée (hors couverture ou brouillée) » quand la liaison est perdue. Le journal des engagements (chapitre 8) consigne les étapes :

- « liaison satellite coupée » ;
- « liaison satellite coupée depuis 2 min, retour » ;
- « liaison satellite rétablie » ;
- « liaison rétablie, mais coupée deux fois : abandon de la mission, retour ».

Ces liaisons dépendent des fonctions spatiales : le chapitre 14 montre où les voir sur la carte (couche **Brouillage (GNSS et satellites)**) et le volume 2, chapitre 7, en explique le fonctionnement.

## 13.6 En résumé

| Vous voulez savoir… | Regardez |
|---|---|
| si une unité reçoit vos ordres | sa ligne **Réseau** (fiche), puis la fenêtre **Raisonnement de l'unité** |
| par où passe la liaison d'une unité | le nom après « par » dans la ligne **Réseau**, ou les traits de la couche **Réseaux de communication** |
| quelles unités sont coupées du reste | les petits cercles rouges de la couche |
| si vos brouilleurs sont en marche | les grands cercles orange de la couche, ou la ligne **Brouillage** de la fiche |
| si la simulation applique des délais | la ligne **Délais d'ordres** de la fiche, ou la phrase « Simulation en cours » des options |
