## 3.7 L'IA en mer

L'IA de STORM commande ses forces navales à travers les mêmes ordres que vous (aller ici, mouiller des mines, ravitailler, tremper le sonar) et subit les mêmes règles physiques. Ce chapitre décrit ce qu'elle fait en mer, ce que la doctrine règle, et comment lire ses décisions.

### 3.7.1 Organisation

Une fois par minute, avant de planifier ses missions, le commandant de l'IA passe en revue ses moyens navals et leur confie des **tâches navales** : mouillage, chasse aux mines, ravitaillement, trempage, escorte. Une unité qui reçoit une tâche navale est retirée des missions du plan tant que la tâche dure (si elle était dans une mission de l'IA, elle la quitte d'abord). Les unités des missions écrites par le scénario ne sont jamais réquisitionnées.

Chaque tâche est activable par la **doctrine** du camp. Deux doctrines sont fournies :

| Comportement | Clé de doctrine | OTAN | Russie |
|---|---|---|---|
| Minage défensif des zones maritimes à interdire, avec chenal | `defensive_mining` | oui | oui |
| Minage offensif des eaux ennemies, selon l'escalade | `offensive_mining` | oui | oui |
| Chasse aux mines connues ou suspectes | `mine_hunting` | oui | oui |
| Ravitaillement à la mer plutôt que retour au port | `replenish_at_sea` | oui | oui |
| Hélicoptères à sonar trempé autour des patrouilles anti-sous-marines | `dipping_sonar` | oui | oui |
| Escorteurs par transport en route | `convoy_escorts` | 1 | 2 |
| Déminage et escorte confiés à des missions (déminage, convoyage) plutôt qu'à des ordres | `naval_missions` | non | non |

La doctrine russe accorde deux escorteurs par transport (protection rapprochée des lignes de ravitaillement du bastion) ; elle met comme l'OTAN l'accent sur le minage défensif des approches. Le profil (prudent, agressif…) et la difficulté de l'IA ne changent pas ces comportements navals.

L'immersion des sous-marins de l'IA n'est pas une décision du commandant : c'est l'immersion automatique des équipages (3.4.5), commune aux deux camps.

### 3.7.2 Minage défensif

:::fiche Minage défensif (IA)
**Déclenchement** : un objectif de la phase en cours qui demande d'**interdire** une zone aux milieux surface ou sous-marin (jamais un objectif « protéger »), dont le centre est en mer avec une profondeur connue, sans champ déjà ordonné pour lui. Avec la géopolitique active, le camp doit être autorisé au moins au niveau 2 (« conflit limité »).
**Ce que fait l'IA** : elle choisit l'unité navale libre la plus proche portant des mines dont les fonds d'emploi conviennent à la profondeur au centre de la zone, et lui ordonne de mouiller un champ : au plus 20 mines (ou son stock), dans un rayon égal à la moitié de celui de la zone (entre 500 m et 5 km). Elle déclare un **chenal** de 600 m de large à travers le champ, dans la direction de ses autres navires (sa route maritime), prolongé de 2 km de part et d'autre.
**Valeurs** : 20 mines, demi-rayon de la zone (500 m à 5 km), chenal de 600 m, marge de 2 km, niveau d'escalade 2 (hypothèses STORM).
**Réglage** : doctrine (`defensive_mining`).
**Journal** :
- « Zone maritime à interdire {1} : l'unité {0} mouille un champ défensif de {2} mines, rayon {3} km. »
- « Un chenal de {0} m de large est laissé à travers le champ de {2}, au relèvement {1}° (route maritime du camp). »
**Limites** : l'IA n'emploie que des navires et sous-marins poseurs, jamais d'aéronefs. Un seul champ par objectif.
:::

### 3.7.3 Minage offensif

