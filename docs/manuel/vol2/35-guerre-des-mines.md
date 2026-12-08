## 3.5 Guerre des mines

La mine est l'arme du pauvre et du patient : elle attend, elle ne coûte rien à entretenir, elle ferme un passage sans qu'aucun navire y soit. STORM modélise la pose, le déclenchement par influence ou par contact, le risque pour son propre camp, les chenaux, la chasse, le dragage et le levé au sonar latéral.

### 3.5.1 Ce qu'est une mine dans STORM

Une mine est un objet posé au fond (mine de fond) ou retenu entre deux eaux par son orin (mine à orin), qui appartient à un camp. La base fournit pour chaque modèle (données de la base) :

| Donnée | Exemple : MDM-1 (mine de fond à influences) |
|---|---|
| Charge en équivalent TNT | 1 120 kg |
| Fonds d'emploi | 12 à 120 m |
| Vitesse de mouillage par bâtiment de surface | jusqu'à 15 kt |
| Vitesse de mouillage par sous-marin | jusqu'à 8 kt |
| Points de dommage | ceux de l'arme |

**Ce que chaque camp sait.** Un camp connaît toujours ses propres mines. Il ne connaît une mine ennemie que lorsqu'elle a été trouvée (chasseur de mines, sonar latéral) ; une mine qui explose disparaît. La carte montre vos mines et les mines ennemies connues (légende « Mines »).

### 3.5.2 Mouiller des mines

