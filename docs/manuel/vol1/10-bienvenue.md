# 1. Bienvenue

Ce volume vous apprend à vous servir de STORM : installer le logiciel et ses données géographiques, lancer une simulation, lire l'écran, gérer le temps, régler la carte, donner des ordres à vos unités et retrouver chaque fenêtre et chaque réglage. Il décrit l'interface et rien d'autre. Ce que font réellement un radar, un missile ou un bataillon blindé une fois l'ordre donné est expliqué dans le volume 2 ; chaque fois que la question se pose, une phrase de renvoi vous indique le chapitre à lire.

Ce premier chapitre pose le décor :

| Section | Question |
|---|---|
| 1.1 STORM en bref | Qu'est-ce que STORM, et quel est votre rôle ? |
| 1.2 Les quatre volumes | Où trouver quelle information ? |
| 1.3 Installation et données géographiques | Que faut-il installer, et où les fichiers vont-ils ? |
| 1.4 Premier lancement | Que se passe-t-il au premier démarrage ? |
| 1.5 L'écran d'accueil | Comment choisir et lancer un scénario ? |
| 1.6 Conventions du manuel | Comment lire les chemins de menu, les touches et les renvois ? |

## 1.1 STORM en bref

### 1.1.1 Une simulation de théâtre

STORM (*Simulation of Theater Operations, Realistic & Multidomains*) est une simulation militaire solo à l'échelle d'un théâtre d'opérations. Elle couvre tous les milieux à la fois : l'air, la surface de la mer, le monde sous-marin, la terre et l'espace, ainsi que, si le scénario le prévoit, l'échiquier politique et le cyber. Tout se déroule sur une carte réelle, avec son relief, son occupation du sol, ses routes et ses fonds marins.

Vous commandez un camp, le camp **bleu**. En face, le camp **rouge** est conduit soit par l'IA de STORM, soit par des ordres écrits à l'avance dans le scénario. Le résumé de chaque scénario indique lequel des deux vous attend.

### 1.1.2 Votre rôle : commander, pas piloter

Vous tenez la place d'un commandant de théâtre devant sa carte. Vous ne pilotez pas un avion et vous ne conduisez pas un char : vous donnez des ordres et vous regardez comment ils sont exécutés. Concrètement, vous pouvez :

- confier des **missions** à vos unités (patrouille, frappe, escorte, ravitaillement…) et laisser les équipages les mener ;
- reprendre à tout moment une unité **en main** : lui donner une route, une vitesse, une altitude ou une immersion, allumer ou éteindre ses capteurs, régler ses règles d'engagement, choisir ses armes et ordonner un tir ;
- fixer la **doctrine** de votre camp, c'est-à-dire la façon dont vos unités se comportent quand vous ne leur dites rien ;
- **régler le temps** : le suspendre pour réfléchir, l'accélérer quand rien ne se passe, laisser STORM l'arrêter tout seul quand un événement important survient.

Les unités ne restent pas inertes entre deux ordres : elles ont des réflexes d'équipage (esquiver un missile, tirer sur une cible à portée selon les règles d'engagement…). Le détail de ces réflexes est donné dans le volume 2.

### 1.1.3 Une simulation calculée

Tout ce qui se passe à l'écran est calculé : détection radar et sonar, trajectoire des missiles, dégâts, mobilité des véhicules sur le terrain. Les matériels sont décrits par la base de matériels de STORM, reconstruite à partir de sources ouvertes ; l'écran « À propos de STORM » (menu Aide) en rappelle l'origine et les crédits.

Le moteur est **déterministe** : la même simulation, avec les mêmes ordres donnés aux mêmes instants, se déroule exactement de la même façon. Une sauvegarde reprise puis continuée donne le même résultat que si vous ne vous étiez jamais arrêté.

## 1.2 Les quatre volumes

Le manuel de STORM compte quatre volumes. Chacun répond à une question différente.

