# 2. La carte de situation

## 2.1 Principe

La **carte de situation** est ce que croit le commandant. Elle n'est pas une copie du monde : elle est construite uniquement à partir de la vue de son camp (chapitre 1, 1.3), et elle mêle trois sortes de connaissances :

- ce que son camp voit **maintenant** : ses propres unités et les contacts confirmés de son image tactique ;
- ce dont il **se souvient** : les contacts que son image a perdus, gardés là où ils ont été vus, avec la distance qu'ils ont pu parcourir depuis ;
- ce qu'on lui a **dit** : le renseignement initial du scénario et les produits de ses satellites.

À partir de ces listes, la carte calcule à la demande quatre « couches » qui servent aux décisions :

| Couche | Question à laquelle elle répond | Où elle sert |
|---|---|---|
| **Menace** | Combien d'armes ennemies connues ou supposées atteignent ce point, contre tel milieu ? | suppression des défenses avant une frappe, place des ravitailleurs |
| **Forces** | Quelle puissance de combat, amie et ennemie, dans cette zone ? | choix de l'effort principal, détection d'une surprise, décision d'attaquer |
| **Valeur** | Que vaut chaque objectif de la phase ? | choix de l'effort principal |
| **Couverture** | Ce point est-il sous les capteurs du camp ? | calculée, sans effet sur les décisions actuelles (2.9) |

Le commandant reconstruit sa carte à chaque réflexion, donc chaque seconde. Seule la **mémoire** (les souvenirs et le renseignement) est conservée d'une réflexion à l'autre ; elle est enregistrée avec la simulation.

## 2.2 L'image de son camp

Le commandant lit les **contacts confirmés** de l'image tactique de son camp, la même que celle qu'affiche votre carte quand vous jouez ce camp (volume 2, 5.4). Pour chaque contact, il retient :

