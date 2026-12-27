# 11. Bases et logistique

Ce chapitre montre où l'interface fait apparaître les bases aériennes, leurs installations, leurs stocks et leurs avions, et quels gestes vous permettent d'agir sur la logistique : faire partir un avion, le voir rentrer, lui imposer un armement, ravitailler une base par avion de transport, ravitailler un navire à la mer. Il décrit des écrans. La façon dont une base remet ses avions en œuvre, ce que coûte la perte d'une piste ou d'un dépôt, et la mécanique du réarmement sont expliquées au volume 2 : section 2.2 pour les bases et les ponts d'envol, section 2.6 pour la logistique aérienne, section 3.6 pour le soutien naval, section 4.5 pour la logistique terrestre.

| Vous cherchez… | Où le lire |
|---|---|
| les installations d'une base et leur état | sur la carte, dans l'ordre de bataille (branche **installation**) et dans leur fiche (11.2) |
| un avion au sol, son délai avant départ | fiche d'unité, ligne **Tâche** et Raisonnement de l'unité (11.3) |
| le seuil de retour d'un avion | fiche d'unité, ligne **Retour à la base** et jauge de carburant (11.3) |
| le stock de munitions d'une base | formulaire de ravitaillement de la fenêtre Missions et objectifs (11.5) |
| un transfert de munitions entre bases | même formulaire, puis Journal des engagements (11.5) |
| la cargaison d'un pétrolier | fiche du navire, ligne **Cargaison de carburant** (11.6) |

## 11.1 Ce que STORM appelle une base

Une **base aérienne** est un lieu nommé du scénario, d'où partent et où rentrent les aéronefs qui lui sont rattachés. Ce n'est pas une unité : elle n'a ni symbole propre sur la carte, ni fiche, ni fenêtre dédiée. Vous la voyez à travers trois choses :

- ses **installations**, quand le scénario en a placé : pistes, abris, hangars, cuves, dépôts, poste de commandement. Ce sont, elles, des unités, avec un symbole, une fiche et un état ;
- les **aéronefs** qui y sont rattachés : leur fiche dit s'ils ont une base de retour, s'ils sont au sol et quand ils repartiront ;
- son **stock de munitions**, qui s'affiche dans le formulaire de ravitaillement de la fenêtre Missions et objectifs.

Un navire porte-avions ou à pont d'envol joue le même rôle pour ses aéronefs embarqués. Son fonctionnement est décrit au volume 2, sections 2.2.5 et 3.6.5.

:::attention
La fenêtre **Fiche de la base** (menu Fenêtres, entrée **Recherche dans la base (fiche)**, **Ctrl+I**) n'a rien à voir avec les bases aériennes : elle ouvre la **base de matériels**, c'est-à-dire les caractéristiques des avions, navires, véhicules, capteurs et armes (section 6.2).
:::

Les bases, leurs stocks et leurs installations se définissent dans l'éditeur de scénario : voir le volume 4, sections 2.5.8, 5.4 et 5.5.


### Stock de carburant

Une base dotée d'un stock tient aussi un **stock de carburant** (en kg), affiché sur sa fiche (clic sur la base) avec le nombre de pleins qu'il représente pour ses appareils. Les aéronefs au sol y refont le plein pendant leur rotation, tant qu'une cuve de la base est en service ; à stock vide, un appareil à moins de la moitié de ses réservoirs reste au sol. Le scénario fixe ce stock (clé `fuel_kg` de la base) ; à défaut, il vaut dix pleins des appareils basés (hypothèse H). Une cuve détruite emporte sa part du carburant. Le carburant se transporte comme une munition par les missions de ravitaillement (1 kg par unité). Une base sans stock ravitaille librement, comme avant. Le pont d'envol d'un navire a sa propre fiche de base, ouverte depuis la fiche du navire (ligne **Base embarquée**).

## 11.2 Les installations

### 11.2.1 Sur la carte et dans l'ordre de bataille

Une installation est dessinée sur la carte comme toute unité, à la couleur de son camp. En symboles NTDS, elle se reconnaît à sa **grille** : un quadrillage de traits, sans cadre plein. En symboles APP-6, elle prend le symbole d'installation de la norme. Le choix entre les deux jeux de symboles est décrit à la section 5.3.