:::fiche Mouillage de mines sur ordre
**Déclenchement** : ordre « Mouiller des mines ici » : sélectionnez une seule unité portant des mines (navire, sous-marin ou aéronef), clic droit sur la carte, puis choisissez la mine et le rayon (0,5, 1 ou 2 km). L'ordre porte sur toutes les mines prêtes et en réserve du lanceur.
**Ce que fait l'unité** : elle rejoint la zone à pleine vitesse, ralentit en approchant (à 1,2 rayon) à la vitesse de mouillage, puis parcourt la zone en branches tirées au hasard à l'intérieur de 85 % du rayon. Elle largue une mine tous les 150 m, seulement là où le fond convient à la mine. Chaque mine est **armée 10 minutes** après sa pose (le poseur a le temps de s'éloigner). L'ordre se termine quand le nombre demandé est posé ou le stock épuisé ; l'unité passe alors « en attente ».
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Espacement des mines | 150 m (hypothèse STORM) |
| Délai d'armement | 10 min (hypothèse STORM) |
| Rayon de zone accepté | 200 m à 50 km |
| Vitesse de pose | navire : vitesse de mouillage publiée de la mine ; sous-marin : sa vitesse de mouillage par sous-marin ; aéronef : pas de limite |
| Fond | dans les fonds d'emploi de la mine (donnée de la base) |

**Réglage** : menu radial de la carte. La fiche affiche « Mines à mouiller : {0} mines » ; la carte trace la zone (« mouillage de mines »). La notification confirme « {0} mines à mouiller dans un rayon de {1} km ».
**IA** : l'IA mouille des champs défensifs et offensifs (3.7).
**Journal** : « {0} mouille une mine » à chaque mine posée.
**Limites** : l'ordre est refusé si le fond au centre de la zone ne convient pas à la mine. Si la zone ne contient que peu d'endroits au bon fond, l'unité peut y tourner longtemps sans poser. Aucune mine n'est posée dans un chenal de son camp (3.5.5). Avec la géopolitique, le mouillage compte comme un acte au lieu de la mine (niveau 2 hors du territoire adverse, 3 dans ses eaux), une fois par poseur et par seconde.
:::

:::conseil
**Exemple.** Un poseur de surface mouille 20 MDM-1 dans un rayon de 2 km par 40 m de fond. À 15 kt (7,7 m/s), il pose une mine toutes les 20 secondes environ quand il est au bon fond : le champ est posé en une dizaine de minutes de parcours utile, et la première mine est armée dix minutes après sa pose. Restez hors de la zone ensuite : vos mines ne vous visent pas, sauf option de scénario (3.5.4).
:::

**Champs du scénario.** L'éditeur de scénario (section « Champs de mines ») pose des champs avant le début : camp, mine, centre, rayon, nombre. « Les mines sont posées avant le début, là où la profondeur convient à la mine choisie. » Elles sont tirées au hasard dans le cercle, aux bons fonds (le moteur essaie jusqu'à vingt emplacements par mine : si le cercle contient peu d'eau convenable, le champ peut compter moins de mines que demandé) et sont **armées dès le départ**.

Trois options n'existent que dans le fichier du scénario, table `[[minefield]]` :

| Clé | Effet |
|---|---|
| `ship_count` (1 à 10) | compteur de navires : la mine laisse passer les premiers navires et n'explose qu'au n-ième |
| `moored_depth_m` (2 à 50 m) | mines à orin, coffre à cette profondeur sous la surface (le champ est alors posé dans les eaux de plus de cette profondeur + 5 m) |
| `own_risk = true` | les mines menacent aussi leur propre camp |

### 3.5.3 Le déclenchement

**Mine de fond à influences.** Elle réagit à la signature de la coque qui passe au-dessus d'elle (champ magnétique, bruit). Elle explose sous le navire ou sous-marin d'un autre camp le plus proche dès que la **distance oblique** entre elle et la quille passe sous son **rayon d'action**. Ce rayon :
- est réglé pour que la mine explose au facteur de choc de quille 0,6 contre une coque de référence de 130 m (frégate) à 10 kt ;
- croît avec la longueur de la coque (moment magnétique), proportionnellement, entre 0,1 et 3 fois la référence ;
- croît avec la vitesse (bruit rayonné), de 0,6 fois à l'arrêt à 1,4 fois (plafond atteint vers 20 kt) ;
- est divisé par plus de trois (× 0,3) pour un **chasseur de mines** (coque amagnétique, propulsion silencieuse) : un bâtiment portant un sonar de chasse aux mines.

La quille d'un navire de surface est à 4,5 % de sa longueur sous la surface (5,9 m pour une frégate de 130 m) ; celle d'un sous-marin à son immersion plus 5 % de sa longueur.

**Dommages.** Ils suivent le **facteur de choc de quille** (racine carrée de la charge en kg de TNT divisée par la distance en mètres) : rien sous 0,1, toute la charge à partir de 1,0, proportionnel entre les deux. La mine frappe sous la flottaison, par le travers (3.2.2), et peut briser la poutre.

:::conseil
**Exemple : MDM-1 (1 120 kg) par 30 m de fond.**

| Cible | Vitesse | Rayon d'action | Résultat |
|---|---|---|---|
| Frégate 130 m | 10 kt | ≈ 56 m | explose si la frégate passe à moins d'environ 50 m à l'horizontale ; un peu plus de la moitié des dommages de la mine |
| Frégate 130 m | 5 kt | ≈ 45 m | il faut passer à moins d'environ 37 m |
| Frégate 130 m | 20 kt | ≈ 78 m | la frégate déclenche la mine à près de 75 m |
| Chasseur de mines 58 m | 4 kt | < 10 m | quille à 2,6 m, mine 27 m plus bas : elle reste muette |

**Ralentir dans une zone suspecte réduit nettement le risque.** Un chasseur de mines peut opérer au-dessus d'un champ de grosses mines de fond, pas d'un champ en eau très peu profonde.
:::

**Mine à orin.** Elle explose quand une coque qui descend jusqu'à son coffre passe presque à la verticale : la coque d'un navire de surface s'étend de la surface à sa quille, celle d'un sous-marin de son immersion moins 10 % de sa longueur à son immersion plus 10 % ; le coffre doit être dans cette tranche (à 1 m près), et la coque à moins de 8 m à l'horizontale (ou 6 % de sa longueur pour les grandes coques). Les dommages suivent le facteur de choc à la distance horizontale.

:::conseil
**Régler l'orin.** Un coffre à 5 m touche presque tous les navires (un patrouilleur de 30 m a une quille à 1,35 m : il passe dessus). Un coffre à 10 m laisse passer une frégate (quille à 5,9 m) mais pas un porte-avions (quille à près de 12 m), ni un sous-marin en plongée à la bonne immersion.
:::

:::fiche Déclenchement d'une mine
**Déclenchement** : une mine armée et une coque ennemie (navire ou sous-marin) dans les conditions ci-dessus, testées chaque seconde ; la plus proche est visée.
**Ce que fait la mine** : elle explose, inflige ses dommages selon le facteur de choc et disparaît. Avec un compteur de navires, elle laisse d'abord passer les n−1 premiers navires distincts (un navire qui reste au-dessus n'est compté qu'une fois).
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Facteur de choc de réglage | 0,6 contre 130 m à 10 kt |
| Facteur de vitesse | 0,6 + 0,4 × (vitesse / 10 kt), borné entre 0,6 et 1,4 |
| Facteur de taille | longueur / 130 m, borné entre 0,1 et 3 |
| Signature d'un chasseur de mines | × 0,3 |
| Tirant d'eau d'un navire | 4,5 % de la longueur |
| Dommages | nuls sous un facteur de choc de 0,1, complets à 1,0 |
| Mine à orin | portée horizontale 8 m ou 6 % de la longueur |

Toutes ces valeurs sont des hypothèses STORM, sauf la charge et les fonds de la mine (données de la base).
**Réglage** : options du champ dans le scénario (compteur, orin, risque pour son camp).
**IA** : l'IA ne voit pas les mines ennemies non découvertes : elle réagit après coup en envoyant un chasseur sur la zone (3.7).
**Journal** : « Une mine explose sous {0} ({1} m) », {1} étant la distance de l'explosion. La ligne apparaît pour vos unités, et pour les unités ennemies que votre camp suivait.
**Limites** : pas de mines à contact pur dérivantes, pas de mines à orin à influences, pas de délai de stérilisation ni d'autodestruction ; aucune signature magnétique propre à chaque classe (seulement la longueur).
:::

### 3.5.4 Le risque pour son propre camp

Par défaut, les mines d'un camp ne visent jamais ses propres bâtiments : le camp poseur est supposé connaître ses champs et ses chenaux. Un champ de scénario avec `own_risk = true` change cela : ses mines menacent aussi les navires et sous-marins de leur camp, partout dans le champ, sauf dans un chenal de leur camp.

:::attention
Avec `own_risk`, votre propre chasseur de mines peut sauter sur votre champ, et votre sous-marin aussi. Déclarez des chenaux si vous devez traverser.
:::

### 3.5.5 Les chenaux

Un **chenal** est un couloir à travers les champs d'un camp : une ligne brisée et une largeur. Il se déclare dans le fichier du scénario, table `[[mine_channel]]` : `side`, `points` (au moins deux points [latitude, longitude] en degrés), `width_m` (50 à 5 000 m), `known_by` (autres camps qui le connaissent, facultatif). L'IA en ouvre aussi un dans chaque champ défensif qu'elle mouille (3.7).

:::fiche Chenal à travers un champ
**Déclenchement** : permanent dès qu'un chenal est déclaré.
**Ce que fait le moteur** :
- aucune mine du camp n'est posée dans son chenal (champs du scénario et mouillages sur ordre) ;
- une mine du camp n'explose pas sous une unité qui se trouve dans le chenal **si le camp de cette unité connaît le chenal**. Le camp poseur le connaît toujours ; les autres seulement s'ils sont dans `known_by`.
**Valeurs** : largeur 50 à 5 000 m ; l'IA ouvre des chenaux de 600 m (hypothèse STORM).
**Réglage** : fichier du scénario, ou en cours de simulation : clic droit sur la carte, « Chenal : début ici », puis clic droit au point d'arrivée, « Chenal : fin ici » et une largeur (0,5, 1 ou 2 km). Le chenal est déclaré pour votre camp seul, par l'état-major, sans délai ; « Annuler le chenal » abandonne le point de départ. Les chenaux que votre camp connaît sont tracés en tirets sur la carte avec leur largeur.
**IA** : ouvre un chenal dans ses champs défensifs, le long de la route de ses propres navires.
**Journal** : pour l'IA, « Un chenal de {0} m de large est laissé à travers le champ de {2}, au relèvement {1}° (route maritime du camp). »
**Limites** : un camp qui ne connaît pas le chenal reste exposé aux mines proches de ses bords. Un chenal déclaré en cours de simulation n'a que deux points (déclarez-en plusieurs à la suite pour un tracé brisé) et ne peut pas être retiré. Les mines posées avant la déclaration d'un chenal ne sont pas retirées.
:::

### 3.5.6 Trouver et neutraliser : la chasse aux mines

Un **chasseur de mines** est, pour STORM, tout bâtiment portant un sonar de chasse aux mines. Il n'y a pas d'ordre « chasser » : le comportement dépend de sa vitesse.

:::fiche Chasse et neutralisation
**Déclenchement** : un chasseur de mines qui avance à 6 kt ou moins (ou stoppé).
**Ce que fait l'unité** :
1. **Recherche** : chaque mine d'un autre camp qu'il ne connaît pas encore, à moins de 500 m, a 2 % de chances par seconde d'être trouvée. Une mine trouvée est connue de tout le camp.
2. **Neutralisation** : il choisit la mine connue la plus proche à moins de 1 km et la neutralise en 15 minutes (engin téléopéré et charge). Une seule à la fois. S'il dépasse 6 kt ou s'éloigne à plus de 1 km avant la fin, la neutralisation est abandonnée.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Vitesse maximale de chasse | 6 kt |
| Portée de recherche | 500 m |
| Chance de trouver une mine à portée | 2 % par seconde (environ 9 chances sur 10 en deux minutes) |
| Distance de neutralisation | 1 km |
| Durée par mine | 15 min |

Hypothèses STORM.
**Réglage** : vitesse du chasseur (fiche, menu radial « Conduite ») ; amenez-le près des mines et ralentissez.
**IA** : l'IA envoie ses chasseurs sur les mines connues et les zones suspectes (3.7).
**Journal** : « {0} neutralise une mine ».
**Limites** : la recherche trouve aussi bien les mines de fond que les mines à orin, armées ou non ; la nature du fond ne l'influence pas. Pas de fausses alarmes. Les engins de neutralisation ne sont pas des unités.
:::

:::fiche Dragage
**Déclenchement** : un chasseur de mines de surface qui avance entre 6 et 10 kt : il file ses dragues.
**Ce que fait l'unité** : dans une bande de 100 m autour de lui, chaque seconde :
- il coupe les orins des mines à orin (50 % de chances par seconde) ;
- il fait exploser à distance de lui les mines de fond à influences posées par 60 m de fond ou moins (30 % de chances par seconde). Une mine à compteur compte la drague comme un navire.
Les mines concernées n'ont pas besoin d'être connues ; seules les mines armées d'autres camps sont draguées.
**Valeurs** : vitesse 6 à 10 kt, demi-largeur 100 m, 50 %/s (orin), 30 %/s (influence), fonds ≤ 60 m. Hypothèses STORM.
**Réglage** : vitesse du chasseur.
**IA** : l'IA chasse les mines de fond (elle approche ses chasseurs à 2,5 m/s, sous la vitesse de chasse) ; une mine à orin connue est draguée : le chasseur passe dessus à environ 8 kt, 1 km au-delà de chaque côté, jusqu'à ce que l'orin soit coupé. Journal : « L'unité {0} est envoyée draguer {2} mine(s) à orin connue(s) à {1} km… ».
**Journal** : « {0} neutralise une mine ».
**Limites** : à plus de 6 kt, le chasseur ne recherche plus et ne neutralise plus ; il reste exposé aux mines dont il déclenche lui-même l'influence (son rayon d'action croît avec la vitesse). Pas de drague acoustique ou magnétique distincte, pas de navire dragueur sans sonar.
:::