- la position estimée et son **erreur** (rayon d'incertitude) ;
- le **milieu** : celui du classement s'il est classé, sinon celui que les capteurs ont signalé (aérien, surface, sous-marin, terrestre) ;
- le **type**, seulement si le contact est **identifié**.

Un contact dont la position n'est pas résolue (un relèvement seul, venu d'un détecteur passif ou d'un sonar) n'entre pas dans la carte : sans position, le commandant ne sait qu'en faire.

Ses propres unités sont connues en entier : position, milieu, armes et leur portée, mission, tâche en cours. Une unité est dite **occupée** pour la planification quand elle est dans une mission, au sol en remise en œuvre ou en route vers sa base.

:::fiche Délai de réaction
**Déclenchement** : un contact confirmé apparaît dans l'image du camp après la prise de commandement.
**Ce que fait l'IA** : elle note l'instant à partir duquel le contact entrera dans sa situation : maintenant plus un délai tiré entre la moitié et une fois et demie de la moyenne de sa difficulté. Avant cet instant, le contact est dans l'image du camp, mais le commandant n'en tient aucun compte : il ne compte pas dans les forces, ne déclenche ni frappe ni surprise. Les contacts présents à la prise de commandement, le renseignement initial et les produits des satellites ne subissent pas ce délai.
**Valeurs** :

| Difficulté | Délai moyen | Plage tirée |
|---|---|---|
| Recrue | 90 s | 45 à 135 s |
| Vétéran | 30 s | 15 à 45 s |
| Expert | 5 s | 2,5 à 7,5 s |

(hypothèses STORM ; le tirage est reproductible, propre à chaque camp et à chaque contact.)
**Réglage** : difficulté de l'IA dans le scénario.
**IA** : c'est le comportement de l'IA.
**Journal** : une fois par cycle opérationnel, s'il y en a : « {0} nouveau(x) contact(s) pris en compte dans la situation (délai de réaction moyen {1} s, niveau {2}). »
**Limites** : le délai est attaché au numéro de contact. Un ennemi perdu par l'image puis redétecté sous un nouveau numéro subit à nouveau le délai.
:::

## 2.3 Les souvenirs

Quand l'image du camp perd un contact, le commandant ne l'oublie pas : il garde sa dernière position, son milieu, son type s'il était identifié, l'erreur qu'il avait et l'heure à laquelle il a été vu pour la dernière fois. C'est un **souvenir**. Il est distinct du contact de l'image, qui de son côté dérive puis disparaît au bout de 30 min (volume 2, 5.4.6) : la mémoire du commandant peut durer bien plus longtemps.

:::fiche Souvenirs des ennemis perdus
**Déclenchement** : un contact de la carte n'est plus dans l'image du camp.
**Ce que fait l'IA** : elle garde l'ennemi à sa dernière position connue. Son **incertitude** grandit avec le temps : l'erreur qu'il avait, plus la distance que pourrait avoir parcourue l'ennemi le plus rapide de son milieu depuis qu'il a été vu. Quand le contact revient dans l'image sous le même numéro, le souvenir est remplacé par le contact. Le souvenir est effacé au bout d'un délai qui dépend du milieu.
**Valeurs** :

| Milieu | Vitesse supposée pour l'incertitude | Effacé après |
|---|---|---|
| Aérien | 250 m/s (900 km/h) | 30 min |
| Surface | 10 m/s (environ 19 nœuds) | 6 h |
| Sous-marin | 6 m/s (environ 12 nœuds) | 6 h |
| Terrestre | 8 m/s (environ 29 km/h) | 6 h |
| Autre | 10 m/s | 6 h |

Une recrue, en outre, n'utilise pas les souvenirs de plus de **30 min**, quel que soit le milieu ; un vétéran et un expert les utilisent tant qu'ils existent. (Hypothèses STORM.)
**Réglage** : difficulté.
**IA** : c'est le comportement de l'IA.
**Journal** : aucun.
**Limites** : l'incertitude croît en cercle, sans tenir compte des routes, du relief ni des côtes. La position retenue reste la dernière position vue : le commandant ne prolonge pas la route de l'ennemi. Un ennemi perdu puis redétecté sous un **nouveau numéro** de contact ne compte qu'une fois : le nouveau contact remplace le souvenir le plus proche du même milieu (et du même type quand les deux sont identifiés) qu'il a pu atteindre depuis, à 20 km au plus.
:::

Exemple : un navire ennemi perdu il y a une heure, vu à l'époque avec 2 km d'erreur, est désormais un disque de 2 + 36 = 38 km de rayon autour de sa dernière position. Un avion perdu depuis 10 min est un disque de 150 km ; au bout de 30 min, il est oublié.

L'incertitude ne sert pas partout de la même façon :

| Usage | Comment l'incertitude compte |
|---|---|
| Menace (2.6) | la portée des armes de l'ennemi est augmentée de son incertitude, plafonnée à 50 km |
| Forces dans une zone (2.7) | l'ennemi compte s'il est dans la zone augmentée de son incertitude, plafonnée à 20 km |
| Cibles d'une frappe | seule la dernière position compte : un souvenir situé dans la zone d'un secteur suffit à justifier une frappe |

:::conseil
Rompre le contact ne fait pas disparaître vos forces de la carte adverse : elles y restent, de plus en plus floues, pendant six heures (trente minutes pour vos avions). Un groupe naval qui s'éclipse continue de « menacer » le secteur où il a été vu, et peut y attirer une frappe qui ne trouvera rien. À l'inverse, une recrue oublie en trente minutes ce qu'elle a vu : contre elle, disparaître est très efficace. Elle garde en revanche le renseignement initial du scénario, comme les autres niveaux.
:::

## 2.4 Le renseignement initial

Le scénario peut fournir au commandant des **groupes ennemis estimés** : un centre, un milieu, un nombre d'unités et une incertitude. C'est le briefing de l'adversaire.

:::fiche Renseignement initial
**Déclenchement** : début de la simulation, si le scénario en donne.
**Ce que fait l'IA** : chaque unité d'un groupe devient un ennemi de la carte, placé au centre du groupe, vu au début de la simulation, avec l'incertitude du groupe, sans type. Ces ennemis sont pris en compte immédiatement, sans délai de réaction. Quand l'image du camp confirme un contact du même milieu à moins de l'incertitude du groupe plus 5 km, ce contact **remplace** une des estimations du groupe (une par contact). Les estimations non remplacées vieillissent comme des souvenirs.
**Valeurs** : incertitude par défaut 10 km, une unité par groupe par défaut ; marge de remplacement 5 km ; effacement après 30 min pour un groupe aérien, 6 h pour les autres ; une recrue cesse de s'en servir au bout de 30 min (hypothèses STORM).
**Réglage** : scénario (groupes de renseignement du camp de l'IA : position, milieu, nombre, incertitude).
**IA** : c'est le comportement de l'IA.
**Journal** : aucun.
**Limites** : l'incertitude d'un groupe de renseignement ne grandit pas avec le temps (il n'y a pas de dernière position vue à extrapoler) ; une estimation fausse reste crue jusqu'à son effacement.
:::

Exemple : un groupe « surface, 2 unités, 20 km » au large compte pour une puissance de 7 dans les forces de la zone (2 × 3,5, voir 2.7) et pour deux navires supposés porter des armes antinavires à 150 km (2.6). Il peut à lui seul faire d'un secteur défensif l'effort principal, ou faire différer une attaque.

Les **objectifs planifiés** du camp (installations fixes localisées avant le début, volume 2, 5.4.7) font partie de l'image tactique : l'IA les connaît comme des contacts identifiés, exactement comme vous connaîtriez les vôtres.

## 2.5 Les produits spatiaux

Quand l'espace est actif et que son camp dispose de satellites d'imagerie, le commandant :

- **demande** des prises de vue : d'abord sur ses objectifs, au début de la simulation, puis, chaque minute, sur les ennemis dont il n'a plus de nouvelles depuis près de six heures (juste avant que sa mémoire ne les efface), au plus quatre demandes en attente à la fois (volume 2, 7.6.3) ;
- **lit** chaque produit livré à son camp : chaque objet vu devient un ennemi de sa carte, avec la position, l'erreur, le milieu et, s'il est identifié, le type que donne le produit. Ces ennemis entrent sans délai de réaction et sont traités comme du renseignement : un contact de l'image qui les confirme les remplace (volume 2, 7.6.4).

Les produits obéissent aux mêmes contraintes que les vôtres : passages, nuages, quotas, délais de livraison. Un produit livré tard décrit une situation déjà ancienne ; le commandant le date de sa **livraison**, si bien que l'incertitude qu'il prête à ces ennemis ne compte pas le temps écoulé entre la prise de vue et la livraison.

Les **alertes avancées** de lancement de missiles balistiques reçues par son camp ne passent pas par la carte : elles déclenchent directement une riposte de contre-batterie (chapitre 3, 3.4.2).

## 2.6 La menace par domaine

:::fiche Couche de menace
**Déclenchement** : à la demande d'une décision.
**Ce que fait l'IA** : pour un point et un milieu visé (avions, navires, sol, sous-marins), elle compte les ennemis, vus ou remémorés, dont l'arme la plus longue contre ce milieu atteint le point, en ajoutant à cette portée leur incertitude (au plus 50 km). La portée retenue est celle du **type** si l'ennemi est identifié (la plus longue arme qu'emporte une unité de ce type, connaissance publique des matériels), sinon une portée **supposée** selon son milieu.
**Valeurs** : portées supposées d'un ennemi non identifié (hypothèses STORM) :

| Ennemi non identifié | contre avions | contre navires | contre le sol | contre sous-marins |
|---|---|---|---|---|
| Aérien | 80 km | 50 km | 30 km | — |
| Surface | 40 km | 150 km | — | 10 km |
| Sous-marin | — | 40 km | — | 20 km |
| Terrestre | 8 km | — | 3 km | — |

**Réglage** : aucun.
**IA** : c'est le comportement de l'IA.
**Journal** : aucun propre ; la menace apparaît dans les décisions qu'elle déclenche (suppression des défenses, recul d'un hippodrome).
**Limites** : la couche compte des armes, pas des munitions : un lanceur vide pèse autant qu'un plein. Elle ne tient compte ni du relief ni de l'horizon radar.
:::

Deux conséquences méritent d'être retenues :

- **L'identification change la menace.** Un navire seulement détecté est supposé porter des missiles antinavires à 150 km ; identifié comme un patrouilleur sans missiles, il ne menace plus rien. Inversement, un navire identifié comme porteur de missiles à longue portée menace bien au-delà de 150 km.
- **« Défense aérienne » veut dire « arme sol-air ou navale qui atteint un avion ».** Quand la doctrine demande de supprimer les défenses avant une frappe, le commandant compte les ennemis qui ne sont pas des avions et dont les armes (identifiées, ou supposées pour leur milieu : 8 km pour une unité terrestre, 40 km pour un navire) atteignent un avion à 5 km au moins et jusqu'au centre du secteur. Le souvenir d'un chasseur ne déclenche plus de suppression.

## 2.7 Les forces estimées

:::fiche Couche des forces
**Déclenchement** : à la demande d'une décision.
**Ce que fait l'IA** : pour une zone, elle additionne la **puissance** de ses unités qui s'y trouvent, et celle des ennemis vus ou remémorés qui s'y trouvent, la zone étant agrandie, pour chaque ennemi, de son incertitude (au plus 20 km).
**Valeurs** : puissance d'une unité, amie ou ennemie (hypothèses STORM) :

| Milieu | Puissance | Bonus |
|---|---|---|
| Aérien | 1 | — |
| Surface | 3 | +0,5 si elle porte une arme antiaérienne de plus de 20 km |
| Sous-marin | 2 | idem |
| Terrestre | 0,5 | idem |
| Autre | 0,2 | idem |

Pour un ennemi non identifié, le bonus se lit sur la portée supposée (2.6) : un navire non identifié vaut 3,5, une unité terrestre non identifiée 0,5.
**Réglage** : aucun.
**IA** : c'est le comportement de l'IA.
**Journal** : les forces estimées sont citées dans les décisions de théâtre (« forces estimées {2} amies contre {3} ennemies ») et dans les attaques différées (« rapport de forces estimé {1} contre {2} exigé »).
**Limites** : la puissance ne dépend ni de l'état de l'unité, ni de ses munitions, ni de son type précis au sein d'un milieu : au sol, un char et un camion pèsent autant ; en mer, une corvette et un croiseur aussi. Un avion ami au sol n'a plus de milieu de combat et ne pèse que 0,2 (« autre »).
:::

Pour noter un secteur, le commandant mesure les forces dans la zone de l'objectif **agrandie de 20 km**, pour y inclure ce qui la menace de près.

## 2.8 La valeur des objectifs

Les objectifs du camp pour la **phase en cours** deviennent des **secteurs**. Chacun garde la valeur que le scénario lui donne ; son type dit s'il est offensif ou défensif, et quels milieux il concerne :

| Objectif | Secteur | Milieux concernés | Zone |
|---|---|---|---|
| Tenir | défensif | terre | celle de l'objectif |
| Prendre | offensif | terre | celle de l'objectif |
| Interdire | défensif | ceux de l'objectif | celle de l'objectif |
| Détruire | offensif | surface en mer, terre à terre (les deux si la carte du camp ne le dit pas) | celle de l'objectif |
| Protéger | défensif | les milieux des unités protégées | 20 km autour du centre des unités protégées encore vivantes ; le secteur disparaît avec la dernière |
| Durer | aucun secteur | — | — |

Les milieux concernés décident des missions possibles : un secteur terrestre reçoit des formations et une reconnaissance, un secteur défensif maritime des patrouilles navales et un champ de mines, un secteur offensif de surface des frappes et un minage offensif (chapitre 3).

L'**ordre** des objectifs dans le scénario compte : une recrue ne compare que les deux premiers secteurs de la phase, un vétéran les quatre premiers, un expert tous (chapitre 4).

## 2.9 La couverture des capteurs

La carte sait aussi quels points sont sous les capteurs du camp, à partir d'un rayon nominal par unité : 150 km autour d'un avion en vol (aucun pour un avion au sol), 40 km autour d'un navire, 20 km autour d'un sous-marin, 5 km autour d'une unité terrestre.

Cette couche décide des **reconnaissances** : un secteur terrestre qui n'est ni l'effort principal ni l'effort secondaire n'a d'avion de reconnaissance que s'il n'est pas couvert (un vol en cours va à son terme). Le commandant ne cherche pas activement un ennemi perdu, en dehors des demandes de prises de vue aux satellites.

## 2.10 Comment elle l'entretient

À chaque réflexion, dans cet ordre :

| Étape | Ce que fait le commandant |
|---|---|
| 1. Mise à jour de la mémoire | Les contacts confirmés et localisés de l'image remplacent leurs souvenirs ; un contact qui confirme une estimation de renseignement la remplace ; les souvenirs trop vieux pour leur milieu sont effacés. |
| 2. Délais de réaction | Chaque contact nouveau reçoit l'instant où il entrera dans la situation. |
| 3. Filtre de la difficulté | Sont écartés pour cette réflexion : les souvenirs plus vieux que la mémoire de la difficulté, les contacts dont le délai de réaction n'est pas écoulé. |
| 4. Construction de la carte | Amis (avec puissance, portées, occupation), ennemis (avec portée réelle ou supposée, puissance), couverture. |
| 5. Décisions | Tâches navales, plan de théâtre, missions, brouilleurs, artillerie, espace, géopolitique (chapitre 3). |
| 6. Produits spatiaux | Les produits livrés depuis la dernière lecture sont versés à la mémoire, pour la réflexion suivante. |

La mémoire filtrée n'est pas perdue : un souvenir écarté par la difficulté reste en mémoire, et il sert encore, par exemple, à décider d'une demande de prise de vue.

:::attention
La carte de situation est une croyance, pas une vérité. Elle peut contenir des ennemis qui n'existent plus (détruits sans que le camp le sache, partis depuis longtemps), en compter deux fois, ou en ignorer qui sont tout près. Toutes les décisions des chapitres suivants en héritent : l'IA se trompe exactement dans la mesure où son renseignement est faux.
:::