Dans l'**ordre de bataille** (**F6**, section 5.9), les installations forment la dernière branche, **installation**, après les branches aérien, surface, sous-marin et terrestre. Comme ailleurs, la branche indique le nombre d'installations en service sur le total ; un clic sur une ligne sélectionne l'installation, un double clic centre en plus la carte sur elle. La case **vivantes seulement** masque celles qui sont détruites.

Une base peut compter plusieurs dizaines d'installations, regroupées dans un rayon de quelques kilomètres. Pour les distinguer, rapprochez la carte jusqu'à faire apparaître les noms (section 5.3), ou cherchez-les par leur nom dans le champ de recherche de l'ordre de bataille.

### 11.2.2 La fiche d'une installation

Sélectionnée, une installation ouvre la même fiche d'unité que les autres unités (**F2**, section 6.2) : photo et type, position, capteurs et armes si elle en a, puis le bloc **État**. C'est ce bloc qui renseigne sur la base :

| Ce que montre le bloc État | Signification à l'écran |
|---|---|
| **intégrité N %** et barre de couleur | la part de l'installation encore en état ; la barre passe du vert au jaune, à l'orange puis au rouge |
| **hors service, remise en service dans N min** | l'installation ne remplit plus sa fonction ; la durée restante décroît jusqu'à sa remise en service |
| **hors service** | même état, sans durée affichée |
| **détruit** | l'installation est perdue |

Quand une installation passe hors service puis revient, le **Journal des engagements** (**F4**, chapitre 8) l'écrit en deux lignes : « *Nom* hors service (remise en service dans *durée*) », puis « *Nom* remis en service ». Ce que la perte d'une piste, d'une cuve, d'un abri, d'un hangar ou d'un dépôt change pour les avions de la base est décrit au volume 2, sections 2.2.2 à 2.2.4.

Pour une installation **adverse** identifiée, la fiche ne montre que les dégâts que votre camp a constatés, sous le titre **Dégâts constatés** : aucun dégât constaté, touché (effet inconnu), endommagé ou détruit. L'état réel n'apparaît qu'en mode Ares (chapitre 10).

:::conseil
Le scénario **Tempête sur la Baltique** compte plusieurs dizaines d'installations réparties sur ses bases, avec des stocks et des avions de transport : c'est le meilleur endroit pour se familiariser avec tout ce chapitre.
:::

## 11.3 Les avions à la base

Un avion posé à sa base reste une unité de votre camp, visible dans l'ordre de bataille et sélectionnable. Sa fiche, la vue formation et la fenêtre À traiter disent où il en est.

### 11.3.1 Dans la fiche d'unité

![La fiche d'un avion de transport au sol : la ligne Tâche (« on the ground · take-off in 40 min », au sol · départ dans 40 min) donne le délai avant départ et la mission ; le Raisonnement de l'unité (« On the ground, refuelling », au sol, ravitaillement) le répète ; la ligne Return to base (Retour à la base) indique le seuil bingo](img/tuto-herkules.webp)

La fiche se présente en un bandeau d'état et quatre onglets (section 6.2) : la tâche et la jauge de carburant sont dans le bandeau, le retour à la base et le réarmement sous l'onglet **Commandes**, l'armement sous **Tactique**. Les lignes utiles pour suivre un avion à sa base sont les suivantes :

| Ligne de la fiche | Ce qu'elle affiche |
|---|---|
| **Tâche** | « au sol · départ dans N min » tant que l'avion est remis en œuvre ; avec une mission, son nom suit (« · mission *Nom* (*type*) ») ; « retour à la base » pendant le vol de retour |
| **Retour à la base** | « automatique au bingo (N kg) » : l'avion rentrera seul à ce niveau de carburant ; « impossible : aucune base de rattachement » s'il n'a pas de base où se poser |
| **Armement** | chaque arme, avec ses munitions prêtes ; ce sont celles du réarmement le plus récent |
| **Réarmement** | pour un de vos avions dont le type a des configurations : la configuration qu'il prendra à ses réarmements (**Automatique**, ou une configuration choisie), ses munitions, puis ce qu'il est advenu de l'ordre au dernier réarmement : pris, ou refusé avec sa raison (section 11.4.4) |
| **Logistique aérienne** | l'état de l'avion dans la logistique de sa mission, quand il y en a un : « en réserve au sol (patrouille continue) », « relève *Nom* en station », « relevé en station par *Nom* », « quitte la station sans relève », « rejoint le ravitailleur *Nom* », « ravitaille sur *Nom* (N kg reçus) » ; le bouton **Sélectionner** de la ligne sélectionne l'autre avion nommé |
| jauge de **carburant** | quantité et pourcentage, avec un repère au seuil de retour (bingo) |
| **Carburant cessible** | pour un ravitailleur en vol seulement : ce qu'il peut encore donner |