:::conseil
**Chasser ou draguer ?** Dans une zone où vous savez qu'il y a des mines de fond par moins de 60 m d'eau, un passage à 8–10 kt ouvre vite un couloir de 200 m, mais à vos risques. Contre des mines à orin, le dragage est très efficace. Pour des mines par grands fonds, seule la chasse (6 kt ou moins) les trouve et les neutralise, une par quart d'heure.
:::

### 3.5.7 Le sonar latéral des drones

:::fiche Levé au sonar latéral
**Déclenchement** : un drone (ou toute unité) portant un sonar latéral, **en plongée** et en mouvement.
**Ce que fait l'unité** : le sonar image le fond sur ses deux bords. Chaque fois qu'une mine d'un autre camp, encore inconnue, passe par son travers (devant à la seconde précédente, au travers ou derrière maintenant), un tirage décide si elle est vue. Une mine vue est connue de tout le camp, comme une mine trouvée par un chasseur, qui peut ensuite la neutraliser.
**Valeurs** :

| Grandeur | Sonar haute fréquence | Sonar basse fréquence |
|---|---|---|
| Portée par bord | 50 m | 150 m |
| Ouverture horizontale | 0,2° | 0,4° |
| Porteurs par défaut | drones de moins de 0,5 m de diamètre | drones de 0,5 m et plus |

