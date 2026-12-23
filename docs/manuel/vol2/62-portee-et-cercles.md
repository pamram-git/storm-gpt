## 6.2 Portée et cercles de portée

Une arme de STORM n'a pas une portée mais trois :

- la **portée publiée**, donnée de la base, fixée par domaine de la cible (contre avions, contre navires, contre cibles terrestres, contre sous-marins), avec sa **portée minimale** ;
- la **portée cinématique** d'un missile, recalculée au moment du tir à partir des altitudes et des vitesses du tireur et de la cible : ce que le missile peut réellement voler, ici et maintenant ;
- la **distance de tir**, part de la portée que vos unités s'accordent avant d'ouvrir le feu d'elles-mêmes, réglée par la doctrine.

Ce que l'interface affiche (fiche d'unité, cercles sur la carte, menus de tir) est toujours la portée publiée. Ce que l'unité emploie pour décider seule d'un tir est la plus courte des trois. Ce sous-chapitre explique comment elles se combinent, puis ce que représentent les cercles de portée.

### 6.2.1 La portée publiée et la portée minimale

:::fiche Enveloppe publiée d'une arme
**Déclenchement** : tout tir, ordonné ou automatique.
**Ce que fait l'unité** : elle mesure la distance horizontale entre elle et le point visé (la position du contact dans l'image tactique de son camp), sans tenir compte de la différence d'altitude. L'arme doit atteindre le domaine de la cible (une portée nulle contre ce domaine l'exclut), la cible doit être dans le secteur de tir du lanceur, et la distance doit être comprise entre la portée minimale et la portée maximale de l'arme contre ce domaine.
**Valeurs** : portée maximale et portée minimale par domaine : données de la base. Une arme peut porter loin contre un navire et pas du tout contre un avion, ou l'inverse.
**Réglage** : automatique.
**IA** : identique.
**Journal** : un tir hors de l'enveloppe est refusé et le Journal des engagements l'indique : « {0} : tir de {1} sur {2} impossible, cible à {3} km sous la portée minimale de {4} km » ou « {0} : tir de {1} sur {2} impossible, cible à {3} km au-delà de la portée de {4} km ».
**Limites** : la portée publiée est celle d'un tir dans les meilleures conditions ; elle ne dit rien de ce qu'un missile peut voler depuis une autre altitude ou contre une cible qui s'enfuit (6.2.2). Les mines n'ont pas de portée de tir : elles sont posées dans une zone.
:::

Dans le menu « Attaquer avec… » d'un contact, une arme qui ne peut pas le viser reste dans la liste, grisée, avec sa raison : « sous la portée minimale ({0} km) » ou « hors de portée (cible à {0} km) ». Dans la fenêtre « Tirer : {0} », ouverte par le bouton « Tirer » d'une arme de la fiche d'unité, les contacts au-delà de la portée publiée sont marqués « hors de portée », et la fenêtre affiche « Aucun contact à portée de cette arme. » s'il n'y en a aucun.

### 6.2.2 La portée cinématique des missiles

Un missile de STORM vole selon un modèle d'énergie : poussée pendant la combustion, puis traînée, plus forte en air dense et en virage. Ce modèle est calé pour que le missile retrouve sa portée publiée lors d'un **tir de référence**, propre à sa famille ; tiré dans d'autres conditions, il porte plus ou moins loin.

| Famille | Tir de référence (hypothèses STORM de la base) |
|---|---|
| Missile air-air | tir face à face à 10 000 m, tireur à 300 m/s, cible à 10 000 m arrivant à 300 m/s |
| Missile sol-air | départ du sol (10 m), immobile, pente de 1,2 rad (environ 69°), cible fixe à 5 000 m |
| Missile air-surface | tiré à 5 000 m et 250 m/s vers une cible fixe au niveau de la mer |
| Missile surface-surface | tiré d'un lanceur au niveau de la mer (10 m), pente de 0,2 rad (environ 11°), cible fixe au niveau de la mer |
| Bombe planante | larguée en palier à 250 m/s, à son altitude maximale de largage (donnée de la base) ou, à défaut, à 10 000 m |
| Bombe guidée à chute libre | larguée en palier à ses altitude et vitesse maximales de largage (données de la base) ou, à défaut, à 5 000 m et 300 m/s |

Quand un missile de croisière ou antinavire ne publie pas ses altitudes de vol, la base lui donne un profil type (hypothèses STORM) : croisière à 50 m pour un missile d'attaque au sol, à 15 m pour un antinavire, puis phase terminale à 10 m au plus sur les 10 derniers kilomètres.

:::fiche Portée cinématique
**Déclenchement** : chaque fois qu'une unité envisage de tirer d'elle-même un missile, une bombe planante ou une autre munition dotée d'un modèle de vol.
**Ce que fait l'unité** : elle calcule la distance que la munition peut réellement parcourir à partir de quatre paramètres :

| Paramètre | Origine | Effet |
|---|---|---|
| Altitude du tireur | position du tireur (10 m au moins) | plus haut, l'air est moins dense : le missile porte plus loin |
| Vitesse du tireur | vitesse de l'avion ; nulle pour un navire, une batterie ou un véhicule | un avion rapide donne son élan au missile |
| Altitude de la cible | image tactique du camp | contre un avion, le missile vole à l'altitude de sa cible |
| Vitesse de rapprochement | vitesse et cap du contact, projetés sur la ligne de visée | positive si la cible s'approche, négative si elle s'éloigne |

Contre un avion, la portée cinématique est la distance que le missile parcourt à l'altitude de sa cible jusqu'à ne plus pouvoir manœuvrer, augmentée du chemin que la cible fait vers lui pendant ce temps (ou diminuée de celui qu'elle fait en s'éloignant). Contre un navire ou une cible terrestre, le missile suit son profil de vol (altitude de croisière, puis altitude terminale sur la dernière partie du trajet) ; la portée cinématique est la plus longue distance de tir à laquelle il arrive encore sur sa cible.
**Valeurs** :

| Grandeur | Hypothèse STORM |
|---|---|
| Lancement depuis la surface (navire, batterie, véhicule) | vitesse initiale nulle, montée à 0,6 rad (environ 34°) contre un avion, 0,3 rad (environ 17°) contre une cible de surface ou terrestre |
| Lancement depuis un aéronef | à la vitesse de l'aéronef, en palier |
| Arrondi des altitudes (tireur et cible) | par tranches de 500 m |
| Arrondi des vitesses (tireur et rapprochement) | par tranches de 25 m/s |
| Fin de vol d'un missile à moteur-fusée | vitesse sous sa vitesse minimale de manœuvre, une fois la combustion terminée |
| Fin de vol d'un missile aérobie | carburant épuisé et vitesse sous 85 % de sa vitesse de croisière, ou sous sa vitesse minimale |
| Fin de vol, tous missiles | contact avec la surface, ou durée de vol maximale (20 h) |

Altitude de croisière, altitude terminale, vitesse minimale et tables de vitesse : données de la base.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre. Un missile qui manque d'énergie avant sa cible finit « à court d'énergie » dans le Journal des engagements.
**Limites** : la cible est supposée garder sa vitesse de rapprochement du moment ; une cible qui fait demi-tour après le tir allonge le trajet et peut épuiser le missile. Les arrondis rendent le calcul approché à une tranche près.
:::

Les tendances, toutes établies par le modèle de vol, se résument ainsi :

- un missile tiré bas et lentement porte beaucoup moins loin que sa portée publiée : l'air dense freine le missile pendant tout son vol ;
- contre une cible qui s'éloigne, la portée s'effondre : le missile doit la rattraper au lieu de la rencontrer ;
- contre une cible qui arrive de face, elle s'allonge du chemin que fait la cible ;
- un missile aérobie (statoréacteur, turboréacteur) vole plus loin en altitude qu'à basse altitude.

Exemple : l'AIM-120C AMRAAM a une portée publiée de 90 km (donnée de la base), calée sur le tir de référence air-air. Un chasseur à 10 000 m et 300 m/s, face à un avion qui vient vers lui au même niveau et à la même vitesse, retrouve ces conditions : sa portée cinématique vaut environ 90 km ; un avion tirant sur un avion prend 45 % de cette portée (2.8.1) : il tire de lui-même vers 40 km. Une batterie sol-air qui tire le même missile, avec la distance de tir par défaut de 85 % (6.2.3), l'engagerait vers 76 km. Le même chasseur, plus bas et plus lent, ou face à un avion qui s'éloigne, attend d'être bien plus près, alors que son cercle de portée affiche toujours 90 km.

:::attention
La portée publiée borne toujours le tir automatique : même si la portée cinématique calculée la dépasse (tir de très haut, cible rapide arrivant de face), l'unité ne tire pas au-delà de la portée publiée.
:::

### 6.2.3 La distance de tir

:::fiche Distance de tir automatique
**Déclenchement** : une unité tire d'elle-même, en armes libres contre le domaine du contact (en armes restreintes, sur un contact identifié ou jugé hostile par l'IFF), ou sur un contact qu'on lui a ordonné d'attaquer.
**Ce que fait l'unité** : elle ne tire que si la distance au contact est au plus égale à sa limite de tir, puis choisit parmi ses lanceurs prêts celui dont l'arme a la plus grande portée publiée. La limite de tir dépend du type d'arme :