Le **Raisonnement de l'unité**, en tête de l'onglet **Situation** de la fiche ou dans sa fenêtre (**Maj+F10**, section 9.6), donne la même information en phrases : « Au sol, ravitaillement : repart dans N min. » pendant la remise en œuvre ; « Rentre à sa base : carburant au seuil de retour (bingo). » ou « Rentre à sa base. » pendant le retour.

**Les avions en alerte au sol.** Un scénario peut placer des avions **en alerte** à leur base : armés et pleins, ils attendent votre ordre. Leur tâche affiche « au sol · en alerte, attend un ordre », et le raisonnement de l'unité : « Au sol, en alerte : décolle dès qu'il reçoit un ordre (Aller à, décollage, mission). » Ils partent sans délai de remise en œuvre dès que vous leur donnez un ordre de déplacement, une attaque, une escorte ou une mission. Dans la fenêtre Missions et objectifs, ils figurent parmi les aéronefs disponibles avec la mention « prêt(s) » (section 9.1.4).

### 11.3.2 Dans la vue formation et la fenêtre À traiter

Sélectionnez tous les avions d'une base (au cadre, ou par **Semblables** dans le menu radial, section 6.3) et ouvrez la **vue formation** (**F7**, section 6.8) : la colonne **Activité** affiche « au sol (ravitaillement) » pour ceux qui sont remis en œuvre, et les colonnes **Carburant** et **Munitions** permettent de les comparer d'un coup d'œil.

La fenêtre **À traiter** (**Maj+F8**, section 9.5) signale les avions qui demandent votre attention : **carburant au seuil**, **munitions épuisées**, **inactive, sans ordre ni mission**.

## 11.4 Décoller, rentrer, changer d'armement

Ces gestes passent par les ordres ordinaires, par les missions et par les réglages de logistique aérienne. Le menu radial d'un aéronef de votre camp (section 6.3.2) a en plus une entrée **Rentrer, sol, décollage**, qui agit sur lui et sur les aéronefs de la sélection :

| Entrée | Effet |
|---|---|
| Rentrer / apponter | l'aéronef rentre à sa base ou se pose sur son navire, puis reprend sa mission après sa remise en œuvre |
| Rester au sol | l'aéronef quitte sa mission et abandonne sa patrouille ou son transit ; en vol, il rentre à sa base et y reste |
| Décoller | un aéronef au sol décolle à la fin de sa remise en œuvre, si une piste de sa base est en service, puis tourne au-dessus de sa base |

### 11.4.1 Faire partir un avion

Un avion sans mission reste au sol à sa base : il ne décolle plus de lui-même à la fin de sa remise en œuvre. Il part quand il a quelque chose à faire : un ordre **Aller à** (chapitre 6), une mission à laquelle vous l'affectez (chapitre 9) ou l'ordre **Décoller** (ci-dessus). Un « Aller à » donné à un avion au sol attend la fin de sa remise en œuvre et une piste en service ; un ordre de cap ou un arrêt ne le fait pas décoller. La ligne **Tâche** de sa fiche indique combien de minutes il lui faut encore avant de pouvoir partir. Pour une frappe planifiée, l'heure de départ de chaque avion apparaît dans le **plan des missions** (section 9.2).

### 11.4.2 Le retour

Vous pouvez faire rentrer un avion à tout moment par **Rentrer / apponter** (ci-dessus). Sinon, le retour à la base est **automatique** : un avion rentre seul quand son carburant atteint son seuil de retour, affiché à la ligne **Retour à la base**, ou quand il n'a plus de munitions, si les réflexes du camp sont actifs (ligne **Réflexes** de la fiche, chapitre 17 pour le réglage). Pendant le vol de retour, la ligne Tâche affiche « retour à la base ».

Une mission de **ravitaillement en vol** peut détourner un avion à court de carburant vers un ravitailleur au lieu de le faire rentrer ; la ligne **Logistique aérienne** de sa fiche l'indique (« rejoint le ravitailleur *Nom* »). La création de cette mission est décrite au chapitre 9, son fonctionnement au volume 2, section 2.6.4.