- **Trou sous le drone** : rien n'est vu à une distance latérale inférieure à la hauteur du sonar au-dessus du fond (hauteur = profondeur du fond à la mine − immersion du drone).
- **Mines à orin** : vues de la même façon, la hauteur étant celle du sonar au-dessus du coffre (profondeur du coffre − immersion du drone) ; un coffre plus haut que le drone n'est pas vu (faisceaux tournés vers le bas, estimation).
- **Au-delà de la portée** : rien.
- **Résolution** : un objet doit couvrir au moins trois cellules de résolution le long de la route ; la cellule grandit avec la distance. Une mine est prise pour un objet de 1,5 m (estimation) : le sonar haute fréquence la résout sur toute sa portée, le sonar basse fréquence la perd au-delà d'environ 70 m de distance oblique.
- **Bord de fauchée** : sur les 20 % extérieurs de la portée, la probabilité baisse jusqu'à la moitié au bord.
- **Fond** (hypothèses STORM faute de données sur la nature des fonds) : selon le théâtre, sous une mine de fond — Baltique : vase au-delà de 50 m d'eau (bassins profonds), sable en deçà (plateaux côtiers) ; mer Noire : vase ; ailleurs : sable. Probabilité de base : sable 95 %, vase 80 % (la mine s'y enfonce en partie). Une mine à orin est vue sur fond d'eau, comme sur sable.

