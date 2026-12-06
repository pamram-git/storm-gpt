# 15. Géopolitique et cyber

Certains scénarios ajoutent aux forces en présence une dimension politique : une échelle d'escalade qui borne ce que chaque camp a le droit de faire, trois jauges qui mesurent le soutien dont il dispose, un petit menu de décisions politiques et des équipes chargées d'opérations cyber. Ce chapitre montre où ces éléments apparaissent dans l'interface et comment les manipuler : la fenêtre **Géopolitique et cyber**, le menu radial sur un contact, la couche **Territoires** de la carte, le journal, les arrêts automatiques et le débriefing.

Il ne dit pas comment l'escalade se décide, comment les jauges évoluent, ce que produit chaque opération cyber ni comment l'IA s'en sert. Le volume 2 traite ces mécanismes au chapitre 9 (9.0 Géopolitique, 9.1 Cyber) ; le volume 3 décrit la conduite politique de l'IA.

| Élément | Où le trouver | Section |
|---|---|---|
| Activation | Options › Réalisme › **Géopolitique et cyber** | 15.1 |
| Échelle, jauges, décisions | fenêtre **Géopolitique et cyber**, onglet **Escalade** | 15.2 |
| Opérations cyber | onglet **Cyber** de la même fenêtre ; menu radial d'un contact | 15.3 |
| Territoires | menu Affichage › **Territoires** | 15.4 |
| Journal, arrêts, débriefing | fenêtre Journal, encart d'arrêt, débriefing | 15.5 |

## 15.1 Activer la géopolitique

La géopolitique n'existe que dans les scénarios qui la prévoient. Parmi les scénarios intégrés, c'est le cas de **Crise sur la Baltique** (annexe B) ; un scénario que vous créez peut aussi en comporter une (volume 4).

Encore faut-il que le réglage **Géopolitique et cyber** soit coché dans Options › Réalisme. Il l'est par défaut. Comme tous les réglages de réalisme, il est lu au lancement de la simulation et enregistré avec elle : le changer en cours de simulation n'a d'effet qu'à la suivante (17.2).

Quand la géopolitique n'est pas active, que le scénario n'en ait pas ou que le réglage soit décoché, rien ne change à l'écran, à trois détails près :

- la fenêtre **Géopolitique et cyber** s'ouvre quand même, mais n'affiche qu'une phrase : « La géopolitique n'est pas active dans ce scénario (section [geopolitics] absente, ou désactivée dans Options › Réalisme). » ;
- l'entrée **Opération cyber** n'apparaît pas dans le menu radial d'un contact ;
- la couche **Territoires** reste vide.

:::conseil
Le menu Aide › **Géopolitique et cyber…** ouvre une page d'aide sur ce sujet, consultable sans quitter la simulation.
:::

## 15.2 La fenêtre Géopolitique et cyber

### 15.2.1 Ouvrir la fenêtre

La fenêtre s'ouvre par le menu Fenêtres › **Géopolitique et cyber**, ou par **Shift+F12** dans le jeu de touches Wargame (le jeu STORM d'origine n'a pas de touche pour elle, annexe A). Comme les autres fenêtres, elle peut être déplacée, redimensionnée et condensée (3.5).

Elle comporte deux onglets, **Escalade** et **Cyber**. STORM retient le dernier onglet consulté et le rouvre la fois suivante. Son contenu se met à jour de lui-même, à peu près toutes les secondes et demie.

La fenêtre montre la situation de votre camp. En mode Ares (chapitre 10), elle montre le camp bleu ; l'en-tête de l'onglet Escalade porte alors la mention « · mode Ares », l'onglet Cyber liste les opérations des deux camps et le score politique s'affiche (15.2.4).

![La fenêtre Géopolitique et cyber, onglet Escalade (Escalation) : échelle, jauges et décisions](img/geo-escalation.webp)

### 15.2.2 L'échelle d'escalade

En tête de l'onglet, le titre **Échelle d'escalade** est suivi du niveau dont votre camp dispose : « niveau autorisé : crise », par exemple.

L'échelle elle-même est une pile de quatre barreaux numérotés, le plus haut en haut :

| Barreau | Libellé |
|---|---|
| 4 | frappes en profondeur |
| 3 | conflit ouvert |
| 2 | conflit limité |
| 1 | crise |

Les barreaux jusqu'au niveau autorisé sont éclairés ; celui du niveau autorisé est encadré. Deux mentions peuvent s'ajouter à un barreau :

- **adversaire**, en couleur, sur le barreau où se trouve le camp adverse ;
- **demandé, réponse dans …** sur le barreau que votre camp a demandé, avec le temps qui reste avant la réponse (« 52 min », « 1 h 05 »).

Sous l'échelle, deux boutons :

| Bouton | Effet à l'écran | Grisé quand |
|---|---|---|
| **Demander la montée** | adresse à l'autorité politique une demande de passage au niveau supérieur ; la mention « demandé, réponse dans … » apparaît sur le barreau visé | une demande est déjà en attente, ou votre camp est au niveau 4 |
| **Descendre** | redescend d'un niveau tout de suite | votre camp est au niveau 1 et aucune demande n'est en attente |
| **Retirer la demande** | même bouton que **Descendre** : il prend ce nom tant qu'une demande est en attente, et la retire | — |