### 11.4.3 Imposer un armement

L'armement d'un avion change au **réarmement**, à sa base, et dans la limite du stock de cette base. Deux réglages le décident :

- **Configuration automatique**, dans la partie Logistique aérienne de la fenêtre **Doctrine et ROE** (section 9.4) pour tout le camp, ou dans le détail d'une mission (section 9.1.5) pour cette mission seulement : au réarmement, l'avion prend la configuration publiée qui convient le mieux à sa mission ;
- **Configuration imposée**, dans le détail d'une mission : une liste par type d'avion de la mission, **libre (choix automatique)** ou l'une de ses configurations publiées. Les configurations d'une autre nation sont grisées.

Le changement apparaît dans la liste **Armement** de la fiche après le réarmement. Si la configuration imposée n'est pas dans le stock de la base, l'avion garde son armement. Ces décisions de la logistique aérienne s'écrivent dans la fenêtre Décisions de l'IA, en mode Ares (chapitre 10), et au débriefing (chapitre 16). La façon dont la configuration est choisie est expliquée au volume 2, section 2.6.2.

### 11.4.4 Réarmer un avion avec la configuration de votre choix

Vous pouvez aussi choisir l'armement d'un avion précis, quelle que soit sa mission. Deux chemins :

- dans la fiche de l'avion, la ligne **Réarmement** : une liste avec **Automatique (selon la mission)**, les configurations publiées de son type et vos **gabarits d'emport** (marqués « gabarit ») ; sous la liste, les munitions de la configuration choisie ;
- au menu radial d'un avion (bouton gauche maintenu), **Réarmer avec…** : la même liste, appliquée à cet avion et aux avions du même type de la sélection.

Les gabarits d'emport sont ceux que vous avez enregistrés dans un éditeur (STORM Editor ou l'éditeur de STORM, bouton **Save as template**) : STORM les lit au lancement du scénario. Un gabarit trop lourd pour l'avion ou dont une munition ne lui convient pas n'est pas proposé. Une configuration ou un gabarit qu'emploie une autre nation que celle de l'avion est grisé.

L'ordre tient jusqu'à ce que vous reveniez à **Automatique** et il l'emporte sur le choix fait pour la mission. Un avion en vol le prend au réarmement qui suit son atterrissage ; un avion au sol le prend dans la seconde. Changer de configuration retient l'avion au sol le temps du changement.

**Si le réarmement est refusé**, l'avion garde son armement et la raison s'affiche à trois endroits : sous la liste de la ligne **Réarmement** de la fiche, dans le journal des engagements et dans la fenêtre Décisions de l'IA. Les raisons possibles :

| Raison affichée | Ce qu'elle veut dire | Que faire |
|---|---|---|
| il manque dans le stock de sa base : *N × munition (disponible)* | le stock de la base, munitions déjà à bord comprises, n'a pas assez de ces munitions ; chacune est nommée avec le nombre voulu et, entre parenthèses, ce qui est disponible | choisir une autre configuration, ou ravitailler la base (section 11.5) ; l'ordre est retenté au réarmement suivant |
| sa base n'a pas de stock de munitions | l'avion est posé là où aucun stock n'est tenu | le faire rentrer à une base qui en a un |
| les dépôts de munitions de sa base sont hors d'usage | tous les dépôts de la base sont détruits ou hors d'usage | attendre leur réparation, ou changer de base |
| cette configuration n'est pas employée par sa nation | la configuration ou le gabarit sert une autre nation | choisir une configuration de sa nation |

Quand l'ordre est pris, la fiche affiche « réarmé avec *configuration*, comme ordonné » et la liste **Armement** montre les nouvelles munitions.

## 11.5 Le ravitaillement entre bases

Une mission de **ravitaillement** transporte des munitions d'une de vos bases à une autre, par avion de transport. C'est aussi, en cours de simulation, le seul écran qui affiche le **stock de munitions** d'une base.

### 11.5.1 Le formulaire

Ouvrez la fenêtre **Missions et objectifs** (**F11**, section 9.1), cliquez sur **+ Mission** et choisissez le type **ravitaillement** dans le groupe **Terre**. Avec une sélection et la case **y affecter la sélection** cochée, le type n'est proposé que si elle compte des aéronefs : sélectionnez vos avions de transport, ou décochez la case. La fenêtre de création devient un formulaire :