Hypothèses STORM et estimations.
**Réglage** : immersion et route du drone. Il n'y a pas d'ordre « lever » : tracez des routes parallèles au-dessus de la zone.
**IA** : l'IA n'envoie pas de drone à sonar latéral déminer (il ne neutralise pas) : ses chasseurs de mines seulement (3.7).
**Journal** : « {0} détecte une mine au sonar latéral ».
**Limites** : la nature du fond est une valeur par théâtre (ci-dessus), pas une carte des fonds : les fonds de graviers ou rocheux (70 % et 45 % dans le modèle) ne sont pas représentés. Un drone en surface ne lève rien. Un drone ne neutralise pas les mines qu'il trouve.
:::

:::conseil
**Espacer les routes.** Un drone haute fréquence à 10 m au-dessus du fond voit utilement de 10 à 50 m de chaque bord. Pour couvrir le trou sous lui avec la fauchée de la route voisine, espacez les routes d'environ 40 m (portée moins hauteur). Plus haut, la bande aveugle s'élargit ; trop haut (plus de 50 m au-dessus du fond), il ne voit plus rien.

Par exemple, par 50 m de fond, un drone à 40 m d'immersion vole à 10 m du fond : une mine à 25 m de sa route est vue avec 95 % de chances ; à 45 m, environ 66 % ; à 8 m, pas du tout.
:::

### 3.5.8 Missions de minage et de déminage

Plutôt que de donner un ordre à chaque bâtiment, vous pouvez confier le minage ou le déminage d'une zone à un groupe, sous forme de **mission** (fenêtre Missions, menu radial de la carte, ou fichier du scénario). La mission s'arrête d'elle-même une fois son but atteint : ses unités stoppent (un aéronef rentre à sa base) et le journal le dit.

:::fiche Mission de minage
**Déclenchement** : fenêtre Missions, type « minage » (nombre de mines et espacement réglables), zone tracée sur la carte ; ou menu radial « Nouvelle mission ». Affectez-y les poseurs : navires, sous-marins ou aéronefs portant des mines.
**Ce que font les unités** : chaque poseur reçoit un ordre de mouillage (3.5.2) dans la zone pour sa part du champ : les mines qui ne sont ni posées ni en cours de pose par les autres, au plus son stock. Les mines sont larguées à l'espacement de la mission au lieu des 150 m d'un ordre isolé. Un poseur qui a fini (part posée, stock épuisé, fond inadapté) stoppe ; un aéronef rentre.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Nombre de mines | 1 à 10 000 (20 par défaut dans la fenêtre) |
| Espacement | 50 à 2 000 m (150 m par défaut) |

