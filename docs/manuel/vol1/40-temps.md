# 4. Le temps

Dans STORM, c'est vous qui réglez la vitesse du temps simulé. Vous pouvez l'arrêter pour réfléchir, le laisser s'écouler en temps réel pendant un engagement, ou l'accélérer fortement pendant un long transit. Ce chapitre décrit les commandes qui servent à le faire :

| Sous-chapitre | Question |
|---|---|
| 4.1 Pause et compression | Comment arrêter, relancer et accélérer le temps ? |
| 4.2 Les arrêts automatiques | Quand STORM arrête-t-il le temps de lui-même, et comment le régler ? |
| 4.3 Avancer jusqu'à… | Comment sauter directement à un moment donné ? |
| 4.4 La fin de la simulation | Que se passe-t-il quand la simulation atteint sa fin ? |

Le bandeau du temps, en haut de l'écran, est présenté au sous-chapitre 3.3. Les commandes de ce chapitre se trouvent dans le menu **Temps** (3.2) et dans la fenêtre **Options** (chapitre 17).

## 4.1 Pause et compression

### 4.1.1 La pause

À l'ouverture d'une simulation, et après le chargement d'une sauvegarde, le temps est **arrêté**. Vous pouvez donc lire le briefing, regarder la carte, ouvrir l'ordre de bataille et donner vos premiers ordres avant que la moindre seconde ne s'écoule. Le briefing le rappelle dans son encadré « Pour commencer » : le temps reste arrêté tant que vous ne le lancez pas.

Trois gestes lancent ou arrêtent le temps :

| Geste | Effet |
|---|---|
| Barre d'espace | lance le temps s'il est arrêté, l'arrête s'il s'écoule |
| Bouton **▶** / **❚❚** du bandeau du temps | même effet |
| Menu **Temps › Pause / lecture** | même effet |
| Bouton **Lancer le temps** du briefing | lance le temps et ferme le briefing |

Le raccourci Ctrl+Entrée fait le même effet que la barre d'espace. Vous pouvez changer les touches dans les options (chapitre 17).

Quand vous appuyez sur **Lancer le temps** dans le briefing, la fenêtre attend la confirmation que l'horloge est bien repartie, puis elle se ferme d'elle-même et le clavier revient à la carte. Si l'horloge n'a pas repris, par exemple parce qu'un arrêt automatique vient de se déclencher, le briefing reste ouvert et affiche : « Le temps n'a pas repris : vérifiez la barre du temps (arrêt automatique ?) ».

Le temps arrêté, toute l'interface reste disponible : vous pouvez sélectionner, consulter les fiches, créer des missions et donner des ordres. La simulation les prend en compte dès que l'horloge repart.

### 4.1.2 Les paliers de compression

La **compression** indique combien de secondes simulées s'écoulent pendant une seconde réelle. STORM propose sept paliers :

| Palier | Une minute réelle représente | Usage typique |
|---|---|---|
| ×1 | 1 minute simulée | suivre un engagement en temps réel |
| ×2 | 2 minutes | engagement un peu long |
| ×5 | 5 minutes | approche, mise en place |
| ×15 | 15 minutes | patrouille, transit court |
| ×30 | 30 minutes | transit aérien ou naval |
| ×60 | 1 heure | longue attente, déploiement |
| max | aussi vite que la machine le permet | attendre un événement lointain |

On passe d'un palier au suivant avec la touche **+** (ou le bouton **+** du bandeau, ou **Temps › Plus vite**), et au palier précédent avec la touche **−** (bouton **−**, **Temps › Plus lent**). Changer de palier ne lance pas le temps s'il est arrêté : le palier choisi s'appliquera quand l'horloge repartira.

Le palier **max** n'a pas de valeur fixe. STORM calcule autant de pas de simulation que le permet le temps disponible pour chaque image. La compression obtenue dépend donc de la machine et de la charge de la simulation : elle est très élevée au début d'un scénario calme, et beaucoup plus faible au milieu d'un engagement aérien dense.

