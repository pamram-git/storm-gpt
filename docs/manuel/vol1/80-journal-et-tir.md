# 8. Le journal et les règles de tir

Ce chapitre réunit les commandes de l'interface qui touchent au tir : les états d'armes de vos unités, la fenêtre qui consigne les engagements et les règles du jeu qui décident de l'emploi de vos armes. Les gestes d'attaque (« Attaquer le contact sous le curseur », « Attaquer avec… (arme et salve) », « Annuler l'attaque ») sont décrits au chapitre 6, section 6.6. Le fonctionnement des engagements est décrit au volume 2, chapitre 6.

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

![Le journal des engagements pendant Raid sur la Baltique : les filtres en haut, et une ligne repliée « ×2 » qui regroupe deux fins identiques](img/journal.webp)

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
- **Regrouper les répétitions**, cochée par défaut, réunit en une ligne les messages identiques rapprochés dans le temps. La ligne porte alors les heures de début et de fin (« 10:11:15 → 10:11:50 ») et le nombre de répétitions (« ×4 »). Les **rafales de canon** sont regroupées à part : toutes les rafales d'un même tireur, avec la même arme, sur la même cible, tirs et ratés compris, tiennent sur une seule ligne, même si d'autres lignes s'intercalent, tant que deux rafales se suivent à moins de deux minutes. La ligne se place à l'heure de la dernière rafale et compte les rafales (« ×12 ») ; un coup au but garde sa propre ligne. Décochée, la case montre chaque ligne.

**Les lignes.** Chaque ligne commence par l'heure de la simulation, suivie du texte de l'événement : qui tire quoi sur qui, avec quel résultat. Les lignes les plus récentes sont en haut. Un petit carré de couleur à gauche distingue les tirs, les coups au but, les avaries et pertes, les leurres et tirs refusés ; une perte a de plus un fond teinté, et les tirs manqués ou perdus s'écrivent en gris. Les trois dernières pertes de vos unités restent épinglées en tête de la fenêtre, quel que soit le filtre. Si rien ne s'est produit, la fenêtre affiche « Aucun engagement ».

Un clic sur une ligne mène à ce qu'elle nomme. Si la ligne concerne l'une de vos unités, cette unité est sélectionnée et la carte est centrée sur elle. Sinon, si la ligne cite un contact (« C12 »), la carte est centrée sur sa piste, sans rien sélectionner. Le pointeur posé sur une ligne le rappelle : « Cliquer pour aller à l'unité ou au contact nommé ». En mode Ares, le clic sélectionne aussi les unités adverses.

**Les munitions ennemies.** Une munition adverse qui menaçait votre camp (tirée ou accrochée sur une de vos unités, ou prise à partie par un de vos intercepteurs) a toujours une ligne de fin :

| Fin | Ligne |
|---|---|
| abattue par un de vos intercepteurs | la ligne d'interception le dit déjà : « Aster 30 de Forbin abat Kalibr (passage 4 m) » |
| abattue par l'intercepteur d'un autre camp | « Kalibr intercepté par Patriot PAC-3 de … », avec le son d'une interception |
| toute autre fin (elle manque, s'écrase, est leurrée, sa cible a disparu…) | « Kalibr perdu de vue » : votre camp ne sait pas ce qu'elle est devenue |

Vos propres munitions perdues portent leur cause, par exemple « Kalibr de … : cible disparue » quand une autre munition a déjà détruit la cible.

Le journal se met à jour chaque seconde. Il montre les événements que votre camp connaît ; en mode Ares, il montre ceux des deux camps, et son titre porte la mention du mode (chapitre 10). Le débriefing reprend les lignes qui ont produit un effet dans sa chronologie (chapitre 16).

## 8.3 Règles de tir à connaître

Quelques règles du jeu décident de l'emploi de vos armes sans que vous ayez à intervenir. Ce sont des simplifications de STORM, choisies pour que les combats restent lisibles et que vos réglages aient un effet clair ; elles valent pour les deux camps. Leur détail figure au volume 2, chapitres 2 et 6.

| Règle | Ce qu'elle change pour vous |
|---|---|
| **Un missile par cible** | Le réglage **Coups par cible** du milieu aérien (fenêtre Doctrine et ROE, partie Emploi des armes, section 9.4.2) fixe aussi le nombre d'intercepteurs que votre camp tire sur une même munition en approche (missile de croisière, drone d'attaque) : 1 avec « 1 », 2 au plus au-delà. Tant que vous le laissez sur « défaut », le camp en tire deux au plus. Navires, unités terrestres et avions appliquent la même limite. |
| **Les avions contre les munitions** | Un avion en vol prend à partie les munitions lentes et basses que voit votre camp, missiles de croisière et drones d'attaque (moins de 340 m/s, sous 3 000 m), avec ses missiles air-air et son canon ; jamais un missile balistique ou rapide, une bombe ou une roquette. |
| **Missile d'avion contre une munition** | Un missile air-air tiré par un avion qui atteint sa munition pendant que votre camp la suit encore la détruit une fois sur deux (50 %), quels que soient le missile et la munition. |
| **Le canon d'abord contre les cibles lentes** | Un chasseur qui a encore des rafales de canon ne tire aucun missile air-air sur un contact aérien lent (moins de 100 m/s : drone, leurre, avion lent) : il s'en approche pour le canon. Une fois ses obus épuisés, il reprend ses missiles. Les avions rapides restent à la charge des missiles. |
| **Les canons antiaériens au sol contre les drones** | La rafale d'un canon antiaérien terrestre (Gepard, Pantsir, site de défense…) sur une cible aérienne lente et basse (moins de 100 m/s, sous 1 000 m) l'abat une fois sur dix jusqu'à 1,5 km, moins au-delà (le quart à 3 km), de jour comme de nuit. Les mitrailleuses des chars gardent leur propre règle. |
| **La réserve de feu** | Les munitions gardées en réserve (section 6.2.3) ne partent que sur votre ordre d'attaque. |
| **Missiles infrarouges contre les petites munitions** | Un missile à autodirecteur infrarouge ne prend pas à partie une petite munition : missile antichar, roquette. Le seuil est une aire de jeu de 0,05 m² (la surface de la munition vue de face, au catalogue). Exception : un intercepteur infrarouge d'une unité terrestre, d'au plus 20 km de portée aérienne, accroche dès 0,02 m² une munition lente sans retour (drone d'attaque à hélice : moins de 100 m/s en vol et au catalogue). |
| **L'économie des munitions** | Règle facultative, désactivée par défaut. Activée, elle garde vos missiles coûteux pour les menaces qui les méritent (section 8.3.1). |

:::conseil
Contre des vagues de drones et de missiles de croisière, réglez « 1 » coup par cible aérienne : vos intercepteurs dureront deux fois plus longtemps. Gardez vos chasseurs en patrouille près des sites menacés : leur canon traite les drones lents sans gaspiller de missiles.
:::

### 8.3.1 L'économie des munitions

L'économie des munitions évite qu'une unité dépense un missile coûteux sur une cible bon marché. C'est une règle de jeu simple, sans prix des matériels : elle est **désactivée par défaut**.

| Terme | Ce qu'il recouvre |
|---|---|
| **Missile coûteux** | missile guidé de plus de 100 kg au lancement, ou de plus de 20 km de portée contre les aéronefs |
| **Cible bon marché** | munition lente sans retour (drone d'attaque : moins de 100 m/s en vol et au catalogue) ; aéronef de la catégorie « drone leurre » de la base (le Gerbera, par exemple) |
| **Menace proche** | cible à moins de 5 km, en distance oblique, du lanceur ou d'une de vos unités vivantes qu'un objectif « protéger » de votre camp couvre |

**Ce que fait la règle.** Pour une unité concernée, le tir automatique écarte les missiles coûteux face à une cible bon marché, sauf si c'est une menace proche. Les autres armes de l'unité restent disponibles : canon, missile léger. Une unité qui n'a que des missiles coûteux attend que la cible devienne une menace proche.

**Vos ordres.** **Attaquer avec…** et le bouton **Tirer** de la fiche (section 6.6), où vous choisissez l'arme, ne sont pas concernés. **Attaquer** (F1) laisse l'unité choisir son arme : face à un drone leurre lointain, elle applique alors la règle. C'est voulu : pour employer une munition chère, passez par **Attaquer avec…** et choisissez l'arme.

**Le réglage.** Fenêtre **Doctrine et ROE**, partie **Économie des munitions** (section 9.4.2) :

- la case **camp** active la règle pour toutes vos unités ;
- la liste **Réglage par unité** propose vos unités armées ; une fois l'unité choisie, une seconde liste règle **hériter** (le réglage du camp), **actif** ou **inactif**. Le réglage de l'unité l'emporte sur celui du camp.

![La partie Économie des munitions de la fenêtre Doctrine et ROE : la note, la case camp et le réglage d'une unité choisie dans la liste](img/doctrine-economy.webp)

Le réglage est enregistré dans la sauvegarde et repris au rejeu. Un scénario peut l'activer dès le début, pour l'un ou l'autre camp (volume 4, section 7.9).

:::conseil
Activez l'économie face à des vagues de drones et de leurres : vos missiles longue portée restent pour les avions et les missiles de croisière. Placez sous objectif « protéger » les unités que vous voulez couvrir à tout prix : une menace à moins de 5 km d'elles reçoit n'importe quel missile.
:::
