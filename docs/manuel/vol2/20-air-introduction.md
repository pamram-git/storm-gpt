# Domaine aérien

## 2.0 Vue d'ensemble

Ce chapitre décrit tout ce que font les aéronefs de STORM : comment ils volent et consomment leur carburant, comment ils décollent, se posent et se réarment, comment ils exécutent une mission, comment leurs équipages réagissent d'eux-mêmes face à la menace, comment les escadrons s'organisent pour tenir une patrouille dans la durée, et ce que l'IA adverse fait de ses moyens aériens.

Les règles décrites ici s'appliquent **de la même façon aux deux camps**. Un avion de l'IA vole, consomme, esquive et se ravitaille selon les mêmes lois que les vôtres ; l'IA ne dispose d'aucun avantage de performance ni d'information (voir 2.7).

### 2.0.1 Ce qui est simulé

| Domaine | Ce que STORM calcule | Sous-chapitre |
|---|---|---|
| Vol | Modèle de masse ponctuelle fondé sur l'énergie : traînée, poussée disponible selon l'altitude, montée limitée par l'excédent de puissance, virage limité par le facteur de charge et la portance, vent | 2.1 |
| Carburant | Débit calé sur les tables de performance de la base, à chaque instant selon la poussée demandée ; niveau de retour (bingo) recalculé en permanence | 2.1 |
| Hélicoptères et drones | Modèle simplifié pour les voilures tournantes (vol stationnaire) ; drones à batterie ; liaison de l'opérateur | 2.1 |
| Bases | Pistes, abris durcis, hangars, parkings, dépôts de munitions, réservoirs de carburant, remise en œuvre, déroutement | 2.2 |
| Porte-avions | Catapultes ou tremplin, cadence de lancement, appontage un par un, état de la mer, soute à munitions | 2.2 |
| Missions | Patrouille, balayage, frappe, escorte, suppression des défenses, reconnaissance, guet aérien, ravitaillement en vol, transport ; heure sur l'objectif, patrouilles et seuil de départ, enchaînements ; tir à distance de sécurité | 2.3 |
| Plan de vol | Plan généré par le moteur, modifiable point par point sur la carte et dans un tableau (altitude, vitesse, régime) | 2.4 |
| Réflexes et tactiques | Esquive de missile, leurres, tir puis dégagement (crank), mise en faisceau (notch), coupure des émissions selon la menace, profils d'attaque | 2.5 |
| Logistique aérienne | Choix de l'armement au réarmement, patrouille continue avec relève, relève par la base, ravitaillement en vol | 2.6 |
| IA | Missions créées, ravitailleurs et guet aérien planifiés, coordination selon la difficulté, journal des décisions | 2.7 |
| Combat air-air | Quand un avion tire (part de la portée, qualité de la piste, un missile par avion ennemi), règle forfaitaire du missile en vol, tirs air-sol automatiques | 2.8 |

### 2.0.2 Les grandeurs et leur origine

Toutes les grandeurs physiques sont calculées en unités du système international (mètres, secondes, kilogrammes, newtons) ; l'interface les convertit à l'affichage selon vos options (nœuds, pieds, milles nautiques). Dans ce manuel, la valeur SI est donnée d'abord, la conversion entre parenthèses.

On distingue trois origines pour les valeurs citées :

- **donnée de la base** : une valeur publiée propre à un matériel (masse à vide, carburant interne, facteur de charge maximal, surface équivalente radar, cadence de catapultage d'un porte-avions…) ;
- **hypothèse STORM** : une règle commune choisie pour la simulation, faute de donnée publiée (par exemple, la distance à laquelle un avion de frappe descend en très basse altitude) ;
- **estimation** : une valeur calculée par un modèle à partir de données publiées (par exemple, les tables de performance d'un réacteur reconstituées à partir de sa poussée et de sa consommation spécifique).

### 2.0.3 Comment lire les fiches

Chaque comportement est décrit par une fiche normalisée :

:::fiche Exemple de fiche
**Déclenchement** : la condition qui fait agir l'unité.
**Ce que fait l'unité** : la suite d'actions, dans l'ordre.
**Valeurs** : les seuils, distances et durées employés.
**Réglage** : où vous l'activez ou le réglez (fenêtre, panneau, clé de scénario) — ou « automatique ».
**IA** : si l'IA l'utilise, et comment.
**Journal** : la ligne affichée, telle que vous la lisez ; les éléments entre accolades `{…}` sont remplacés par les valeurs du moment.
**Limites** : ce qui n'est pas modélisé ou peut échouer.
:::

Les lignes de journal citées proviennent de trois endroits :

- le **Journal des engagements** (tirs, coups au but, pertes, leurres, départs des patrouilles d'une frappe, lancement et annulation des missions enchaînées) ;
- la fenêtre **Décisions de l'IA**, qui recueille aussi les décisions automatiques de vos propres équipages et escadrons (tactiques aériennes, logistique aérienne). Elle n'est lisible qu'en **mode Ares** (menu Affichage) pendant la simulation, puis dans le **débriefing** ;
- la **fiche d'unité** et la fenêtre **Raisonnement de l'unité**, qui expliquent ce qu'une unité fait à l'instant.

:::attention
Dans les lignes des tactiques et de la logistique aérienne (« Aéronef {0} : … »), `{0}` est le **numéro** de l'unité et non son nom, et les contacts sont désignés par leur numéro seul (« contact 12 ») alors que le Journal des engagements écrit « C12 ».
:::

### 2.0.4 Ce qui n'est pas simulé

:::fiche Limites générales du domaine aérien
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : les mêmes limites s'appliquent à l'IA.
**Journal** : aucun.
**Limites** :
- pas de modèle à six degrés de liberté : l'avion est un point qui possède une vitesse, une altitude, un cap et une énergie. Pas de roulis ni d'incidence explicites, pas de décrochage dynamique ni de vrille ;
- l'armement emporté ne modifie ni la masse ni la traînée de l'avion : un chasseur chargé de bombes vole comme en lisse ;
- l'altitude est une altitude au-dessus de la mer. Hors du profil d'attaque à basse altitude (2.5), un avion ne suit pas le relief et ne s'écrase pas contre une montagne ; il ne s'écrase qu'en atteignant le niveau de la mer ;
- le décollage et l'atterrissage ne sont pas simulés en détail : l'avion apparaît 300 m au-dessus de sa base à sa vitesse d'attente, et il est posé dès qu'il arrive à 2 km de sa base ;
- pas de météo sur les opérations aériennes en dehors du vent (route et vitesse sol) et de l'état de la mer sur les ponts d'envol ; les nuages et la pluie agissent sur les capteurs, non sur le vol ;
- pas de pannes, de fatigue des équipages ni de pertes accidentelles.
:::

### 2.0.5 Ordres, délais et commandement

Les ordres directs (aller à, patrouiller, rentrer, changer d'altitude ou de vitesse) et les affectations à une mission passent par le réseau de commandement de votre camp, avec les délais d'ordres fixés dans les options de réalisme : un aéronef hors de portée de son réseau ne reçoit l'ordre qu'au retour de la liaison (« {0} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. »).

En revanche, **définir** une mission, modifier ses liens, sa planification ou son plan de vol est un travail d'état-major : ces réglages s'appliquent sans délai. Une fois affecté, l'avion est conduit par la mission elle-même, seconde après seconde.

:::conseil
Créez et planifiez vos missions pendant que le temps est en pause : tout ce qui relève de l'état-major (zone, liens, heure sur l'objectif, plan de vol, logistique) est immédiat. Seule l'affectation des avions subit le délai d'ordre.
:::