| Élément | Rôle |
|---|---|
| **De** | liste de la base de départ |
| **vers** | liste de la base d'arrivée ; la base de départ n'y figure pas |
| tableau du stock | une ligne par arme en stock à la base de départ : nom, quantité disponible, et une case où saisir la quantité à transporter (de 0 jusqu'au stock) |
| **Rotations jusqu'à annulation** | case à cocher : l'avion repart chercher la suite après chaque livraison, jusqu'à ce que vous annuliez la mission |
| **y affecter la sélection (N)** | case commune à toutes les missions : affecte à la nouvelle mission les unités sélectionnées |
| **Créer le ravitaillement** | crée la mission ; grisé tant qu'aucune quantité n'est saisie, ou si plus de quatre armes sont demandées |

Une note rappelle la règle : « Jusqu'à 4 armes par rotation ; affectez-lui des avions de transport (A400M, C-130, C-17, Il-76). »

Les listes **De** et **vers** proposent les bases de votre camp, et celles que l'adversaire n'occupe pas seul. Deux messages peuvent remplacer le formulaire ou le tableau :

- « Il faut au moins deux bases aériennes de votre camp. » : le scénario n'en donne qu'une, ou aucune ;
- « Base de départ sans stock de munitions. » : la base choisie en **De** n'a rien en stock, ou plus rien.

:::conseil
Pour connaître le stock d'une base sans rien transporter, choisissez **ravitaillement**, mettez cette base en **De** et lisez le tableau, puis passez à un autre type de mission. Rien n'est créé tant que vous ne cliquez pas sur **Créer le ravitaillement**.
:::

### 11.5.2 Après la création

La mission rejoint la liste de la fenêtre comme les autres (section 9.1). Si vous n'avez pas coché **y affecter la sélection**, affectez-lui ensuite ses avions de transport, en les faisant glisser sur la mission ou par le menu radial (section 6.3). La fiche de chaque transport affiche alors la mission à la ligne **Mission**, et sa ligne **Tâche** suit le chargement, le vol et la livraison.

Le **Journal des engagements** écrit chaque étape de la cargaison :

| Ligne du journal | Moment |
|---|---|
| « *Avion* charge N munitions à *Base* » | chargement au sol, à la base de départ |
| « *Avion* livre N munitions à *Base* » | livraison au sol, à la base d'arrivée |
| « *Avion* abattu : N munitions perdues » | l'avion est perdu en vol avec sa cargaison |

Avec **Rotations jusqu'à annulation**, ces lignes se répètent à chaque aller-retour. Pour arrêter, annulez la mission depuis son détail (section 9.1).

L'IA ravitaille aussi ses propres bases ; en mode Ares, ses décisions s'affichent dans la fenêtre Décisions de l'IA (chapitre 10). Ce que transporte un avion, et ce qui arrive quand une piste se ferme en route, est décrit au volume 2, sections 2.2 et 2.6.

## 11.6 Le soutien naval

Un navire qui transporte du carburant pour les autres affiche dans sa fiche la ligne **Cargaison de carburant**, en tonnes. Pour ravitailler des bâtiments auprès de lui :

1. sélectionnez le pétrolier **et** les bâtiments de surface à ravitailler ;
2. ouvrez le menu radial sur le pétrolier (section 6.3) ;
3. choisissez **Ravitailler N bâtiment(s) à couple**, où N est le nombre des autres bâtiments de surface sélectionnés.

Un message confirme l'ordre (« N bâtiment(s) vont se ravitailler sur *Nom* »), et chaque transfert s'écrit au Journal des engagements : « *Navire* a reçu N t de carburant de *Pétrolier* ». L'entrée est grisée si aucun autre bâtiment de surface n'est sélectionné ; elle n'apparaît pas sur un navire sans cargaison de carburant. Le déroulement du ravitaillement à la mer est décrit au volume 2, section 3.6.1.

## 11.7 Les unités terrestres

Il n'existe pas, dans l'interface, d'ordre de ravitaillement pour les unités terrestres : elles disposent de ce qu'elles emportent au début du scénario (volume 2, section 4.5). Suivez leur carburant et leurs munitions dans leur fiche, dans la vue formation (colonnes **Carburant** et **Munitions**) et dans la fenêtre À traiter, qui signale **carburant au seuil**, **munitions épuisées** et **immobilisée**. Les écrans propres aux unités terrestres sont décrits au chapitre 12.