:::conseil
Les détections, les tirs et les manœuvres sont calculés de la même façon à tous les paliers : accélérer ne rend pas la simulation moins exacte. Ce qui change, c'est votre capacité à réagir. À ×60 ou max, une minute réelle d'inattention suffit pour qu'un raid ennemi traverse le théâtre. Comptez sur les arrêts automatiques (4.2) pour vous rendre la main au bon moment.
:::

### 4.1.3 Compression tenue et compression réduite

Le palier choisi est une demande. Ce que la machine obtient réellement s'affiche à côté du palier, dans le bandeau du temps : « tenu ×… » quand le temps s'écoule, « pause » quand il est arrêté (3.3). Cette valeur est mesurée sur la dernière seconde réelle.

Quand la simulation est très chargée, la machine peut ne pas suivre le palier demandé. Si le retard dure plusieurs images d'affilée, STORM descend lui-même d'un palier, plutôt que de laisser le temps avancer par à-coups. Il le signale quelques secondes dans la zone de messages : « compression réduite : machine en limite ». Le palier affiché dans le bandeau suit ce changement. Vous pouvez remonter d'un palier avec **+** dès que la charge diminue, par exemple à la fin d'un engagement.

Cette réduction automatique ne concerne que les paliers ×1 à ×60. Au palier **max**, la machine travaille déjà à pleine capacité, et seule la compression tenue varie.

Sous la jauge, la ligne discrète « mot. … ms/i » donne le temps que prend un pas du moteur, et « carte … ms · … img/s » le temps de dessin de la carte (3.3). Ces deux valeurs aident à comprendre une compression tenue plus basse que prévu : un moteur lent signale une simulation chargée, une carte lente un affichage trop riche. Dans le second cas, masquer quelques couches de la carte suffit souvent (chapitre 5).

Le fonctionnement interne de l'horloge (pas de calcul, régulation) est décrit dans le volume 2.

## 4.2 Les arrêts automatiques

### 4.2.1 Le principe

Un théâtre d'opérations reste parfois calme pendant des heures, puis tout s'y joue en quelques minutes. Pour que vous puissiez accélérer sans manquer l'essentiel, STORM **arrête le temps de lui-même** quand survient un événement que vous avez choisi de surveiller.

L'arrêt se manifeste de trois façons :

- l'horloge passe en pause ;
- un encart s'affiche dans le bandeau, à droite de la sélection : « Arrêt automatique · » suivi de la raison, par exemple « nouveau contact C2 » ou « arme ennemie en approche de… » ;
- l'encart propose **Aller à**, qui centre la carte sur l'événement (en zoomant si la carte était trop large), et **✕**, qui le ferme. Sans action de votre part, il disparaît au bout de vingt secondes.

