## 8.2 La guerre électronique

STORM simule quatre familles de brouilleurs : les **brouilleurs de radar** (bruit), les **brouilleurs de communications**, les **brouilleurs de liaisons satellite** et les **brouilleurs GNSS**. Ce sous-chapitre en donne les règles ; le brouillage GNSS, qui touche la navigation et les armes guidées, est détaillé en 8.3. La détection passive des émissions, versant défensif de la guerre électronique, est au chapitre 5.2 ; les leurres (paillettes, leurres infrarouges et remorqués) au chapitre 2.5.

### 8.2.1 Allumer un brouilleur

Tous les brouilleurs d'une unité partent **éteints**. Ils s'allument et s'éteignent par la ligne « Brouillage » de la fiche d'unité, onglet Tactique (« arrêté — mettre en marche » / « en marche — arrêter »). Une unité qui porte plusieurs familles de brouilleurs a un bouton général (« tous arrêtés — tout mettre en marche » / « en marche — tout arrêter ») et un bouton par famille : brouilleur radar, brouilleur de communications, brouilleur GNSS, brouilleur des liaisons satellite, laser d'éblouissement. L'ordre suit les délais d'ordres (8.1).

**Les brouilleurs dédiés.** La base décrit les brouilleurs des plateformes de guerre électronique (le Compass Call EA-37B et ses deux brouilleurs, radar et communications ; les systèmes terrestres Krasukha-4 contre les radars, Borisoglebsk-2 contre les communications HF, VHF et UHF, Murmansk-BN contre les ondes courtes…) avec leur puissance, leur gain et leur bande ; quand ces valeurs ne sont pas publiées, elles sont calculées par un modèle de STORM. Un brouilleur de radar n'est pas un radar : il ne détecte rien. Un brouilleur de communications est reconnu comme tel quelle que soit sa bande.

| Famille | Qui est gêné | Votre camp aussi ? |
|---|---|---|
| Brouilleur de radar | les radars ennemis | non |
| Brouilleur de communications | les liaisons ennemies dans sa bande | non |
| Brouilleur de liaisons satellite | **tous** les terminaux satellite proches, et un satellite ennemi si la règle « armes spatiales » le permet | **oui** |
| Brouilleur GNSS | **tous** les récepteurs de navigation de sa zone | **oui** |

Tout brouilleur allumé est un **émetteur** : un brouilleur de radar est entendu par tous les détecteurs d'émissions ennemis ; un brouilleur de communications ou GNSS par ceux qui écoutent les communications (5.2.1) ; un brouilleur de liaisons satellite seulement par les satellites d'écoute électronique (7.2.6). Tous sont aussi entendus par ces satellites.

### 8.2.2 Le brouillage des radars

Un brouilleur de radar émet du bruit. Sa puissance utile est la **puissance apparente rayonnée qui tombe dans la bande du récepteur radar** (1 MHz) : un brouilleur qui étale 100 W sur 100 MHz n'en met qu'un watt dans la bande d'un radar (multiplié par son gain d'antenne). Le radar, lui, profite sur son propre écho d'un **gain de traitement** de 30 dB que le bruit ne partage pas. La formule complète est donnée en 5.1.9.

:::fiche Brouillage d'autoprotection
**Déclenchement** : brouilleur de radar allumé sur la cible elle-même.
**Ce que fait l'unité** : chaque radar ennemi qui la regarde voit son rapport signal sur bruit remplacé par signal sur (bruit + brouillage), le brouillage entrant par le lobe principal. En se rapprochant, le radar finit par brûler le brouillage : le rapport brouillage sur signal décroît comme le carré de la distance.
**Valeurs** : puissance, gain et largeur de bande du brouilleur (données de la base) ; bande du récepteur radar 1 MHz ; gain de traitement 30 dB (hypothèses STORM). Exemple de 5.1.9 : 10 W dans la bande ramènent la portée à 50 % d'un radar de 100 kW à environ 20 km contre une cible de 5 m².
**Réglage** : bouton « Brouillage ».
**IA** : l'IA allume le brouilleur de radar d'une unité quand un avion ou un navire ennemi est à moins de 100 km, et l'éteint sinon (« Brouilleur radar allumé : avion ou navire ennemi à moins de 100 km. ») ; elle laisse à leur mission les brouilleurs d'une escorte qui brouille ou d'un soutien électronique.
**Journal** : fiche d'unité : « Brouillage : en marche ».
**Limites** : brouillage de bruit seulement (pas de déception, de fausses cibles ni de vol de porte) ; un brouilleur gêne tous les radars quelle que soit leur fréquence ; pas de gestion de puissance ni de secteur.
:::