Les bulles d'aide des deux boutons rappellent leur effet : la montée est accordée après un délai si la légitimité est suffisante, la descente est immédiate. La réponse de l'autorité politique arrive au journal (15.5) : accord, ou refus pour légitimité insuffisante.

À droite des boutons, deux compteurs en couleur d'alerte n'apparaissent que s'ils ne sont pas nuls :

- **… dépassement(s)** : le nombre d'actes de votre camp qui relevaient d'un niveau supérieur au niveau autorisé ;
- **… frappe(s) sur un pays neutre**.

Ce qui constitue un dépassement, et ce qu'il coûte, est décrit au volume 2, chapitre 9.

### 15.2.3 Les jauges

La partie **Jauges** présente trois barres, de 0 à 100 :

| Jauge | Repère sur la barre | Bulle d'aide |
|---|---|---|
| **Légitimité internationale** | seuil fixé par le scénario | sous le seuil, les demandes de montée sont refusées |
| **Opinion nationale** | 15 | sous 15 : défaite politique |
| **Cohésion des alliances** | 30 | sous 30 : les unités alliées passent en armes tenues |

Chaque barre se lit ainsi :

- un trait vertical marque le repère ;
- la barre change de couleur quand la valeur approche du repère (moins de 10 points au-dessus), puis à nouveau quand elle passe dessous ;
- la valeur est écrite à droite, en chiffres ;
- une flèche **▲** ou **▼** indique que la jauge est au-dessus ou au-dessous de sa valeur de départ ; pas de flèche si elle n'a pas bougé.

La signification des seuils et ce qui fait monter ou baisser chaque jauge relèvent du volume 2, chapitre 9.

### 15.2.4 Le score politique

En mode Ares seulement, une ligne s'ajoute sous les jauges : « Score politique : bleu … · rouge … ». Hors du mode Ares, la fenêtre ne le montre pas ; vous le retrouvez au débriefing (15.5).

### 15.2.5 Les décisions

La partie **Décisions** est un tableau de trois lignes, une par décision politique offerte à votre camp :

| Décision | Ce qu'affiche la deuxième colonne |
|---|---|
| **communiqué** | Opinion nationale +5 |
| **démarche diplomatique** | Légitimité internationale +5, Cohésion des alliances +5 · au bout de 4 h |
| **mesure civile** | Légitimité internationale +3, Opinion nationale +3 |

La deuxième colonne indique donc, pour chaque décision, les jauges qu'elle relève et, le cas échéant, le délai avant son effet (« au bout de 4 h »). La troisième colonne porte :

- le bouton **Prendre**, quand la décision est disponible : un clic la prend aussitôt, et le journal l'enregistre (« Décision prise : … ») ;
- sinon, la mention **disponible dans …**, avec le temps restant avant de pouvoir la reprendre.

### 15.2.6 Les territoires

Au pied de l'onglet, une ligne discrète rappelle les pays de chaque camp, par leur code à deux lettres : « Territoire bleu : FR PL · rouge : BY RU », par exemple. Elle change quand un pays neutre rejoint un camp au cours du scénario. La carte montre les mêmes territoires (15.4).

## 15.3 Les opérations cyber

### 15.3.1 L'onglet Cyber