:::fiche Minage offensif (IA)
**Déclenchement** : un objectif offensif de **destruction** dont la zone est centrée en mer (à défaut de données portuaires, ce sont les approches maritimes ennemies) et où la profondeur est connue. Avec la géopolitique active, le niveau autorisé doit être au moins 3 (« conflit ouvert ») et au moins le niveau que l'acte demande à cet endroit (un champ dans les eaux territoriales adverses demande 3).
**Ce que fait l'IA** : comme pour le minage défensif (poseur libre le plus proche, 20 mines au plus, demi-rayon de la zone), mais **sans chenal**. Si le niveau d'escalade ne le permet pas, le mouillage est différé et le refus journalisé une seule fois ; l'IA réessaie chaque minute.
**Valeurs** : niveau 3 au moins (hypothèse STORM).
**Réglage** : doctrine (`offensive_mining`) ; niveau d'escalade autorisé (fenêtre « Géopolitique »).
**Journal** :
- « Eaux ennemies {1} : l'unité {0} mouille un champ offensif de {2} mines, rayon {3} km (le niveau d'escalade {4} le permet). »
- « Minage offensif de {0} différé : il demande le niveau d'escalade {1}, niveau {2} autorisé. »
**Limites** : l'IA ne mouille que là où ses cartes (les données océaniques) donnent une profondeur. Elle ne cherche pas les routes de vos navires : elle mine les zones de ses objectifs.
:::

:::conseil
Si le scénario a une géopolitique, surveillez le niveau d'escalade de l'adversaire : son passage au « conflit ouvert » lui permet de miner vos approches. Un journal en mode Ares qui affiche « Minage offensif … différé » vous dit précisément quelles zones il vise.
:::

### 3.7.4 Chasse aux mines