:::fiche Brouillage d'escorte
**Déclenchement** : brouilleur de radar allumé sur une unité autre que la cible, au-dessus de l'horizon du radar.
**Ce que fait l'unité** : le brouillage entre par le lobe principal du radar si le brouilleur est à moins de 2° de la cible vue du radar, sinon par les lobes secondaires, 30 dB plus bas. Il protège toutes les unités amies regardées par ce radar, d'autant mieux que le brouilleur est proche de leur direction et du radar.
**Valeurs** : demi-largeur du lobe principal 2°, lobes secondaires −30 dB (hypothèses STORM).
**Réglage** : bouton « Brouillage » de l'avion ou du navire d'escorte ; placez-le dans l'axe entre le radar ennemi et vos avions d'attaque.
**IA** : comme ci-dessus.
**Journal** : aucun.
**Limites** : la direction du brouilleur compte, non son altitude ; un brouilleur sous l'horizon du radar ne le gêne pas.
:::

Une mission d'escorte peut aussi allumer et éteindre elle-même les brouilleurs de ses avions selon la position du dispositif escorté (« Brouillage d'accompagnement », 2.4.6).

**Les missiles contre le brouilleur.** Un missile à autodirecteur radar (actif, semi-actif) qui vise une unité dont le brouilleur est allumé passe en **ralliement sur brouilleur** : il ne mesure plus que des angles et son bruit de guidage est doublé. Le brouillage gêne donc le missile, mais ne l'empêche pas d'arriver. Un brouilleur allumé n'attire pas les missiles antiradar, qui ne s'accrochent qu'aux radars.

**Les munitions détectées.** Les radars brouillés voient aussi moins bien les munitions ennemies (5.1.8) : le même calcul s'applique.

### 8.2.3 Le brouillage des communications

À chaque recalcul du réseau, STORM évalue pour chaque liaison la puissance de brouillage reçue :

J = Σ PAR / d² des brouilleurs ennemis allumés, dont la bande recoupe celle du moyen, et qui sont dans l'horizon radio de l'unité

La **marge de brouillage** d'une liaison de longueur d est :

marge = J × d² / (P × G)