![L'onglet Cyber : posture, opérations en cours et intrusions détectées](img/geo-cyber.webp)

L'en-tête de l'onglet indique le nombre d'équipes cyber disponibles : « équipes libres : 2 sur 2 ». Chaque opération en préparation ou en cours occupe une équipe.

Vient ensuite la ligne **Posture défensive**, avec trois boutons dont un seul est allumé :

| Bouton | Bulle d'aide (sur le libellé) |
|---|---|
| **Normale** | — |
| **Renforcée** | réussite adverse −15 points, détection +15, nos ordres +1 min |
| **Maximale** | −30, +30, ordres +3 min et une équipe mobilisée |

Un clic sur un bouton change la posture de votre camp. La bulle d'aide s'affiche en laissant le pointeur sur le libellé **Posture défensive :** ; le volume 2, chapitre 9.1, explique ce que ces chiffres recouvrent.

Une phrase d'aide rappelle ensuite comment lancer une opération (15.3.2) et les règles de réussite affichées par l'interface.

### 15.3.2 Lancer une opération

Les opérations cyber se lancent depuis la carte, jamais depuis la fenêtre. Faites un clic droit sur un contact, ou ouvrez le menu radial sur lui (6.3.1), puis choisissez **Opération cyber** : un sous-menu propose six opérations, chacune suivie de son niveau d'escalade (« niveau 2 »). Une opération au-dessus de votre niveau autorisé est marquée « niveau 3 : dépassement » : elle part quand même, et compte comme un dépassement si l'adversaire vous l'attribue (volume 2, chapitre 9.1.4).

![Le sous-menu Opération cyber (Cyber operation) sur un contact](img/geo-radial.webp)

| Opération | Niveau |
|---|---|
| reconnaissance | 1 |
| coupure de réseau | 2 |
| brouillage du commandement | 2 |
| neutralisation d'un radar | 2 |
| paralysie d'une base | 3 |
| produits spatiaux | 2 |

L'opération vise l'unité qui se trouve derrière le contact. Il n'est pas nécessaire d'avoir sélectionné une de vos unités : ce sont les équipes cyber du camp qui agissent. Une fois l'opération choisie, un message bref confirme l'envoi (« Opération cyber « reconnaissance » lancée contre le contact 312 », suivi pour un dépassement de « dépassement (niveau 3 pour 2 autorisé) : compté s'il nous est attribué ») et la ligne apparaît dans l'onglet Cyber.

Le choix de l'opération selon la cible, et l'effet de chacune, sont décrits au volume 2, chapitre 9.1.

### 15.3.3 Suivre ses opérations

La partie **Nos opérations** liste les opérations de votre camp, les plus récentes en haut, en quatre colonnes :

| Colonne | Contenu |
|---|---|
| **Opération** | le nom de l'opération et, en dessous, sa chance de réussite (« chance 60 % ») |
| **Cible** | le contact visé, par son numéro, ou le nom de l'unité quand elle est connue |
| **État** | l'état de l'opération, avec entre parenthèses le temps restant quand il y en a un |
| (sans titre) | le bouton **Annuler** tant que l'opération est en préparation |

Les états possibles :

| État | Temps entre parenthèses |
|---|---|
| **en préparation** | temps avant la fin de la préparation |
| **effet en cours** | temps avant la fin de l'effet |
| **échec** | — |
| **terminée** | — |
| **annulée** | — |
| **cible perdue** | — |

Sous l'état, une mention en couleur d'alerte signale qu'une opération a été repérée : **détectée par l'adversaire**, ou **attribuée à notre camp** si l'adversaire l'a en plus attribuée à votre camp.

**Annuler** retire une opération encore en préparation et libère son équipe. Une fois l'effet commencé, le bouton disparaît.

Quand votre camp n'a lancé aucune opération, la partie affiche « Aucune opération. »

### 15.3.4 Les intrusions détectées

La partie **Intrusions détectées** liste les opérations adverses que votre camp a repérées, une par ligne : l'heure de la détection, le nom de l'opération, l'unité visée et, le cas échéant, la mention **attribuée à l'adversaire**. Sans intrusion repérée, elle affiche « Aucune intrusion détectée. »

Une intrusion détectée déclenche aussi, si vous l'avez laissé actif, l'arrêt automatique correspondant (15.5).

## 15.4 Sur la carte

### 15.4.1 La couche Territoires

Le menu Affichage › **Territoires** colore les territoires des pays engagés (5.4) :

- bleu acier pour les pays de votre camp ;
- brique pour ceux du camp adverse ;
- gris pour les pays neutres.

Chaque territoire est rempli d'une teinte très légère et cerné d'un trait fin de la même couleur, qui laisse lire la carte dessous. La légende de la carte porte l'entrée **Territoire contrôlé**, avec ses couleurs, dès que des territoires sont visibles à l'écran (5.8).

![La couche Territoires dans le scénario Crise sur la Baltique](img/geo-territories.webp)

Le dessin est relu de lui-même : un pays neutre qui rejoint un camp change de couleur sans que vous ayez rien à faire, dans la minute qui suit. Le choix d'afficher ou non la couche est conservé d'une session à l'autre.

### 15.4.2 Le menu radial

Sur la carte, la géopolitique n'ajoute qu'une seule entrée aux menus : **Opération cyber**, sur un contact, décrite en 15.3.2. Les décisions politiques et l'escalade ne se commandent que depuis la fenêtre.

## 15.5 Au journal, aux arrêts et au débriefing

**Au journal.** La fenêtre Journal des engagements (chapitre 8) enregistre les événements politiques et cyber de votre camp : demande de passage à un niveau, accord, refus pour légitimité insuffisante, désescalade, dépassement, frappe sur un pays neutre, franchissement d'un niveau par l'adversaire (« vous pouvez y monter sans délai »), décision prise, passage des alliés en armes tenues, défaite politique, et chaque étape des opérations cyber (préparation, réussite, échec, fin de l'effet, annulation, cible perdue, détection, attribution, intrusion). Le filtre **Géopolitique** du journal n'affiche que ces lignes.

**Aux arrêts automatiques.** Quatre arrêts concernent la géopolitique (4.2) : **Dépassement adverse**, **Intrusion cyber détectée**, **Jauge critique** (opinion ou cohésion qui approche de son seuil) et **Événement du scénario**. L'encart d'arrêt en donne la raison ; pour une intrusion, son bouton centre la carte sur l'unité visée. Ces arrêts se règlent comme les autres, dans le menu Temps ou dans les Options (17.4).

**À la fin et au débriefing.** L'effondrement de l'opinion nationale d'un camp termine la simulation ; l'encart de fin et l'onglet **Résultat** du débriefing en donnent la raison (4.4). Un événement du scénario peut aussi y mettre fin. Quand la géopolitique est active, l'onglet **Résultat** ajoute le score politique de chaque camp, moyenne de ses jauges (16.2).
