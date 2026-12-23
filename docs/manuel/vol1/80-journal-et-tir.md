# 8. Le journal et les règles de tir

Ce chapitre réunit les commandes de l'interface qui touchent au tir : les états d'armes de vos unités et la fenêtre qui consigne les engagements. Les gestes d'attaque (« Attaquer le contact sous le curseur », « Attaquer avec… (arme et salve) », « Annuler l'attaque ») sont décrits au chapitre 6, section 6.6. Le fonctionnement des engagements est décrit au volume 2, chapitre 6.

## 8.1 Les états d'armes

Chaque unité armée a des **règles d'engagement**, affichées sous trois valeurs : **Libres**, **Restreintes** et **Tenues**. Ailleurs à l'écran, on les lit sous la forme « armes libres », « armes restreintes », « armes tenues ».

Elles se règlent à trois niveaux. L'unité reprend le réglage de sa mission ou de sa formation, qui reprend celui du camp, tant que vous ne lui en donnez pas un en propre :

| Où | Commandes |
|---|---|
| **Fiche d'unité** (F2), ligne **Règles** | trois boutons **Libres**, **Restreintes**, **Tenues**, le bouton allumé étant le réglage en vigueur ; l'origine du réglage écrite à côté du titre ; un bouton **hériter** quand l'unité a son propre réglage ; une liste par milieu de contact (aérien, surface, sous-marin, terrestre) |
| **Fiche d'une formation** ou d'un groupe | les trois mêmes boutons, appliqués à toutes les unités vivantes ; un bouton reste allumé quand toutes les unités ont ce réglage |
| **Vue formation** (F7) | la barre d'outils au-dessus du tableau, pour toute la sélection ; la colonne **ROE** donne le réglage de chaque unité |
| **Doctrine et ROE** (Ctrl+F9) | les niveaux camp et mission (chapitre 9, section 9.4) |
| **Palette de commandes** (Ctrl+K) | les entrées « Règles : Libres », « Règles : Restreintes », « Règles : Tenues » pour la sélection |

Le bouton **hériter** abandonne le réglage propre de l'unité et reprend celui de sa formation, de sa mission ou du camp. Une unité adverse identifiée affiche son état d'armes dans sa fiche, sans bouton.

**Au clavier**, deux touches basculent les armes tenues :

- **A** met la sélection en armes tenues ; si elle l'est déjà, elle la rend aux règles héritées. Un message confirme : « Armes tenues pour N unité(s) » ou « Règles héritées pour N unité(s) ».
- **Ctrl+A** fait de même pour toutes les unités de votre camp.

Ces deux commandes figurent aussi au menu Commandement (« Armes tenues / héritées (sélection) ») et à l'annexe A.

:::conseil
Un réglage au niveau du camp, dans la doctrine, s'applique d'un coup à toutes les unités qui n'ont pas le leur : c'est plus rapide que de passer par chaque fiche.
:::

## 8.2 Le journal des engagements

La fenêtre **Journal des engagements** s'ouvre par **F4**, par **Ctrl+Shift+M** ou par le menu Fenêtres. Son titre est **Engagements**, suivi de deux nombres : les lignes affichées et les lignes reçues.

**Les filtres.** Une rangée de boutons choisit ce qui s'affiche :

| Bouton | Lignes affichées |
|---|---|
| **tout** | tout le journal |
| **pertes** | les unités perdues |
| **coups au but** | les coups au but, les avaries et les pertes |
| **tirs** | les tirs, le guidage, les leurres, les tirs manqués, refusés ou perdus |
| **Espace** | les passages de satellites et le renseignement spatial (chapitre 14) |
| **Géopolitique** | les événements politiques et cyber (chapitre 15) |
| **automatismes** | les décisions automatiques de vos unités (tactiques et logistique aériennes, immersion des sous-marins, ravitaillement des bases) et les liaisons de vos drones avec leur opérateur (volume 3, 7) |

Deux cases complètent les filtres :

- **mes unités seulement** n'affiche que les lignes qui concernent votre camp ;
- **Regrouper les répétitions**, cochée par défaut, réunit en une ligne les messages identiques rapprochés dans le temps. La ligne porte alors les heures de début et de fin (« 10:11:15 → 10:11:50 ») et le nombre de répétitions (« ×4 »).

**Les lignes.** Chaque ligne commence par l'heure de la simulation, suivie du texte de l'événement : qui tire quoi sur qui, avec quel résultat. Les lignes les plus récentes sont en haut. Un petit carré de couleur à gauche distingue les tirs, les coups au but, les avaries et pertes, les leurres et tirs refusés ; une perte a de plus un fond teinté, et les tirs manqués ou perdus s'écrivent en gris. Les trois dernières pertes de vos unités restent épinglées en tête de la fenêtre, quel que soit le filtre. Si rien ne s'est produit, la fenêtre affiche « Aucun engagement ».

Un clic sur une ligne mène à ce qu'elle nomme. Si la ligne concerne l'une de vos unités, cette unité est sélectionnée et la carte est centrée sur elle. Sinon, si la ligne cite un contact (« C12 »), la carte est centrée sur sa piste, sans rien sélectionner. Le pointeur posé sur une ligne le rappelle : « Cliquer pour aller à l'unité ou au contact nommé ». En mode Ares, le clic sélectionne aussi les unités adverses.

Le journal se met à jour chaque seconde. Il montre les événements que votre camp connaît ; en mode Ares, il montre ceux des deux camps, et son titre porte la mention du mode (chapitre 10). Le débriefing reprend les lignes qui ont produit un effet dans sa chronologie (chapitre 16).