| Volume | Titre | Ce qu'il contient |
|---|---|---|
| 1 | Prise en main | L'interface : menus, fenêtres, souris, clavier, réglages. Le présent volume. |
| 2 | Manuel de référence | Les comportements des unités et de l'IA, domaine par domaine : aérien, naval et sous-marin, terrestre, capteurs, engagements, espace, réseaux et guerre électronique, géopolitique et cyber. |
| 3 | L'IA adverse | Comment pense et décide le camp que joue l'ordinateur : carte de situation, niveaux de décision, doctrines, profils, difficulté, journal des décisions. |
| 4 | Création de scénarios | L'éditeur de scénario, un tutoriel complet, le fichier de scénario. |

Le présent volume se lit dans l'ordre pour les chapitres 1 à 6, qui forment la base : après eux, vous savez lancer une simulation, vous repérer sur l'écran, faire avancer le temps, lire la carte et donner des ordres. Le chapitre 2 vous fait faire une première simulation complète, pas à pas. Les chapitres suivants se consultent selon le besoin :

| Chapitres | Sujet |
|---|---|
| 1 à 6 | Bienvenue, première simulation, écran principal, temps, carte, ordres |
| 7 et 8 | Contacts ; journal et règles de tir |
| 9 et 10 | Missions et doctrine ; mode Ares et IA |
| 11 à 15 | Bases et logistique, unités terrestres, réseaux et délais d'ordres, espace, géopolitique et cyber |
| 16 et 17 | Débriefing ; options |
| Annexes A à C | Raccourcis clavier, scénarios intégrés, glossaire |

:::conseil
Si vous découvrez STORM, lisez ce chapitre, puis faites directement le tutoriel du chapitre 2. Revenez ensuite aux chapitres 3 à 6 pour tout ce que le tutoriel n'a fait qu'effleurer.
:::

## 1.3 Installation et données géographiques

### 1.3.1 L'installeur

STORM s'installe sous Windows avec un installeur classique. L'installation se fait **pour votre compte utilisateur** : elle ne demande pas de droits d'administrateur et ne touche pas aux autres comptes de l'ordinateur. Au début, l'installeur vous laisse choisir sa langue, français ou anglais.

L'installeur copie l'application, sa base de matériels (intégrée à l'exécutable) et les photos des matériels (un dossier `images` à côté de l'exécutable). Il ne copie pas les données géographiques, qui sont livrées à part.

Avant de copier quoi que ce soit, l'installeur affiche la licence de STORM, en français puis en anglais : STORM est protégé, tous droits réservés, et ne peut être ni copié, ni diffusé, ni modifié sans l'accord écrit de son auteur. Cliquez sur **J'accepte** pour poursuivre ; sans votre accord, l'installation s'arrête. L'installeur dépose aussi, à côté de l'application, trois textes : la licence de STORM (`LICENSE.txt`), les crédits des données, photos et polices (`CREDITS.md`) et les licences des bibliothèques logicielles et des polices de tiers que STORM contient (`THIRD-PARTY-NOTICES.txt`). Vous pouvez les relire à tout moment depuis l'écran **À propos de STORM** (menu **Aide**) : sous le titre **Licences**, les boutons **Licence de STORM**, **Licences des composants tiers** et **Crédits** affichent le texte complet dans un cadre que vous faites défiler ; un second clic sur le même bouton le referme.

### 1.3.2 Les packs de données géographiques

Les cartes, le relief, l'occupation du sol, les routes et les fonds marins sont regroupés en **packs**. Chaque pack couvre une grande zone de conflit et contient les théâtres préparés pour cette zone. Vous n'installez que les packs dont vous avez besoin.

| Pack | Zones couvertes | Théâtre préparé |
|---|---|---|
| Socle commun | Carte d'ensemble de l'Europe | — (installé avec le premier pack) |
| Europe du Nord – flanc nord de l'OTAN | Baltique, Grand Nord, Russie occidentale (Moscou), Europe centrale, mer du Nord et îles Britanniques, Atlantique Nord (GIUK) | Baltique |
| Ukraine – mer Noire – Caucase | Ukraine, mer Noire, Russie du Sud et Volga, Caucase et Caspienne | Mer Noire |
| Méditerranée – Balkans – Levant | Europe danubienne, Balkans et Méditerranée centrale, France et Ibérie, Méditerranée orientale, Levant et Égypte | aucun |