| Arme | Limite de tir |
|---|---|
| Missile, bombe planante ou guidée (munition à modèle de vol) | la plus courte de : portée publiée, distance de tir × portée cinématique |
| Torpille filoguidée et autres armes sans modèle de vol | distance de tir × portée publiée |
| Torpille sans fil | portée publiée × la plus petite valeur entre la distance de tir et 33 % |
| Missile air-air tiré par un avion sur un avion | la plus courte de la portée publiée et de la portée cinématique, × 45 % sur une cible qui se rapproche, × 25 % sur une cible qui s'éloigne (2.8.1) |

Elle ne tire jamais sous la portée minimale.
**Valeurs** : distance de tir par défaut (hypothèse STORM) : 85 % contre un aéronef (qui peut encore se dérober), 90 % contre un navire, une cible terrestre ou un sous-marin ; un avion qui tire sur un avion suit ses propres parts, 45 % et 25 % (2.8.1). Réglable de 30 à 100 % ; contre l'aérien, la valeur réglée remplace aussi les 45 % d'un avion.
**Réglage** : fenêtre Doctrine et ROE, rubrique « Emploi des armes », ligne « Distance de tir (part de la portée) » par domaine de la cible ; table de scénario `[[weapon_doctrine]]` (clés `side`, `unit` facultative, `domain`, `rounds`, `range_pct`), le réglage d'une unité l'emportant sur celui du camp.
**IA** : identique, avec les mêmes valeurs par défaut.
**Journal** : fenêtre Raisonnement de l'unité, par exemple « Armes libres : engage les {0} contact(s) à portée. ».
**Limites** : la torpille sans fil court vers le point où était la cible au moment du tir ; elle est donc tirée près, pour que son autodirecteur la retrouve là.
:::