![Encart d'arrêt automatique sur un nouveau contact, avec les boutons « Go to » (Aller à) et ✕](img/autostop.webp)

Une fois l'événement examiné et vos ordres donnés, relancez le temps avec la barre d'espace. Un arrêt automatique ne change jamais le palier de compression : le temps repart au palier où il était.

Il y a un seul arrêt à la fois. Si plusieurs événements surviennent au même instant, l'encart en annonce un seul. Les autres restent visibles dans la fenêtre concernée : Contacts, Journal des engagements, Missions, etc.

### 4.2.2 La fenêtre « Arrêts automatiques… »

Le menu **Temps › Arrêts automatiques…** ouvre une liste à cocher. Chaque clic sur une ligne coche ou décoche l'événement, la liste reste ouverte, et un message confirme le changement (« Arrêt automatique activé : … » ou « Arrêt automatique désactivé : … »).

![La liste des arrêts automatiques, ouverte depuis le menu Temps (interface en anglais)](img/stops.webp)

La première ligne, **Arrêts automatiques activés**, est l'**interrupteur général**. Décochée, plus aucun événement n'arrête le temps, et STORM l'annonce : « Arrêts automatiques désactivés : le temps ne s'arrête plus de lui-même ». Les lignes suivantes gardent leur réglage mais portent la mention « (inactif) ». Pendant ce temps, STORM continue de suivre les événements sans arrêter l'horloge. Quand vous réactivez l'interrupteur, il ne s'arrête donc pas après coup sur ce qui s'est passé entre-temps.

Les lignes suivantes règlent chaque type d'événement :

| Événement (libellé de la liste) | Ce qui déclenche l'arrêt | Par défaut |
|---|---|---|
| nouveau contact ennemi | un nouveau contact apparaît dans l'image tactique de votre camp | coché |
| arme ennemie en approche (30 km) | une munition ennemie arrive à moins de 30 km de l'une de vos unités (une fois par munition) | coché |
| perte d'une unité | l'une de vos unités est détruite | coché |
| dommages graves (plus de la moitié) | l'une de vos unités dépasse la moitié de ses dégâts | coché |
| mission accomplie ou échouée | une mission de votre camp se termine | coché |
| mission lancée par son enchaînement | une mission en attente démarre parce que la précédente est terminée | coché |
| carburant au seuil | l'une de vos unités atteint son seuil de carburant (ou de batterie pour un engin électrique) | coché |
| Satellite adverse | un satellite de renseignement ennemi va passer au-dessus du théâtre dans les dix minutes | décoché |
| Tir balistique détecté | les satellites d'alerte avancée de votre camp détectent un tir de missile balistique ennemi | coché |
| Dépassement adverse | l'adversaire franchit un niveau de l'échelle d'escalade | coché |
| Intrusion cyber détectée | une opération cyber contre votre camp est détectée | coché |
| Jauge critique | l'opinion nationale ou la cohésion des alliances atteint un seuil critique | coché |
| Événement du scénario | un événement géopolitique prévu par le scénario survient | coché |
| unité attaquée sans pouvoir riposter (règles d'engagement) | l'une de vos unités est prise à partie, mais ses règles d'engagement lui interdisent de répondre | coché |

Quelques précisions :

- Les deux arrêts liés à l'espace (satellite adverse et tir balistique) n'ont d'effet que si l'espace est activé (chapitre 14). Les quatre arrêts de géopolitique et de cyber n'ont d'effet que si la géopolitique est activée (chapitre 15).
- L'arrêt « Satellite adverse » est décoché par défaut, parce que les passages se comptent par dizaines dans une journée. Cochez-le quand le secret de vos mouvements compte.
- L'arrêt sur une unité qui ne peut pas riposter se répète au plus une fois par minute pour une même unité. Si vous l'avez décoché, STORM l'annonce quand même par un message dans la zone de messages, sans arrêter le temps. Les règles d'engagement se règlent depuis la fenêtre Doctrine et ROE (chapitres 8 et 9).
- L'interrupteur général et les réglages par événement sont **conservés** d'une session à l'autre.

:::attention
Désactiver l'interrupteur général et monter au palier max est la façon la plus sûre de perdre une simulation sans la voir. Si vous trouvez les arrêts trop fréquents, décochez plutôt les événements qui ne vous concernent pas, par exemple « nouveau contact ennemi » au début d'un scénario où l'image tactique se remplit très vite.
:::

### 4.2.3 Le même réglage dans les options

La fenêtre **Options** (menu **Options › Options…**) contient une section « Arrêts automatiques ». On y retrouve l'interrupteur général sous le libellé « Arrêt automatique sur événement », puis un réglage oui / non par type d'événement. Les deux endroits agissent sur les mêmes réglages : ce que vous changez dans l'un apparaît dans l'autre.

Il y a une différence : l'arrêt « Tir balistique détecté » ne se règle que depuis le menu **Temps**. Le chapitre 17 décrit la fenêtre Options.

## 4.3 Avancer jusqu'à…

### 4.3.1 La liste des avances

Quand vous savez qu'il ne se passera rien d'important avant un moment précis (l'arrivée d'un groupe sur zone, l'heure d'une frappe, le lever du jour), inutile de surveiller le palier max. Le menu **Temps › Avancer jusqu'à…** ouvre une courte liste :

![La liste « Run until… » (Avancer jusqu'à…) : 15 min, 1 h, 3 h, 6 h ou une heure précise](img/until.webp)

| Choix | Effet |
|---|---|
| Avancer de 15 min | le temps file jusqu'à 15 minutes simulées plus tard |
| Avancer de 1 h | jusqu'à une heure plus tard |
| Avancer de 3 h | jusqu'à trois heures plus tard |
| Avancer de 6 h | jusqu'à six heures plus tard |
| Jusqu'à une heure précise… | ouvre un petit champ où saisir l'heure voulue (4.3.2) |
| Annuler l'avance | n'apparaît que pendant une avance ; l'interrompt |

Quand vous faites un choix, STORM passe au palier **max**, relance le temps s'il était arrêté et affiche « Avance rapide jusqu'à » suivi de l'heure visée. Une fois l'heure atteinte, il remet le temps en pause, revient au palier où vous étiez avant l'avance et l'annonce : « Heure atteinte : pause ».

### 4.3.2 Jusqu'à une heure précise

Le choix **Jusqu'à une heure précise…** ouvre un petit champ intitulé « Avancer jusqu'à (Z) », la lettre étant celle du fuseau affiché : **Z** pour l'heure Zoulou, une autre lettre si vous avez choisi l'heure locale dans les options. Le champ propose par défaut l'heure suivante. Saisissez l'heure et les minutes, puis validez avec **Avancer** ou la touche Entrée. La touche Échap ou le bouton **✕** referme le champ sans rien faire.

STORM vise la **prochaine** occurrence de cette heure. Si elle est déjà passée dans la journée simulée, l'avance va jusqu'au lendemain, à la même heure. Par exemple, à 22 h 40, demander 06:00 avance jusqu'à 6 heures le lendemain matin.

Ce choix ne fonctionne que si le scénario a une date et une heure de départ. Un scénario sans date affiche le temps écoulé sous la forme `J+0 00:00:00` (3.3) : utilisez alors les avances de 15 minutes à 6 heures.

### 4.3.3 Une avance s'interrompt

Pendant une avance, les **arrêts automatiques restent actifs**. Si un événement surveillé survient, le temps s'arrête comme d'habitude. L'avance est alors abandonnée et STORM revient au palier d'avant l'avance : en relançant le temps, vous ne repartez pas au palier max par surprise.

Il en va de même si vous arrêtez vous-même le temps avec la barre d'espace, ou si vous choisissez **Annuler l'avance** dans la liste. Pour reprendre, rouvrez **Avancer jusqu'à…** et faites un nouveau choix.

:::conseil
L'avance est faite pour les phases d'attente. Avant de la lancer, vérifiez que vos missions sont en place (chapitre 9) et que les arrêts qui vous importent sont cochés. Si l'avance s'arrête dès les premières secondes, c'est qu'un événement était déjà sur le point de se produire : lisez l'encart d'arrêt avant de relancer.
:::

## 4.4 La fin de la simulation

### 4.4.1 Les fins prévues

Une simulation ne dure pas indéfiniment. Le scénario fixe ses conditions de fin, et la première atteinte termine la simulation. Elles sont de deux sortes :

- une **heure de fin**, à laquelle la simulation s'arrête quoi qu'il arrive ;
- des **fins sur événement** : tous les objectifs d'un camp tranchés, un écart de score donné, une part des unités d'un camp perdue, une période sans aucun tir, la perte du soutien de l'opinion nationale, ou un événement du scénario qui y met fin.

Si le scénario ne fixe **aucune** fin, STORM applique une **fin de sécurité** : la simulation s'arrête après la durée maximale réglée dans les options, 96 heures simulées par défaut (4.4.4).

Pendant la simulation, vous pouvez consulter les conditions de fin dans la fenêtre **Débriefing** (menu **STORM › Débriefing**), onglet « Résultat ». Tant que la fin n'est pas atteinte, une ligne indique l'heure prévue : « Fin prévue à … (après …) », « Fin de sécurité à … (après …), le scénario n'en fixant pas », ou « Aucune fin prévue ». Elle donne ensuite les autres fins : « Autres fins : objectifs tranchés (camp bleu) ; écart de score de … points ; … % des unités d'un camp perdues ; … h sans tir ».

La façon de fixer ces conditions dans un scénario est décrite dans le volume 4.

### 4.4.2 L'arrêt de fin

Quand une condition de fin est atteinte, trois choses se produisent :

1. l'horloge s'arrête au moment même de la fin, quel que soit le palier, et une éventuelle avance (4.3) est abandonnée ;
2. l'encart du bandeau affiche **Fin de la simulation**, la raison et le verdict, par exemple « Fin de la simulation · heure de fin du scénario atteinte · Victoire du camp bleu » ;
3. la fenêtre **Débriefing** s'ouvre.

Les raisons possibles sont les suivantes :

| Raison affichée | Condition |
|---|---|
| heure de fin du scénario atteinte | heure de fin fixée par le scénario |
| durée maximale atteinte (aucune fin fixée par le scénario) | fin de sécurité des options |
| tous les objectifs du camp … sont tranchés | fin sur objectifs |
| le camp … a pris l'avantage au score | écart de score |
| le camp … a subi les pertes fixées par le scénario | pertes |
| plus aucun tir depuis la durée fixée par le scénario | période sans tir |
| le camp … a perdu le soutien de son opinion nationale | géopolitique (chapitre 15) |
| un événement du scénario y a mis fin | événement du scénario |

Le verdict est « Victoire du camp … », « Victoire décisive du camp … » ou « Match nul ». La façon dont il est établi est expliquée au chapitre 16.

Contrairement à un arrêt automatique, l'arrêt de fin ne dépend pas de vos réglages : il a lieu même si l'interrupteur général des arrêts automatiques est désactivé.

### 4.4.3 Débriefing ou « Continuer quand même »

L'encart de fin propose deux boutons :

- **Débriefing** ouvre (ou ramène au premier plan) la fenêtre du débriefing, décrite au chapitre 16 ;
- **Continuer quand même** ferme l'encart et relance le temps. STORM l'annonce : « La simulation continue après sa fin ; le débriefing garde le verdict de la fin ».

Après **Continuer quand même**, la simulation se poursuit normalement et la fin ne se redéclenche pas : vous pouvez par exemple suivre jusqu'à leur base les avions encore en vol, ou voir ce qu'aurait donné la suite. Le verdict, lui, reste celui du moment de la fin. Ce qui se passe ensuite ne le modifie pas.

De même, une sauvegarde faite après la fin, puis rechargée, ne s'arrête pas une seconde fois.

### 4.4.4 La durée maximale

La durée de la fin de sécurité se règle dans la fenêtre **Options**, section « Fin de simulation », au champ **Durée maximale sans fin prévue**. Elle s'exprime en heures simulées : 96 par défaut, 0 pour ne jamais arrêter. Ce réglage ne concerne que les scénarios qui ne fixent aucune fin. Il s'applique à la **prochaine** simulation lancée, pas à celle en cours.

:::conseil
Avant un long scénario, ouvrez une fois le débriefing (onglet « Résultat ») pour lire l'heure de fin prévue et les autres fins. Vous saurez combien de temps vous avez pour remplir vos objectifs, et si une hécatombe de part ou d'autre peut tout terminer avant l'heure.
:::