Un pack se présente sous la forme d'une archive dont le nom commence par `storm-geo-` et se termine par `.zip`. Placez les archives **à côté de l'installeur** avant de le lancer : à la fin de l'installation, STORM ouvre de lui-même la fenêtre **Données géographiques — théâtres d'opérations** pour que vous choisissiez quoi installer.

### 1.3.3 La fenêtre Données géographiques

La fenêtre montre une carte du monde où chaque pack est dessiné avec ses zones ; les théâtres préparés apparaissent en cadres pointillés. La même liste figure à côté de la carte. Pour chaque pack, un état est affiché :

- **installé** : le pack est déjà en place ; le bouton **Retirer** le supprime ;
- **archive trouvée** : STORM a trouvé l'archive sur le disque, le pack peut être installé ;
- **archive absente** : aucune archive n'a été trouvée ; la taille est alors donnée en estimation.

Cochez les packs voulus sur la carte ou dans la liste, puis cliquez sur **Installer la sélection** ; le bouton rappelle la taille totale en gigaoctets. Une barre de progression suit l'installation pack par pack. Quand elle est finie, **Recharger la carte** affiche les nouvelles données sans quitter STORM.

STORM cherche les archives à plusieurs endroits : à côté de l'installeur, à côté de l'exécutable (et dans son sous-dossier `packs`), dans votre dossier Téléchargements et sur le Bureau. Si vos archives sont ailleurs, indiquez leur dossier dans le champ **Autre dossier contenant les archives storm-geo-…zip** puis cliquez sur **Chercher** ; STORM retient ce dossier pour la suite. La liste **Dossiers examinés** rappelle où il a regardé, et la ligne **Installation dans** indique où les packs seront décompressés (un dossier `geo` à côté de l'exécutable).

Vous rouvrez cette fenêtre à tout moment par **Options › Données géographiques…**, ou depuis l'écran d'accueil par **Données géographiques**.

:::attention
**Retirer** supprime réellement les fichiers du pack. Les fichiers partagés avec un autre pack encore installé sont conservés. STORM vous demande une confirmation avant de supprimer quoi que ce soit.
:::

### 1.3.4 Sans données géographiques

STORM démarre même sans aucun pack, mais la carte se réduit alors à des traits de côte grossiers, sans relief, sans occupation du sol et sans routes. Si un fichier manque pour le théâtre d'un scénario, un message le signale dans la barre d'état. Installez au moins le pack qui couvre le théâtre des scénarios qui vous intéressent : tous les scénarios intégrés se déroulent en Baltique, couverte par le pack « Europe du Nord – flanc nord de l'OTAN ».

### 1.3.5 Vos dossiers

STORM range vos fichiers personnels dans votre dossier Documents :

| Dossier | Contenu |
|---|---|
| `Documents\STORM\scenarios` | Vos scénarios (fichiers `.toml`), créés avec l'éditeur ou copiés là |
| `Documents\STORM\sauvegardes` | Vos sauvegardes (fichiers `.stormsav`) |
| `Documents\STORM\journaux` | Le journal de diagnostic, consultable par **Aide › Journal de diagnostic…** |
| `Documents\STORM\orbites` | Les orbites des satellites téléchargées depuis CelesTrak (section 14.1.1) |
| `Documents\STORM\sons` | Les sons des alertes, que vous pouvez remplacer par les vôtres (section 17.8.3) |
| `Documents\STORM\musique` | Votre propre musique d'ambiance, si vous en déposez une (section 17.8.1) |

Vous n'avez pas à créer ces dossiers vous-même : STORM s'en charge au premier besoin.

## 1.4 Premier lancement

### 1.4.1 L'écran de chargement

Au démarrage, STORM affiche un écran de chargement présenté comme un message d'exercice : le bandeau **EXERCICE · SIMULATION**, la mention **NON CLASSIFIÉ // ENTRAÎNEMENT**, le groupe date-heure, la position et le nom du théâtre. Une barre indique la progression du chargement, étape par étape :

1. Base de matériels ;
2. Scénario ;
3. Relief et occupation du sol ;
4. Réseau routier ;
5. Océan et tables sonar ;
6. Unités ;
7. Prêt.

Pendant ce temps, STORM charge un premier scénario intégré, **Bataillon près de Suwałki**, pour que la carte ne soit pas vide. Vous n'êtes pas obligé de le jouer : vous choisirez votre scénario sur l'écran d'accueil.

### 1.4.2 Ce qui s'ouvre ensuite

Une fois le chargement terminé :

- si aucun théâtre n'est installé, la fenêtre **Données géographiques** s'ouvre d'elle-même (section 1.3.3) ;
- sinon, l'**écran d'accueil** s'ouvre par-dessus la carte (section 1.5).

L'écran d'accueil s'ouvre automatiquement une fois à chaque lancement de STORM. Une fois fermé, vous le rouvrez par **STORM › Accueil**. Au premier lancement, STORM propose aussi de télécharger les orbites des satellites, dans la fenêtre **Orbites des satellites** (section 14.1.1).

### 1.4.3 Langue et réglages de départ

L'interface s'affiche en français par défaut. Pour passer en anglais, choisissez **Options › Langue › English** ; le choix est conservé d'une session à l'autre. Les autres réglages de départ conviennent pour une première simulation : unités de mesure mixtes (kilomètres et mètres, nœuds en mer et dans les airs, km/h à terre), heure Zulu (UTC), thème graphite nuit pour l'interface. Le chapitre 17 décrit tous ces réglages.

## 1.5 L'écran d'accueil

![L'écran d'accueil, onglet Scénarios : les commandes à gauche, la liste des scénarios au centre, le résumé du scénario choisi à droite avec la graine et les boutons Lancer la simulation et Modifier une copie](img/home.webp)

L'écran d'accueil est une grande fenêtre posée au centre de l'écran, par-dessus la carte. Il comporte trois colonnes : les commandes à gauche, la liste des scénarios au centre, le résumé du scénario choisi à droite.

### 1.5.1 Les commandes de gauche

| Bouton | Effet |
|---|---|
| **Nouvelle simulation** | Affiche la liste des scénarios (vue par défaut) |
| **Créer un scénario** | Ouvre l'éditeur de scénario sur un scénario vide (volume 4) |
| **Reprendre la simulation** | Ferme l'accueil et revient à la simulation en cours, sans rien relancer ; son nom est rappelé sous le bouton. Grisé s'il n'y a pas de simulation en cours |
| **Charger une sauvegarde** | Ouvre la liste de vos sauvegardes |
| **Données géographiques** | Ouvre la fenêtre des packs (section 1.3.3) |
| **Quitter** | Ferme STORM |

La croix en haut à droite, ou la touche **Échap**, ferme l'accueil.

### 1.5.2 La liste des scénarios

La colonne centrale range les scénarios sous trois onglets, chacun suivi du nombre de scénarios qu'il contient :

| Onglet | Contenu |
|---|---|
| **Scénarios** | les scénarios intégrés, livrés avec STORM (annexe B) |
| **Tutoriels** | les tutoriels, dans l'ordre de leur nom : celui livré avec STORM et ceux que vous avez copiés dans votre dossier de scénarios (section 1.5.6) |
| **Les vôtres** | les fichiers de votre dossier `Documents\STORM\scenarios` ; le chemin du dossier est rappelé sous la liste |

Chaque ligne donne le nom du scénario et sa date de début. L'onglet ouvert est conservé d'une session à l'autre. Un onglet vide affiche « Aucun scénario dans cette catégorie. » Si un de vos fichiers ne peut pas être lu, sa ligne porte la mention **illisible** et le résumé affiche l'erreur à la place.

Un clic sur une ligne la sélectionne et affiche son résumé à droite. Un **double-clic** lance directement la simulation. L'annexe B présente chacun des scénarios intégrés.

### 1.5.3 Le résumé du scénario

La colonne de droite reprend l'essentiel de ce que dira le briefing, pour vous permettre de choisir sans rien lancer :

- le **nom** et la **date** de début ;
- une **description** de la situation ;
- **bleu** : le nombre d'unités et de formations de votre camp ;
- **rouge** : « forces adverses scriptées » si l'adversaire suit des ordres écrits dans le scénario, « commandé par l'IA, forces inconnues » si c'est l'IA ;
- **IA** : pour chaque camp confié à l'IA, sa doctrine, son profil et son niveau (le volume 3 explique ces réglages) ;
- **Météo** : vent, couverture nuageuse en huitièmes, visibilité et température au départ ;
- **Vos objectifs**, ou « Aucun objectif fixé par le scénario ».

### 1.5.4 Lancer ou modifier

Deux boutons terminent le résumé :

- **Lancer la simulation** crée la simulation. Un écran de chargement s'affiche, la carte se cadre sur vos forces, puis la fenêtre **Briefing** s'ouvre. La simulation est **en pause** : rien ne bouge tant que vous ne lancez pas le temps, avec la touche **Espace** ou le bouton **Lancer le temps** du briefing. Si le scénario ne peut pas démarrer (un fichier que le chargeur refuse, par exemple), l'écran d'accueil reste ouvert et affiche la raison : « Le scénario n'a pas pu démarrer : … ».
- **Modifier une copie** (scénario intégré) ou **Modifier** (un de vos scénarios) ouvre le scénario dans l'éditeur. Un scénario intégré n'est jamais modifié : vous travaillez sur une copie, enregistrée dans votre dossier. Le volume 4 décrit l'éditeur.

:::conseil
Le briefing contient un encadré **Pour commencer** qui rappelle les gestes de base. Lisez-le avant de lancer le temps : vous avez tout le loisir de préparer vos ordres pendant que la simulation est en pause. Le bouton **Missions…** du briefing ouvre directement la fenêtre des missions.
:::

![Le briefing de Raid sur la Baltique : vos forces, la météo, le réalisme, vos objectifs et l'encadré Pour commencer (« Getting started »). En bas, les boutons Missions… et Lancer le temps (« Start the clock »).](img/briefing.webp)

La rubrique **Vos forces** du briefing compte vos unités vivantes par nature : **aérien**, **surface**, **sous-marin**, **terrestre**. Un avion au parking ou en alerte au sol compte dans l'aérien, pas dans le terrestre. Les installations (bâtiments, pistes, dépôts de carburant) sont comptées à part, sur la ligne **installations**. Seules les lignes non vides s'affichent.

### 1.5.5 Charger une sauvegarde

**Charger une sauvegarde** (ou **STORM › Charger…**, **Ctrl+O**) ouvre la fenêtre **Charger une sauvegarde** : la liste de vos sauvegardes, avec leur nom, leur date et leur taille. Un clic sur une sauvegarde la reprend et **remplace la simulation en cours**. Pour sauvegarder, utilisez **STORM › Sauvegarder** ou **Ctrl+S** ; le chapitre 3 y revient.

![La fenêtre Charger une sauvegarde (« Load a save ») : nom, date et taille de chaque sauvegarde.](img/load.webp)

:::attention
Charger une sauvegarde remplace la simulation en cours sans autre confirmation. Sauvegardez d'abord si vous comptez y revenir.
:::

### 1.5.6 Les tutoriels

Les tutoriels sont des scénarios qui vous guident pas à pas : des messages apparaissent au fil de la simulation pour dire quoi faire, et la simulation s'arrête d'elle-même aux moments importants. Ils sont réunis sous l'onglet **Tutoriels** de l'écran d'accueil.

- Le premier, **Aérien 1 : police du ciel balte**, apprend à décoller sur alerte, intercepter, identifier et raccompagner des avions russes le long de l'espace aérien estonien, sans tirer (annexe B).
- Les tutoriels aériens (TA-01 à TA-10, et leurs variantes « préparées ») sont livrés avec STORM sous forme de fichiers, avec leurs textes anglais et leurs fiches illustrées. **À chaque démarrage, STORM les copie dans votre dossier `Documents\STORM\scenarios`** (et `scenarios\i18n`) : vous n'avez rien à copier. Tout fichier dont le nom commence par `tuto-` apparaît sous l'onglet **Tutoriels** et non sous **Les vôtres**, rangé avec les autres dans l'ordre des noms (`tuto-ta-01…`, `tuto-ta-02…`).
- **Un tutoriel que vous modifiez n'est pas écrasé** par une mise à jour de STORM : la nouvelle version ne remplace que les fichiers que vous n'avez pas changés (STORM garde pour cela le fichier `.storm-tutorials.toml` dans le dossier des scénarios). Pour retrouver la version livrée, supprimez le fichier modifié : STORM le recopie au démarrage suivant.

**La fiche illustrée.** Un tutoriel peut être accompagné d'une fiche illustrée : une page HTML qui porte le même nom que le scénario, posée à côté de lui dans votre dossier (`tuto-ta-05-frappe.toml` et `tuto-ta-05-frappe.html`, par exemple). Le briefing affiche alors un bouton **Fiche illustrée**, qui ouvre cette page dans votre navigateur. Copiez donc toujours les deux fichiers ensemble. Le bouton n'apparaît pas pour un scénario sans fiche, ni pour un scénario intégré.

![L'écran d'accueil ouvert sur l'onglet Tutoriels : les trois onglets avec leur nombre de scénarios, la liste des tutoriels et le résumé de celui qui est choisi](img/home-tutorials.webp)

## 1.6 Conventions du manuel

### 1.6.1 Libellés et chemins de menu

Les libellés de l'interface sont écrits en **gras**, tels qu'ils apparaissent à l'écran dans l'interface en français. Un chemin de menu s'écrit avec le signe ›, du menu vers la commande : **Temps › Arrêts automatiques…** signifie « ouvrez le menu Temps, puis choisissez Arrêts automatiques… ». Le premier menu de la barre s'appelle **STORM**.

Les noms de dossiers et de fichiers sont écrits en `police à chasse fixe`.

### 1.6.2 Touches et souris

Les touches sont écrites telles qu'elles figurent sur le clavier : **Espace**, **Échap**, **F6**, **Ctrl+S**. Une combinaison se lit « maintenir la première touche, appuyer sur la seconde ».

STORM propose deux jeux de touches, réglables dans les options : **Wargame**, le jeu par défaut (touches de fonction pour les fenêtres, lettres pour les ordres, comme dans les wargames navals et aériens), et **STORM d'origine**. Le manuel donne les touches du jeu **Wargame**. Si vous avez modifié vos raccourcis, les menus affichent toujours vos touches à vous, en face de chaque commande. L'annexe A les liste toutes.

Pour la souris, « cliquer » veut dire cliquer avec le bouton gauche ; « clic droit » et « double-clic » sont précisés quand il le faut. Un **appui long** consiste à maintenir le bouton enfoncé sans bouger la souris ; il ouvre le menu radial (chapitre 6).

### 1.6.3 Camps

**Bleu** désigne votre camp, **rouge** le camp adverse. Sur la carte, les symboles suivent la convention habituelle : ami, hostile, inconnu. La légende de la carte (**Affichage › Légende**) les rappelle.

### 1.6.4 Unités de mesure et heure

Les valeurs du manuel sont données en unités mixtes, le réglage par défaut : distances en kilomètres et en mètres, vitesses en nœuds en mer et dans les airs, en km/h à terre. L'heure est l'heure Zulu (UTC), suivie de la lettre Z. Si vous choisissez d'autres unités ou l'heure locale dans les options, l'écran suit votre choix ; le manuel, lui, ne change pas.

### 1.6.5 Renvois et encadrés

Un renvoi vers un autre volume s'écrit « voir volume 2, chapitre 4 ». Un renvoi dans le présent volume s'écrit simplement « chapitre 5 » ou « section 5.3 ».

Deux sortes d'encadrés ponctuent le texte :

:::conseil
Un **conseil** donne une astuce d'utilisation ou une bonne habitude à prendre.
:::

:::attention
Un encadré **attention** signale une action qui ne se rattrape pas, ou un piège fréquent.
:::