« Par domaine de la cible : coups tirés sur une cible et distance de tir (part de la portée de l'arme). Défaut : 2 coups contre un aéronef à 85 %, une salve de 4 contre un navire et 1 coup sinon, à 90 %. »

Deux cas particuliers suivent leurs propres règles :

:::fiche Défense contre les munitions
**Déclenchement** : un navire ou une unité terrestre voit arriver une munition adverse qui vise une cible de surface ou terrestre.
**Ce que fait l'unité** : elle engage la munition la plus proche avec un missile ou un canon. La distance est ici mesurée en trois dimensions (altitude de la munition comprise).
**Valeurs** : limite de tir à 90 % de la portée (cinématique et publiée, comme ci-dessus), quelle que soit la doctrine. Contre un missile balistique : 40 % de la portée publiée et 40 % de la portée cinématique (hypothèses STORM), car un tir lointain sur une cible qui tombe à plusieurs kilomètres par seconde manque.
**Réglage** : automatique.
**IA** : identique.
**Journal** : Journal des engagements (tir de l'unité, avec la munition visée).
**Limites** : les obus et les tirs indirects non guidés ne sont pas engagés.
:::

:::fiche Largage d'une bombe à chute libre
**Déclenchement** : un aéronef doit larguer une bombe à chute libre sur un point.
**Ce que fait l'unité** : la salve attend que la trajectoire de la bombe, calculée depuis l'altitude et la vitesse de l'avion jusqu'au sol de la cible, atteigne le point visé. La portée de la bombe dépend donc entièrement de l'avion qui la largue.
**Valeurs** : sans objet (calcul de la chute à chaque instant).
**Réglage** : altitude et vitesse de l'avion (plan de vol, fiche d'unité).
**IA** : identique.
**Journal** : aucun propre.
**Limites** : une bombe larguée bas et lentement tombe court : l'avion doit s'approcher davantage.
:::

### 6.2.4 Tir ordonné et tir automatique

Les deux chemins n'emploient pas la même portée :

| Chemin | Portée vérifiée |
|---|---|
| Tir automatique (armes libres ou restreintes) | limite de tir : distance de tir et portée cinématique (6.2.3) |
| Ordre d'attaque (menu du contact, « Attaquer avec la sélection ({0}) ») | acceptation selon la portée publiée ; le tir, ensuite, selon la limite de tir |
| Tir direct (fenêtre « Tirer », menu « Attaquer avec… ») | portée publiée et portée minimale seulement |

Un ordre d'attaque est accepté par une unité qui a une arme atteignant le domaine du contact ; sinon : « Aucune unité de la sélection n'a d'arme qui atteigne C{0} ». La fenêtre Raisonnement de l'unité compare alors la distance à la plus longue portée publiée de ses armes encore approvisionnées : « Attaque C{0} : à portée ({1} km), tire dès qu'une arme est prête. » ou « Attaque C{0} : hors de portée ({1} km pour {2} km), s'en rapproche. ». Une unité qui s'affiche « à portée » peut donc encore attendre pour tirer : elle attend que le contact entre dans sa limite de tir.

:::attention
Le tir direct ne calcule pas la portée cinématique. Un missile que vous tirez vous-même à la limite de sa portée publiée, depuis basse altitude ou sur une cible qui s'éloigne, peut tomber à court d'énergie avant elle. Le tir automatique, lui, ne gaspille pas ses munitions ainsi.
:::

:::conseil
Pour allonger la portée de vos missiles air-air, tirez de haut et vite, sur une cible qui vient vers vous. À l'inverse, pour échapper à un missile adverse, descendez et tournez-lui le dos : sa portée cinématique fond (voir aussi l'esquive et la mise en faisceau, 2.5).
:::