où P est la puissance de l'émetteur le plus faible des deux extrémités (50 W pour une radio, 200 W pour une liaison de données, 400 W pour un poste HF, 1 W pour la radio d'un drone FPV) et G le gain de traitement du moyen (20 dB s'il « résiste au brouillage » : évasion de fréquence, étalement de spectre ; 1 sinon). Le brouillage le plus fort des deux extrémités est retenu.

| Marge | Effet sur la liaison |
|---|---|
| < 0,1 | aucun |
| 0,1 à 1 | **dégradée** : un niveau de qualité de moins (jamais sous « position générale »), délai doublé |
| ≥ 1 | **coupée** |

**Drones pilotés par radio.** Un drone piloté par la radio ou la radio FPV de son opérateur, dont la liaison est coupée par le brouillage, suit la procédure de perte de liaison (2.1.4) : maintien sur position 5 min, puis retour à sa base ou à son point de mise en œuvre ; il reprend son dernier ordre si la liaison revient.

**Poste HF.** La liaison HF d'une unité au nœud central est évaluée comme une liaison de 300 km : un brouilleur HF puissant au-dessus de l'horizon la coupe.

**Liaisons satellite.** Elles ne sont pas gênées par les brouilleurs de communications, seulement par les brouilleurs de liaisons satellite (8.2.4).

**Fibre optique.** Ni brouillée ni interceptée.

:::fiche Brouillage des communications
**Déclenchement** : brouilleur de communications allumé ; effet à chaque recalcul du réseau (toutes les 5 s, ou dans la seconde après l'allumage).
**Ce que fait l'unité** : les liaisons ennemies dans sa bande et sous son horizon sont dégradées ou coupées selon leur marge. Une liaison longue est plus fragile qu'une liaison courte (la marge croît comme le carré de la longueur).
**Valeurs** : puissance apparente rayonnée et bande du brouilleur (données de la base ; sans bande publiée, toutes les bandes) ; hauteur d'antenne d'un brouilleur terrestre 15 m (mât télescopique) ; seuils 0,1 et 1 ; gain de 20 dB d'un moyen résistant (hypothèses STORM).
**Réglage** : bouton « Brouillage ». Le calque « Réseaux de communication » montre les brouilleurs connus et les liaisons qui tiennent.
**IA** : l'IA allume le brouilleur de communications d'une unité quand une force ennemie de surface ou terrestre est à moins de 30 km, et l'éteint sinon (« Brouilleur de communications allumé : force ennemie à moins de 30 km. ») ; elle laisse à sa mission celui d'un avion de soutien électronique.
**Journal** : aucun ; les liaisons coupées disparaissent du calque, les unités isolées sont signalées « isolé » sur leur fiche.
**Limites** : la puissance des émetteurs est une hypothèse STORM par type de moyen ; le brouillage ne tient pas compte du relief entre le brouilleur et l'unité ; pas de brouillage des liaisons d'armes.
:::

### 8.2.4 Le brouillage des liaisons satellite

Ce brouillage n'existe que si le **domaine spatial** est activé. Les sources actives (brouilleurs allumés et zones de brouillage tracées dans le scénario) sont relevées toutes les 10 s.

| Règle | Valeur |
|---|---|
| Intensité sur un terminal | pleine jusqu'au tiers du rayon du brouilleur, puis décroissance linéaire jusqu'à zéro au rayon |
| Terminal coupé | intensité de 0,5 ou plus |
| Qui est touché | **tous** les terminaux de la zone, de tous les camps |
| Satellite neutralisé | si la règle « armes spatiales » de son camp est au moins « Réversibles » (7.5.1), chaque brouilleur (pas une zone) neutralise aussi le satellite de communications militaire d'un autre camp le plus haut dans son ciel (au-dessus de 10°) : plus aucun terminal ne passe par lui |
| Terminaux Starlink | brouillables seulement avec l'option Starlink du scénario |

Avec la pleine intensité jusqu'au tiers du rayon et une coupure à 0,5, **un terminal est coupé jusqu'aux deux tiers du rayon** du brouilleur.

:::fiche Drone piloté par satellite sans liaison
**Déclenchement** : un drone piloté par satellite (Starlink ou satellite militaire) dont la liaison est coupée (brouillage, hors couverture, satellite neutralisé).
**Ce que fait l'unité** : elle poursuit sa tâche pendant 2 minutes. Si la liaison ne revient pas, elle quitte sa mission et rentre à sa base (ou à son point de départ, faute de base). Si la liaison revient et tient 2 minutes, elle reprend sa tâche et sa mission. À la **seconde** coupure qui la fait rentrer, elle abandonne sa mission et poursuit son retour.
**Valeurs** : 2 min de coupure avant le retour, 2 min de liaison avant la reprise (hypothèses STORM).
**Réglage** : aucun ; tenez vos drones pilotés par satellite hors des zones de brouillage connues (calque « Brouillage (GNSS et satellites) » : contour violet, anneau violet autour d'une unité dont la liaison est coupée).
**IA** : identique.
**Journal** : « {drone} : liaison satellite coupée » ; « {drone} : liaison satellite coupée depuis 2 min, retour » ; « {drone} : liaison satellite rétablie » ; « {drone} : liaison rétablie, mais coupée deux fois : abandon de la mission, retour ». Fiche d'unité : « Liaison satellite : établie », « coupée (hors couverture ou brouillée) », « coupée, retour ».
**Limites** : pas de pilotage dégradé ni de navigation autonome vers l'objectif ; le drone ne cherche pas à sortir de la zone brouillée autrement qu'en rentrant.
:::

:::fiche Brouilleur de liaisons satellite (IA)
**Déclenchement** : chaque cycle du commandant de l'IA, pour chaque unité joignable portant un brouilleur de liaisons satellite.
**Ce que fait l'unité** : l'IA l'allume tant qu'un contact ennemi est connu à moins de 1,5 fois son rayon, et l'éteint quand il n'y en a plus. Elle le laisse éteint tant que ses propres drones pilotés par satellite opèrent dans son rayon, sauf menace aérienne. Avec le module de géopolitique, elle ne l'allume pas sous le niveau d'escalade 2. Une unité qui porte aussi un brouilleur GNSS a un interrupteur par famille : chaque brouilleur suit sa propre règle.
**Valeurs** : 1,5 fois le rayon (hypothèse STORM).
**Réglage** : sans objet.
**IA** : c'est un comportement de l'IA.
**Journal** : fenêtre Décisions de l'IA : « Brouilleur des liaisons satellite allumé : contact ennemi à moins de {km} km. » ; « … éteint : plus de contact ennemi à moins de {km} km (il gênerait aussi nos terminaux). » ; « … éteint : nos drones pilotés par satellite opèrent à moins de {km} km. »
**Limites** : l'IA ne raisonne que sur les contacts de son image.
:::

### 8.2.5 Autres actions électroniques

- **Brouillage GNSS** : chapitre 8.3.
- **Brouillage des satellites d'observation et éblouissement laser** : ils font échouer les prises de vue adverses pendant un passage ; ils relèvent du renseignement spatial et du contre-espace.
- **Opérations cyber** (coupure de réseau, brouillage du commandement, neutralisation d'un radar) : chapitre consacré à la géopolitique ; leurs effets sur les réseaux et les ordres sont résumés en 8.0.9 et 8.1.5.

### 8.2.6 Limites

- Brouillage de bruit seulement : pas de déception radar, de fausses cibles, de répéteurs ni de leurres actifs autres que les leurres remorqués (2.5).
- Un brouilleur de radar gêne tous les radars ennemis, quelle que soit leur bande ; il est entendu par les détecteurs comme un émetteur en bande X.
- Pas de brouillage des liaisons de guidage des armes ni des liaisons des drones FPV par fibre.
- L'IA allume d'elle-même chaque brouilleur selon sa règle : radar face à un avion ou un navire ennemi à moins de 100 km, communications face à une force ennemie à moins de 30 km, GNSS et liaisons satellite comme en 8.3 et 7.4.
- Une unité qui porte plusieurs brouilleurs a un bouton par brouilleur sur sa fiche, plus un bouton pour tous.
