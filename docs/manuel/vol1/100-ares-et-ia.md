# 10. Le mode Ares et l'IA

En temps normal, l'écran ne vous montre que ce que sait votre camp : vos unités, et les contacts que vos capteurs ont détectés. Le **mode Ares** lève ce voile : il affiche le théâtre tel qu'il est, avec les unités des deux camps et les décisions du commandant confié à l'IA. Ce chapitre décrit comment l'activer, ce qu'il change à l'écran, et comment lire la fenêtre **Décisions de l'IA**.

Le fonctionnement de l'IA elle-même, c'est-à-dire ce qu'elle sait, comment elle choisit ses efforts et ce que changent sa doctrine, son profil et sa difficulté, est le sujet du volume 3.

## 10.1 Le mode Ares

### 10.1.1 Activer et quitter le mode

Le mode Ares s'active de trois façons :

| Geste | Où |
|---|---|
| **Affichage › Mode Ares (la vérité, toutes les unités)** | barre de menus (chapitre 3) |
| **Ctrl+Maj+A** | jeu de touches Wargame ; le jeu STORM d'origine n'a pas de touche pour ce mode (annexe A) |
| bouton **Passer en mode Ares** | fenêtre Décisions de l'IA (10.2) |

La première demande ouvre un écran d'accès restreint, **MODE ARES**. Il rappelle ce que montre le mode : la vérité du théâtre, toutes les unités des deux camps et les intentions de l'IA, réservées à l'arbitre et au débriefing. Il demande un **code d'accès**. **Valider** (ou Entrée) contrôle le code : « ACCÈS AUTORISÉ » ouvre le mode, « CODE REFUSÉ » laisse le champ ouvert pour un nouvel essai. **Annuler** (ou Échap) ferme l'écran sans rien changer.

![L'écran d'accès au mode Ares (ici en anglais : « Access code », « Cancel », « Enter »)](img/ares-prompt.webp)

Le code n'est demandé qu'une fois par lancement de STORM. Ensuite, le mode s'active et se quitte sans nouvelle question, jusqu'à la fermeture de l'application.

Pour quitter le mode, reprenez le même menu ou le même raccourci. Vous pouvez aussi cliquer sur le témoin **ARES** du bandeau (son infobulle dit « Cliquer pour quitter le mode Ares »), ou sur le bouton **Quitter le mode Ares** de la fenêtre Décisions de l'IA. Dans le menu Affichage, la coche de l'entrée suit l'état du mode.

### 10.1.2 Ce qui change à l'écran

Tant que le mode est actif, le témoin **ARES** s'affiche dans la zone de messages, à droite du bandeau (chapitre 3, section 3.4.3). Le reste de l'écran change ainsi :

| Élément | Hors mode Ares | En mode Ares |
|---|---|---|
| Carte | vos unités et vos contacts | toutes les unités des deux camps, à leur position réelle, avec leur symbole et leur nom |
| Munitions en vol | les vôtres, et celles de l'adversaire que votre camp a repérées | toutes |
| Couche **Missions** | les zones de vos missions | en plus, les zones des missions adverses, en tirets à leur couleur (chapitre 9) |
| Couche **Réseaux de communication** | vos réseaux | en plus, les réseaux et les brouilleurs adverses (chapitre 13) |
| Couches **Espace** et **Brouillage** | ce que sait votre camp | les satellites et les brouilleurs des deux camps (chapitre 14) |
| Journal des engagements | les événements que votre camp connaît | les événements des deux camps (chapitre 8) |
| Plan des missions | les missions de votre camp | les missions des deux camps (chapitre 9) |
| Fenêtre Décisions de l'IA | vide, avec un bouton pour passer en mode Ares | les décisions du commandant adverse (10.2) |