### 6.2.5 Les cercles de portée sur la carte

:::fiche Cercles de portée de l'unité sélectionnée
**Déclenchement** : le bouton « Portées » de la barre d'outils est enfoncé, et une unité vivante est sélectionnée sur la carte.
**Ce que fait l'interface** : elle trace autour de l'unité un cercle par sorte d'arme et par sorte de capteur, chacun à sa plus longue portée, avec son libellé posé sur le cercle ; les cercles se mettent à jour chaque seconde et suivent l'unité. Un encadré, en bas à droite au-dessus de l'échelle des distances, reprend tous les cercles avec leur couleur et leur trait, lisible même quand un cercle sort de l'écran.

| Trait | Ce qu'il représente | Libellé |
|---|---|---|
| Plein, rouge ou rose | portée publiée la plus longue de chaque sorte d'arme (missile, canon, roquette, bombe, torpille), tous domaines confondus | la sorte d'arme, la portée, puis entre parenthèses les domaines où elle atteint ce maximum, par exemple « missile 150 km (aérien, surface) » ; la distance suit vos unités de mesure |
| Pointillé fin, même couleur | portée pratique d'une arme de tir direct d'un véhicule, quand elle est plus courte que sa portée maximale | « {0} : tir {1} » |
| Tirets | portée de chaque sorte de capteur allumé (radar, ESM, visuel, IR, sonars) | « (5 m², 50 %) » pour un radar qui a une portée de référence, « (max.) » sinon |