:::fiche Chasse aux mines (IA)
**Déclenchement** :
- une mine d'un autre camp **connue** de l'IA, à moins de 20 km de l'un de ses navires ou de l'une de ses zones maritimes ;
- un navire de l'IA touché par une mine dans les 6 dernières heures : l'endroit devient **zone suspecte**.
**Ce que fait l'IA** : elle envoie le bâtiment de lutte contre les mines libre le plus proche (sonar de chasse aux mines ; un drone à sonar latéral n'est jamais choisi). Il fait route à pleine vitesse jusqu'à 3 km de la zone, puis avance à 2,5 m/s (sous la vitesse de chasse de 6 kt) :
- sur une mine connue, il s'en approche et stoppe à moins de 400 m : la neutralisation se fait alors d'elle-même (15 min par mine, 3.5.6) ;
- sur une zone suspecte sans mine connue, il la fouille en six branches sur un cercle de 900 m de rayon (60 % d'une zone de 1,5 km). Les mines trouvées en route sont ensuite traitées.
La zone est déclarée déminée quand il n'y a plus de mine connue et que la fouille est finie ; une zone suspecte déminée n'est pas fouillée de nouveau pendant 6 heures.
**Valeurs** : marge de 20 km, mémoire de 6 h, approche à 3 km, 2,5 m/s, arrêt à 400 m, zone de 1,5 km, six branches (hypothèses STORM).
**Réglage** : doctrine (`mine_hunting`).
**Journal** :
- « L'unité {0} est envoyée neutraliser {2} mine(s) connue(s) à {1} km, sur le passage des navires du camp. »
- « Un navire a sauté sur une mine : l'unité {0} est envoyée fouiller la zone, à {1} km. »
- « Unité {0} : zone déminée, fin de la chasse aux mines. »
**Limites** : l'IA ne drague pas. La zone suspecte est placée au point de l'explosion.
:::

### 3.7.5 Ravitaillement à la mer et pétroliers

:::fiche Ravitaillement à la mer (IA)
**Déclenchement** :
- un navire de surface de l'IA, libre ou dans une mission de l'IA, sous 40 % de carburant, avec un pétrolier du camp à moins de 300 km ;
- une patrouille de surface ou anti-sous-marine active de l'IA.
**Ce que fait l'IA** :
- elle envoie le navire se ravitailler sur le pétrolier le plus proche (3.6.1) au lieu de le renvoyer au port ;
- elle affecte un pétrolier libre à chaque patrouille et le tient en station à 40 km des navires de la patrouille, du côté où il se trouve (en arrière), en le repositionnant quand il s'écarte de plus de 15 km, jamais pendant qu'un navire se ravitaille sur lui ;
- un pétrolier stoppé avec des navires qui viennent à couple se met en route à 12 kt pour 50 km dans son cap, pour un ravitaillement en marche.
**Valeurs** : seuil 40 %, rayon 300 km, station à 40 km, tolérance 15 km, 12 kt, 50 km (hypothèses STORM).
**Réglage** : doctrine (`replenish_at_sea`).
**Journal** :
- « Le navire {0}, à {1} % de son combustible, se ravitaille à la mer auprès du pétrolier {2} ({3} km) au lieu de rentrer au port. »
- « Le pétrolier {0} se tient à {2} km en arrière des navires de la mission {1}. »
**Limites** : seul le carburant est transféré. Les pétroliers et navires sans armes sont tenus hors des patrouilles.
:::

### 3.7.6 Sonar trempé

:::fiche Stations de sonar trempé (IA)
**Déclenchement** : une patrouille anti-sous-marine active de l'IA.
**Ce que fait l'IA** : jusqu'à deux hélicoptères à sonar trempé sans mission, en vol avec au moins 60 % de carburant ou posés (pont, base) à 150 km au plus, sont affectés à la patrouille. Ils trempent sur un anneau de 15 km autour du centre des navires, sur six stations espacées de 60° ; les deux appareils commencent sur des stations opposées et passent à la station suivante toutes les 10 minutes (temps de transit compris). Sous 30 % de carburant, ou quand la patrouille prend fin, l'hélicoptère rentre.
**Valeurs** : 2 hélicoptères, anneau de 15 km, 6 stations, 10 min par station, retour sous 30 %, départ au-dessus de 60 % (hypothèses STORM).
**Réglage** : doctrine (`dipping_sonar`).
**Journal** :
- « L'hélicoptère {0} trempe son sonar sur un cercle de {2} km autour des navires de la mission {1}. »
- « L'hélicoptère {0}, à {1} % de son carburant, cesse ses stations de trempage et rentre. »
**Limites** : un hélicoptère posé décolle à la fin de sa remise en œuvre. Le transit entre deux stations est pris sur les 10 minutes.
:::

### 3.7.7 Escorte des transports

:::fiche Escorte de convoi (IA)
**Déclenchement** : un transport de l'IA en route : navire de surface sans armes (ni mines, ni sonar de chasse) ou portant une cargaison de carburant, sans mission, ordonné vers un point à plus de 5 km et filant plus de 2 kt (hors pétroliers en station et navires en cours de ravitaillement).
**Ce que fait l'IA** : elle lui affecte le nombre d'escorteurs de la doctrine, parmi ses navires de surface armés libres à moins de 150 km, en prenant d'abord des bâtiments anti-sous-marins si des sous-marins ennemis sont connus. Les escorteurs se placent à 3 km devant le transport ; plusieurs escorteurs s'étalent sur son avant (droit devant, puis à environ ±30° et ±60°). Loin de leur poste, ils y vont à pleine vitesse ; près de lui, à la vitesse du transport plus 2 kt. L'escorte cesse quand le transport arrive ou est perdu.
**Valeurs** : 1 (OTAN) ou 2 (Russie) escorteurs, rayon de recherche 150 km, poste à 3 km, trajet minimal 5 km (hypothèses STORM).
**Réglage** : doctrine (`convoy_escorts`, 0 pour aucune escorte).
**Journal** :
- « L'unité {0} escorte le transport {1} en route ({2} km) : escorte anti-sous-marine (sous-marins ennemis connus). »
- « L'unité {0} escorte le transport {1} en route ({2} km) : escorte de surface. »
- « Unité {0} : transport {1} arrivé ou perdu, fin de l'escorte. »
**Limites** : pas d'écran circulaire ni d'escorte arrière ; le poste est recalculé une fois par minute.
:::

**Option `naval_missions`.** Avec cette option de doctrine (absente des doctrines fournies), l'IA confie les mines connues près de ses navires ou de ses zones maritimes à une **mission de déminage** (zone couvrant les mines connues à moins de 5 km les unes des autres, 1 km de marge, le chasseur libre le plus proche) au lieu d'y envoyer le chasseur par ordres ; et un transport en route reçoit une **mission de convoyage** vers sa destination, avec le nombre d'escorteurs de la doctrine, seuil de pertes 50 % (3.5.8, 3.6.4). Journal : « Mission {0} : l'unité {1} déblaie {2} mine(s) connue(s) (à {3} km). » et « Mission {0} : le transport {1} fait route en convoi avec {2} escorteur(s) ({3} km à parcourir). »

### 3.7.8 Sous-marins de l'IA

Les sous-marins de l'IA sont employés dans les missions du plan (patrouilles, frappes) comme les navires. Leur immersion, leur schnorchel, leur course silencieuse sous menace et leurs vacations radio relèvent de l'immersion automatique (3.4.5), avec exactement les mêmes règles que pour vos sous-marins. Elle ne s'appuie que sur le tableau tactique du camp de l'IA : un sous-marin de l'IA ne plonge pas sous la couche à cause d'un navire qu'il ne connaît pas.

### 3.7.9 Lire le journal des décisions

La fenêtre **« Décisions de l'IA »** liste les décisions des commandants (niveaux théâtre, opératif, tactique). Elle n'est lisible qu'en **mode Ares** (menu Affichage : « Mode Ares (la vérité, toutes les unités) ») ; hors de ce mode, elle affiche « Les intentions de l'IA ne se voient qu'en mode Ares (menu Affichage), puis au débriefing. » Le débriefing reprend ces décisions sous « Intentions de l'IA », filtrables par niveau (Toutes, Théâtre, Opératif, Tactique).

Les décisions navales apparaissent au niveau **opératif** (mines, chasse, ravitaillement, trempage, escorte) ; le retour d'un hélicoptère et les choix d'immersion des sous-marins au niveau **tactique**. Les unités y sont désignées par leur **numéro**, les zones et missions par leur nom.

Les choix d'immersion de **vos** sous-marins sont écrits dans le même journal : c'est là, en mode Ares ou au débriefing, que vous lisez pourquoi un sous-marin a plongé ou est remonté.

:::conseil
**Lire une séquence.** En mode Ares, une suite comme :
- « Un navire a sauté sur une mine : l'unité 41 est envoyée fouiller la zone, à 18 km. »
- « Unité 41 : zone déminée, fin de la chasse aux mines. »
- « Le navire 12, à 37 % de son combustible, se ravitaille à la mer auprès du pétrolier 30 (64 km) au lieu de rentrer au port. »

vous dit que l'adversaire a perdu un navire sur un champ, qu'il a fouillé la zone (et l'a peut-être nettoyée : vérifiez la carte, vos mines y sont-elles encore ?), et qu'un de ses bâtiments va rester sur zone grâce à un pétrolier situé à 64 km : une cible de valeur.
:::

### 3.7.10 Limites

- L'IA n'emploie pas d'aéronefs poseurs de mines ni ne drague.
- Elle n'organise pas de recherche anti-sous-marine coordonnée au-delà des patrouilles et des stations de trempage (pas de barrage de bouées, pas de chasse sur un contact précis par plusieurs unités au titre des tâches navales).
- Elle ne réapprovisionne pas ses poseurs et n'a pas de notion de port.
- Elle ne réagit au risque de mines qu'après coup (mine trouvée ou navire touché) ; elle n'évite pas d'elle-même les zones probablement minées.
- Les hélicoptères posés ne sont pas employés pour le trempage.