**Fin** : réussie quand le champ est posé ; échouée quand tous les poseurs ont fini sans l'atteindre, ou sont perdus.
**Journal** : « Mission {0} : champ de mines posé ({1} mines sur {2}) », ou « Mission {0} échouée : {1} mines posées sur {2} (…) ». La fenêtre Missions et l'étiquette de la carte montrent l'avancement (« 12/20 mines posées »).
**IA** : l'IA continue de mouiller ses champs par ordres directs (3.7).
**Limites** : la mission ne vérifie pas d'avance que le fond convient : un poseur dont l'ordre est refusé est compté comme ayant fini. Les chenaux du camp restent vides de mines (3.5.5).
:::

:::fiche Mission de déminage
**Déclenchement** : fenêtre Missions, type « chasse aux mines » ou « dragage », zone tracée sur la carte ; dans le fichier du scénario, une zone ou un **chenal** (ligne et largeur). Affectez-y vos chasseurs de mines.
**Ce que font les unités** : la zone est découpée en **bandes parallèles** orientées selon sa plus grande longueur (nord-sud pour un cercle). Chaque chasseur prend la bande libre suivante, en rejoint l'extrémité la plus proche, puis la parcourt :
- en **chasse**, à 5,4 kt (sous la vitesse de chasse de 6 kt) : les mines sont trouvées et neutralisées comme en 3.5.6 ; un chasseur qui neutralise une mine stoppe le temps de l'opération, puis reprend sa bande ;
- en **dragage**, à 8 kt environ, dragues filées (fiche « Dragage »).
Quand toutes les bandes sont distribuées, les chasseurs rejoignent les mines connues qui restent dans la zone (à 400 m) jusqu'à ce qu'il n'y en ait plus.
**Valeurs** :

| Grandeur | Chasse | Dragage |
|---|---|---|
| Écart entre bandes | 800 m | 180 m |
| Vitesse sur la bande | 5,4 kt | 8 kt environ |
| Fin de bande atteinte à | 300 m | 300 m |

Hypothèses STORM.
**Fin** : réussie quand toutes les bandes sont fouillées et qu'aucune mine connue ne reste dans la zone (ou qu'aucun chasseur ne reste pour les neutraliser) ; échouée si les chasseurs sont perdus avant.
**Journal** : « Mission {0} : zone fouillée ({1} bandes sur {2}), {3} mine(s) connue(s) restante(s) » ; avancement « 3/7 bandes fouillées » dans la fenêtre et sur la carte.
**IA** : avec l'option de doctrine `naval_missions`, l'IA confie les mines connues à une mission de déminage (3.7).
**Limites** : seuls les navires prennent part à la fouille (un drone à sonar latéral affecté n'y participe pas). Un dragage fouille vite mais ne neutralise pas les mines de fond par plus de 60 m d'eau.
:::

:::conseil
**Chasse ou dragage ?** Une zone de 2 km de diamètre se fouille en chasse en trois bandes, soit un peu moins d'une heure de parcours plus un quart d'heure par mine trouvée ; en dragage, douze bandes à 8 kt, pour un résultat plus rapide contre les mines à orin. Pour ouvrir un passage, décrivez un chenal étroit plutôt qu'un cercle.
:::

### 3.5.9 Zones suspectes

Un navire qui saute sur une mine révèle qu'il y a un champ. Le camp touché ne connaît pas les autres mines, mais l'IA traite l'endroit comme **zone suspecte** pendant 6 heures et y envoie un chasseur, qui la fouille en six branches sur un cercle (3.7). Vous pouvez faire de même : envoyez un chasseur ralenti sur la zone et faites-le tourner à 6 kt ou moins.

### 3.5.10 Limites

- Pas de mines dérivantes, de mines remontantes (à propulsion) ni de mines intelligentes à classification de cible.
- Pas d'engins de neutralisation distincts (le temps de neutralisation résume l'opération).
- Pas de fausses alarmes ni d'objets ressemblant à des mines sur le fond.
- La nature du fond est une valeur par théâtre (Baltique vase ou sable selon la profondeur, mer Noire vase, sable ailleurs), pas une carte ; la profondeur du fond vient d'une maille de 0,25°.
- Les options de compteur, d'orin, de risque pour son camp et les chenaux ne s'éditent pas dans l'interface.