**Valeurs** : les portées des armes sont les portées publiées (données de la base) ; la portée pratique est la distance la plus longue à laquelle un équipage arrêté ouvre de lui-même le feu sur un char vu de face avec au moins 15 % de chances de coup au but (hypothèse STORM, voir 4.3). La portée d'un radar est celle de détection d'une cible de 5 m² avec 50 % de chances par balayage (voir 5.1).
**Réglage** :
- bouton « Portées » de la barre d'outils (« Portées des capteurs et des armes de l'unité sélectionnée »), ou menu Affichage › « Portées de l'unité sélectionnée » ; le choix est conservé d'une session à l'autre ;
- Options › Affichage › « Portées affichées » : « armes et capteurs » (par défaut), « armes » ou « capteurs ».

**IA** : sans objet (aide à l'affichage).
**Journal** : quand les cercles sont actifs, la légende de la carte rappelle « Cercles de portée de l'unité sélectionnée : voir l'encadré en bas à droite. ».
**Limites** :
- les cercles d'armes montrent la portée publiée, pas la portée cinématique ni la distance de tir (6.2.2 et 6.2.3) : un avion ennemi dans le cercle d'un missile n'est pas forcément atteignable, surtout s'il est bas ou s'éloigne ;
- un seul cercle par sorte d'arme : celui de l'arme qui porte le plus loin ; les portées contre les autres domaines et les portées minimales ne sont pas tracées sur la carte (elles figurent dans la fiche de la base, ci-dessous) ;
- le cercle est tracé tant que le lanceur figure sur la fiche, même vide ou hors d'action ; les leurres et les mines n'ont pas de cercle ;
- les capteurs éteints n'ont pas de cercle ; le cercle d'un capteur ne tient compte ni du relief, ni de l'horizon, ni de la signature réelle de la cible ;
- une seule unité à la fois : celle qui est sélectionnée.
:::

Les mêmes portées apparaissent ailleurs dans l'interface :

- la **fiche d'unité**, rubrique « Armement » : le survol d'une arme affiche sa plus longue portée publiée ; le survol d'un capteur, sa portée ;
- la **fiche de la base** (lien depuis le nom d'une arme, d'un capteur ou d'une plate-forme) : un bloc « Portées » dessine en cercles concentriques chaque portée, avec son domaine (« contre avions », « contre navires », « contre cibles terrestres », « contre sous-marins »), la « portée minimale » en tirets, et pour un capteur sa « portée maximale » et la « détection d'une cible de 5 m² ». Pour une plate-forme, le titre devient « Portées · plus longue portée de chaque arme et de chaque capteur ». Quand les portées sont trop différentes, le dessin passe en échelle logarithmique : « Échelle logarithmique (portées trop différentes pour une échelle linéaire) : chaque cercle gris vaut dix fois le précédent. » ;
- l'**éditeur de scénarios** : la case « Portées » trace les « Cercles de détection (trait fin) et de portée des armes (tirets) des unités sélectionnées, ou de toutes si aucune ne l'est » (voir le volume 4).

:::conseil
Avant d'engager, sélectionnez votre unité et réglez les portées affichées sur « armes ». Un contact dans le cercle n'est qu'un candidat : s'il vole bas ou s'éloigne, rapprochez-vous, ou laissez l'unité tirer d'elle-même en armes libres ; elle attendra la bonne distance au lieu de gaspiller un missile.
:::
