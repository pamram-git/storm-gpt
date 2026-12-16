# Combat terrestre

## 4.0 Vue d'ensemble

Ce chapitre décrit ce que font les unités terrestres de STORM : comment elles roulent sur route et en tout-terrain, comment elles franchissent l'eau et les ponts, comment une formation se déplace en colonne ou en ligne, comment un équipage voit, choisit sa cible, tire et encaisse, comment l'artillerie tire et ce que le coup fait en arrivant, ce qu'il reste de la logistique au sol, ce que l'IA adverse fait de ses forces terrestres, et comment les unités sont transportées et l'infanterie marche.

Les règles décrites ici s'appliquent **de la même façon aux deux camps**. Un char de l'IA roule, voit, tire et brûle son carburant selon les mêmes lois que les vôtres ; l'IA n'a ni meilleure vue, ni meilleur blindage, ni munitions en plus (voir 4.6).

### 4.0.1 Ce qui est simulé

| Domaine | Ce que STORM calcule | Sous-chapitre |
|---|---|---|
| Mouvement | Vitesse sur route du véhicule réduite par la classe de route, ou en tout-terrain par l'occupation du sol et la pente ; chenillés et véhicules à roues distincts ; consommation de carburant selon le régime | 4.1 |
| Itinéraires | Réseau routier réel du théâtre, itinéraire le plus rapide, ponts et charge limite des ponts, gués, contournement des obstacles | 4.1 |
| Formations | Ordre donné à toute une formation : colonne sur route ou ligne en tout-terrain, vitesse du plus lent, délai d'ordre selon l'échelon | 4.2 |
| Missions terrestres | Attaque, défense, freinage, reconnaissance | 4.2 |
| Tir direct | Probabilité de toucher physique (dispersion, télémétrie, correction de visée, stabilisation), silhouette présentée, défilement de caisse, missiles antichars guidés | 4.3 |
| Protection | Blindage par face et par type de projectile, obliquité, blindage réactif, protection active, fumigènes, effets derrière le blindage | 4.3 |
| Tir indirect | Trajectoire balistique, dispersion selon la portée, mission de tir et évaluation des dégâts, effets du souffle et des éclats sur blindés et véhicules légers | 4.4 |
| Logistique | Carburant et munitions emportés, rechargement des lanceurs | 4.5 |
| IA | Garnisons, freinage, effort principal et réserve, rapport de forces avant l'attaque, appui, préparation et contre-batterie de l'artillerie, journal des décisions | 4.6 |
| Transport et infanterie | Unités portées par un véhicule, un aéronef ou un navire : capacité, embarquement, débarquement, largage, perte du porteur ; marche de l'infanterie à pied ; mise à terre par l'IA | 4.7 |

### 4.0.2 Les grandeurs et leur origine

Toutes les grandeurs physiques sont calculées en unités du système international (mètres, secondes, kilogrammes) ; l'interface les convertit à l'affichage selon vos options. Dans ce manuel, la valeur SI est donnée d'abord, la conversion entre parenthèses quand elle aide. Les épaisseurs de blindage sont exprimées en **millimètres d'acier homogène laminé équivalent** (RHA), l'unité dans laquelle les constructeurs et la littérature spécialisée publient protections et perforations.

On distingue trois origines pour les valeurs citées :

- **donnée de la base** : une valeur publiée propre à un matériel (vitesse sur route, masse au combat, blindage d'une face, perforation d'une munition, portée d'un canon, type de télémètre…) ;
- **hypothèse STORM** : une règle commune choisie pour la simulation, faute de donnée publiée (par exemple, la part de la vitesse sur route conservée dans une forêt) ;
- **estimation** : une valeur calculée par un modèle à partir de données publiées (par exemple, le rayon dans lequel un obus de 155 mm met hors de combat un camion, tiré d'un modèle de souffle et d'éclats).

### 4.0.3 Comment lire les fiches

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

- le **Journal des engagements** (tirs directs et leur résultat, éclatements d'obus, pertes) ;
- la fenêtre **Décisions de l'IA**, lisible en **mode Ares** (menu Affichage) pendant la simulation, puis dans le **débriefing** ;
- la **fiche d'unité** (tâche en cours, itinéraire, blindage, tir direct) et la fenêtre **Raisonnement de l'unité**.

### 4.0.4 Le pas de temps des unités terrestres

Les véhicules terrestres sont avancés **une fois par seconde** simulée, comme les navires. Le tir direct automatique est examiné à la même cadence ; les projectiles en vol, eux, sont suivis dix fois par seconde et arrivent au dixième de seconde près. Un ordre d'attaque est réexaminé toutes les cinq secondes.

### 4.0.5 Ordres et délais

Les ordres aux unités terrestres passent par le réseau de commandement de votre camp, avec les délais réglés dans **Options › Réalisme › Délais d'ordres** (« aucun », « simplifiés », « réalistes », ou « selon le scénario »). Une unité hors de portée de son réseau ne reçoit l'ordre qu'au retour de la liaison (« {0} ordre(s) en attente : unité hors de portée de son réseau, transmis dès que la liaison revient. »).

En délais **réalistes**, s'ajoute au temps de transmission le temps que prend l'échelon pour exécuter :

| Destinataire | Délai d'exécution |
|---|---|
| Véhicule isolé | 1 min |
| Formation de 1 à 5 véhicules (section) | 2 min |
| Formation de 6 à 20 véhicules (compagnie) | 5 min |
| Formation de plus de 20 véhicules (bataillon) | 15 min |

Définir une mission terrestre, en revanche, est un travail d'état-major : la mission existe aussitôt, seule l'affectation des unités subit le délai.

:::conseil
Un bataillon met un quart d'heure à démarrer en délais réalistes. Donnez vos ordres de formation tôt, et réservez les ordres véhicule par véhicule aux réactions urgentes : un char isolé obéit en une minute.
:::

### 4.0.6 Ce qui n'est pas simulé

:::fiche Limites générales du domaine terrestre
**Déclenchement** : sans objet.
**Ce que fait l'unité** : sans objet.
**Valeurs** : sans objet.
**Réglage** : sans objet.
**IA** : les mêmes limites s'appliquent à l'IA.
**Journal** : aucun.
**Limites** :
- l'unité simulée est le **véhicule** (ou le système d'arme) ; l'infanterie est une **équipe** ou une **section**, jamais le fantassin isolé. Elle peut être transportée et marche à pied (4.7), mais n'a ni couvert ni vulnérabilité qui lui soient propres ;
- pas de moral, de fatigue, de suppression par le feu ni de cohésion des unités terrestres : un véhicule qui n'est pas touché se bat jusqu'au bout ;
- pas de génie : pas de champs de mines terrestres, d'obstacles, de destructions, de franchissement par pont d'assaut ni de travaux de protection ;
- pas de météo sur la mobilité : la pluie, la neige tombée ou le dégel ne changent pas la vitesse en tout-terrain (seule la classe « neige et glace » de l'occupation du sol compte) ;
- pas de ravitaillement des unités terrestres ni de réparation au sol (4.5) ;
- pas de pannes ni de pertes accidentelles.
:::