![« L'IA à Kaliningrad » en mode Ares : les groupements adverses apparaissent en rouge avec leurs liaisons, et le témoin ARES est allumé à droite du bandeau](img/ares-missions.webp)

En mode Ares, une unité adverse se sélectionne d'un clic comme les vôtres. Le bandeau de sélection affiche alors son nom, avec la mention « unité hors de votre commandement ». Ses informations s'ouvrent dans les fenêtres comme pour une unité de votre camp. En revanche, vous ne pouvez pas lui donner d'ordre : les commandes de mouvement et d'attaque ne s'appliquent qu'à vos unités.

Le mode Ares ne change rien à la simulation : vos unités ne voient pas plus loin, l'IA ne sait rien de plus, et quitter le mode vous ramène exactement à votre image tactique.

:::attention
Le mode Ares montre la vérité de l'arbitre : la position réelle de toutes les unités et les intentions de l'adversaire. Il sert à contrôler un scénario, à regarder une simulation confiée entièrement à l'IA, ou à comprendre après coup ce qui s'est passé. Si vous l'ouvrez en cours de simulation, vous commandez avec des informations que votre camp n'a pas.
:::

### 10.1.3 Le mode Ares et le débriefing

Le débriefing montre lui aussi la vérité de l'arbitre, sans code d'accès : pertes des deux camps, objectifs, et décisions de l'IA dans l'onglet **Intentions de l'IA** (chapitre 16). Le mode Ares est donc l'outil de la simulation en cours ; le débriefing, celui de l'analyse.

## 10.2 La fenêtre Décisions de l'IA

### 10.2.1 Ouvrir la fenêtre

La fenêtre s'ouvre par **Fenêtres › Décisions de l'IA**, par **Maj+F5** dans le jeu de touches Wargame, ou par **F5** dans le jeu STORM d'origine (annexe A).

Ouvrir la fenêtre alors que le mode Ares est coupé demande aussi le passage en mode Ares, avec le code d'accès s'il n'a pas encore été donné. Si vous annulez, la fenêtre reste ouverte et affiche « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. », avec un bouton **Passer en mode Ares**.

### 10.2.2 Lire la fenêtre

En mode Ares, l'en-tête donne le titre **Décisions de l'IA**, le nombre de décisions affichées et le bouton **Quitter le mode Ares**. En dessous, une ligne par décision, **les plus récentes en haut**. Chaque ligne donne :

- l'**heure** de la décision, au format de l'horloge de la simulation ;
- le **camp** qui a décidé ;
- la **décision en clair**.

Les décisions du niveau **théâtre** (prise de commandement, effort principal, changement d'effort) s'écrivent en caractères plus marqués, et leur heure dans une couleur à part. Les décisions des niveaux opératif et tactique (missions créées, enchaînées, annulées ou terminées, demandes de prises de vue aux satellites, immersion des sous-marins, brouilleurs allumés ou éteints, tirs d'artillerie) s'écrivent en caractères ordinaires.

Le journal suit aussi, pas à pas, les **frappes et suppressions des défenses**, celles de l'IA comme les vôtres : le départ de chaque avion (« Aéronef 12 (STRIKE-1) : départ vers la zone de frappe, à 140 km. »), son retour et sa cause (munitions tirées, 5 min dans la zone sans tir, carburant ou rappel), puis la fin de la mission (« Mission STRIKE-1 terminée : au moins un tir sur ses cibles. »). Une frappe à distance de sécurité y note le départ vers la ligne de largage, son atteinte, le largage ou le retour sans largage. Le brouillage d'accompagnement d'une escorte y note chaque mise en marche et chaque arrêt de ses brouilleurs.

![La fenêtre Décisions de l'IA (ici en anglais) : prise de commandement de 60 unités, effort principal à l'ouest, puis les missions créées pour le servir](img/ai.webp)

La fenêtre garde les **80 dernières décisions** et se met à jour toutes les 2 secondes. Elle n'a ni filtre ni tri. Pour filtrer par niveau (Toutes, Théâtre, Opératif, Tactique) ou pour relire toutes les décisions depuis le début, ouvrez l'onglet **Intentions de l'IA** du débriefing (chapitre 16, section 16.5).

Un clic sur une ligne ne sélectionne rien et ne déplace pas la carte. Pour voir sur la carte ce que décrit une décision, activez la couche **Missions** (menu Affichage) : en mode Ares, elle dessine les zones des missions adverses, que la fenêtre nomme par leur nom (par exemple « Mission DEF-1 »). Si aucune décision n'a encore été prise, la fenêtre affiche « Aucune décision ».

:::conseil
Les nombres qui apparaissent dans certaines lignes (forces estimées, notes, rapports de forces) sont les estimations du commandant adverse, faites à partir de ce que voient ses capteurs, et non les valeurs réelles. Le volume 3, chapitre 7, explique comment lire chaque type de décision.
:::

## 10.3 Le camp que commande l'IA

Le scénario décide quel camp l'IA commande, ou s'il en commande deux. L'écran l'indique avant le lancement et pendant la simulation :

- sur l'**écran d'accueil**, le résumé du scénario choisi donne, à la ligne **IA**, pour chaque camp confié à l'IA, une phrase du type « rouge commandé par l'IA : doctrine Russie, profil prudent, niveau vétéran » (chapitre 1, section 1.5) ;
- dans le **briefing** (menu STORM), la rubrique **Adversaire** reprend la même phrase ;
- au lancement, la première décision affichée dans la fenêtre Décisions de l'IA est la **prise de commandement** : nombre d'unités confiées, doctrine, profil et difficulté.

Quand le résumé ne comporte pas de ligne IA, l'adversaire suit des ordres écrits à l'avance dans le scénario : la fenêtre Décisions de l'IA reste alors vide, même en mode Ares.

L'annexe B indique, scénario par scénario, si l'adversaire est scripté ou commandé par l'IA, avec ses réglages. La façon de confier un camp à l'IA dans un scénario que vous créez est décrite au volume 3, chapitre 8, et au volume 4.

Pour aller plus loin sur l'IA elle-même :

| Sujet | Volume 3 |
|---|---|
| Ce qu'est le commandant de l'IA, ce qu'il s'interdit | chapitre 1 |
| Ce qu'il sait : sa carte de situation | chapitre 2 |
| Comment il passe d'un objectif à des ordres | chapitre 3 |
| Profils et difficulté | chapitre 4 |
| Ce qu'il fait dans chaque milieu | chapitre 5 |
| Les doctrines, paramètre par paramètre | chapitre 6 |
| Le journal des décisions, ligne par ligne | chapitre 7 |

## 10.4 Déléguer une partie de votre camp à l'IA

**Commandement › Déléguer à l'IA…** ouvre la boîte **Délégation à l'IA**. Son titre dit si une délégation est **active** ou s'il n'y en a **aucune**.

![La boîte Délégation à l'IA (Delegation to the AI), sans délégation en cours : composantes, nations alliées et commandant IA (doctrine, profil, niveau)](img/delegation.webp)

| Partie | Ce qu'elle contient |
|---|---|
| Composantes confiées | trois cases : **air**, **mer**, **terre** |
| Nations confiées, alliés | une case par nation de votre camp, avec son nombre d'unités |
| Commandant IA | trois listes : la doctrine (**OTAN** ou **Russie**), le profil et le niveau ; par défaut OTAN, méthodique, vétéran |

Cochez au moins une composante ou une nation, puis **Confier**. Un commandant IA commande alors les unités choisies et leurs missions. Il compte les unités que vous gardez comme amies (couverture, appui), sans leur donner d'ordre. Vous gardez le reste, les règles d'engagement du camp et l'escalade. Une unité confiée porte, dans sa fiche, la ligne **Commandement : commandé par l'IA**.

**Reprendre la main** rend tout votre camp à votre commandement. Les listes du commandant ne se changent pas pendant une délégation : reprenez la main, puis déléguez de nouveau. La délégation et la reprise sont des ordres enregistrés : le rejeu les joue au même instant. Leur effet est détaillé au volume 3, chapitre 8.
