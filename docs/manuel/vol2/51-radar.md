## 5.1 Le radar

Le radar est le capteur central de STORM : il donne une position, voit loin, de jour comme de nuit et à travers les nuages. Il a deux faiblesses : il se signale à tous les détecteurs de radar de l'adversaire (5.2), et il souffre du relief, du fouillis de mer et de sol, de la pluie, du creux Doppler et du brouillage. Ce sous-chapitre décrit chacun de ces effets.

### 5.1.1 L'équation radar

STORM ne résout pas l'équation radar terme à terme à partir de la puissance et du gain. Il part d'une **portée de référence** propre à chaque radar : la distance à laquelle il a **une chance sur deux par balayage** de détecter une cible de **5 m²** vue de face. Cette portée est :

- une **donnée de la base** quand le constructeur publie une portée contre une cible déclarée (elle est alors ramenée à 5 m²) ;
- sinon une **estimation** : pour les radars de la base reconstruite, la portée maximale publiée elle-même ; pour les autres, 0,565 fois la portée maximale (médiane des radars dont les deux chiffres sont publiés).

Tout le reste est physique. Le rapport signal sur bruit varie comme la puissance quatrième de la distance et proportionnellement à la surface équivalente radar (SER) de la cible :

S/B = S/B₅₀ × (R₅₀ / R)⁴ × (σ / 5 m²) × pertes

où S/B₅₀ ≈ 18,9 (12,8 dB) est le rapport qui donne 50 % de détection à une probabilité de fausse alarme de 10⁻⁶. Conséquence directe : **la portée varie comme la racine quatrième de la SER**.

| SER de la cible | Portée relative (à 50 %) | Exemple d'ordre de grandeur |
|---|---|---|
| 0,01 m² | 0,21 | missile de croisière furtif |
| 0,1 m² | 0,38 | missile antinavire |
| 1 m² | 0,67 | chasseur moderne de face |
| 5 m² | 1 | cible de référence |
| 100 m² | 2,1 | avion de transport |
| 1 000 m² | 3,8 | navire de guerre |

**La SER selon l'aspect.** La base donne, quand elle les publie, quatre valeurs : de face, de flanc, de l'arrière, de dessus. STORM interpole linéairement entre face, flanc et arrière selon l'angle sous lequel le radar voit la cible, puis mêle la valeur de dessus selon le carré du sinus de l'angle de site (un radar aéroporté qui regarde un navire de haut voit davantage le pont). Sans valeur publiée, STORM prend une SER typique du milieu : 5 m² pour un aéronef, 10 m² pour un véhicule, 1 000 m² pour un navire.

### 5.1.2 La fluctuation de la cible

Une cible réelle scintille : sa SER change d'un balayage à l'autre. STORM applique le modèle de **Swerling 1** (fluctuation lente, d'un balayage à l'autre), qui donne la probabilité de détection par balayage :

P_d = P_fa^(1 / (1 + S/B)), avec P_fa = 10⁻⁶

| Distance / portée de référence | Probabilité par balayage |
|---|---|
| 0,5 | 96 % |
| 0,7 | 84 % |
| 0,8 | 75 % |
| 0,9 | 63 % |
| 1,0 | 50 % |
| 1,1 | 37 % |
| 1,2 | 26 % |
| 1,5 | 5 % |
| 2,0 | 0,2 % |

Il n'y a donc pas de « portée de détection » nette : un radar voit souvent une cible un peu au-delà de sa portée de référence, et la rate parfois bien en deçà. Pour qu'un contact apparaisse sur votre carte, il faut **trois détections** (5.4.2) : à 1,2 fois la portée de référence et un balayage toutes les 10 s, comptez plusieurs minutes.

:::fiche Détection radar
**Déclenchement** : à chaque balayage d'un radar allumé, pour chaque cible ennemie d'un milieu qu'il voit, dans sa portée maximale, au-dessus de l'horizon.
**Ce que fait l'unité** : elle calcule la SER vue sous l'angle du moment, les pertes (pluie, fouillis), le brouillage, puis la probabilité de détection, et tire au sort. Une détection réussie et non masquée par le relief donne une **position** (avec son altitude), entachée d'une erreur.
**Valeurs** : portée de référence (donnée de la base ou estimation) ; portée maximale (donnée de la base) ; période de balayage (donnée de la base, sinon gabarit : 1 s pour un radar multifonction, 2 s pour un radar aéroporté, 4 s pour un radar de veille, 6 s pour un radar d'acquisition, 10 s pour un radar de guet lointain) ; erreur de position : la moitié de (précision en distance + distance × précision angulaire), au moins 5 m par axe ; gabarit : 30 m et 0,25°.
**Réglage** : posture d'émission de l'unité (5.5). Un radar éteint ne détecte rien.
**IA** : identique.
**Journal** : aucune ligne ; le contact apparaît dans la fenêtre Contacts avec « radar » dans la colonne Capteurs.
**Limites** : pas de saturation du radar (nombre de pistes illimité) ; pas de fausses alarmes affichées (le seuil de 10⁻⁶ ne sert qu'à la forme de la courbe) ; pas de résolution en distance : deux avions en formation serrée font un seul écho (5.4).
:::

### 5.1.3 Les radars et les milieux

Le milieu que voit un radar dépend de son rôle (donnée de la base) :

| Type de radar | Voit |
|---|---|
| Veille aérienne terrestre (défense sol-air), acquisition | aéronefs (et munitions en vol) |
| Veille navale, veille volumétrique, radar multifonction | aéronefs et navires |
| Conduite de tir aéroporté, guet aérien avancé | aéronefs et navires (mais voir le creux Doppler, 5.1.7) |
| Radar maritime aéroporté | aéronefs et navires |
| Radar de surface (désignation d'objectifs) | navires |
| Surveillance du champ de bataille, surveillance du sol aéroportée | navires et véhicules |
| Radar doté d'un mode « cibles mobiles au sol » publié | en plus : véhicules **en mouvement** |
| Radar doté d'un mode de cartographie à synthèse d'ouverture publié | en plus : véhicules **à l'arrêt** (5.1.7) |

**Radar de navigation.** STORM appelle radar de navigation un radar de surface, de 60 km de portée au plus, incapable de voir les aéronefs. Il reste allumé en posture « navigation » (5.5).

### 5.1.4 L'horizon

Les ondes radar et la lumière se courbent un peu avec l'atmosphère. STORM applique la règle classique de la Terre aux 4/3 :

horizon (m) ≈ 4 120 × (√h₁ + √h₂), hauteurs en mètres

Les hauteurs retenues sont :

| Porteur ou cible | Hauteur |
|---|---|
| Aéronef | son altitude (au moins 10 m) |
| Navire de surface | 15 m au-dessus de l'eau (mât, superstructures) |
| Véhicule ou installation au sol | 3 m |
| Sous-marin en surface ou à faible immersion | comme un navire |

| Configuration | Horizon |
|---|---|
| Navire contre navire | ≈ 32 km |
| Navire contre avion à 100 m | ≈ 57 km |
| Véhicule contre véhicule (terrain plat) | ≈ 14 km |
| Véhicule contre avion à 9 000 m | ≈ 400 km |
| Navire contre avion à 10 000 m | ≈ 430 km |

:::conseil
**Voler bas.** Un avion à 30 m n'est vu par un radar de navire qu'à environ 38 km ; un missile antinavire rasant la mer à 5 m, à environ 25 km. Dans STORM, l'horizon est souvent la vraie limite d'un radar de surface contre une cible basse, bien avant sa portée nominale. À l'inverse, un radar de guet aérien avancé placé à 9 000 m voit tout ce qui vole dans un rayon de plusieurs centaines de kilomètres.
:::

### 5.1.5 Le relief et la végétation

Au-delà de l'horizon, le **relief** peut masquer la cible. STORM trace le segment entre le capteur et la cible sur la Terre courbe et le compare au sol augmenté de la hauteur de ce qui le couvre (arbres, bâtiments).

| Règle | Valeur |
|---|---|
| Quand le test est fait | une des deux extrémités sous 3 000 m et trajet de plus de 2 km |
| Pas de test | entre deux points en mer (navire contre navire, avion bas sur l'eau contre navire) ; les îles ne masquent donc pas |
| Échantillonnage (cas général) | un point tous les 3 km, entre 4 et 24 points ; points au-dessus de 2 500 m ignorés |
| Entre deux unités au sol | profil fin, un point tous les 30 m ; les 40 premiers et derniers mètres ignorés (un véhicule en lisière voit dehors) |
| Bois entre deux unités au sol | la vue traverse jusqu'à 100 m de bois avant d'être bloquée ; le sol et les bâtiments bloquent aussitôt |
| Fumigènes | un écran de fumée coupe la vue entre deux unités au sol |

Les positions utilisées par ce test sont arrondies à une grille d'environ 450 m pour le cas général (environ 8 m entre deux unités au sol) : le résultat est le même pour deux unités très proches.

:::fiche Masque du relief
**Déclenchement** : une détection que le tirage accorderait, par un capteur autre que le sonar.
**Ce que fait l'unité** : rien de particulier ; si le relief ou la végétation coupe la ligne de vue, la détection est perdue pour ce balayage.
**Valeurs** : voir le tableau ci-dessus ; hauteur des yeux d'un véhicule 2,5 m ; hauteur d'une cible au sol : hauteur publiée de la caisse et de la tourelle, sinon 2,2 m.
**Réglage** : par le placement de vos unités. Un avion qui suit le relief à basse altitude (2.5.8) profite pleinement de ce masque.
**IA** : identique.
**Journal** : aucun.
**Limites** : le relief est échantillonné de loin en loin sur les longs trajets (une arête étroite peut passer entre deux points au-delà de 72 km) ; pas de diffraction radar au-delà d'une crête ; pas de multitrajets.
:::

### 5.1.6 Le fouillis et la pluie

**Fouillis de mer.** Un radar **sans traitement Doppler** (radars de navires, radars maritimes aéroportés, radars de surface) perd **1,5 dB par degré de l'état de la mer** contre un navire, et contre un aéronef volant sous 100 m au-dessus de la mer. L'état de la mer est celui du milieu du trajet (calculé à partir du vent, 3.0.3).

**Fouillis de sol.** Un radar sans traitement Doppler perd **10 dB** contre un véhicule au sol.

**Pluie.** La pluie atténue les ondes, d'autant plus que la fréquence est haute. STORM applique une atténuation aller-retour de :

atténuation (dB) = 2 × 10⁻⁴ × f² (GHz) × intensité (mm/h) × distance (km)

calculée avec la pluie du milieu du trajet. La neige n'atténue pas.

| Radar | Pluie de 5 mm/h sur 50 km | Effet sur la portée |
|---|---|---|
| Bande S (3 GHz) | 0,45 dB | −3 % |
| Bande X (10 GHz) | 5 dB | −25 % |
| Bande Ka (35 GHz) | 61 dB | aveugle |

Une perte de L dB réduit la portée dans le rapport 10^(−L/40) : 6 dB coûtent environ 30 % de portée, 12 dB environ la moitié.

:::fiche Fouillis et atténuation
**Déclenchement** : permanent, à chaque balayage.
**Ce que fait l'unité** : la perte s'ajoute au calcul du rapport signal sur bruit.
**Valeurs** : 1,5 dB par degré d'état de la mer (hypothèse STORM) ; 10 dB de fouillis de sol (hypothèse STORM) ; atténuation par la pluie selon la formule ci-dessus (estimation) ; fréquence du radar : donnée de la base, sinon bande X pour un radar aéroporté de conduite de tir, bande S pour les autres.
**Réglage** : aucun.
**IA** : identique.
**Journal** : aucun.
**Limites** : pas de conduit d'évaporation ni de super-réfraction au-dessus de la mer ; le fouillis ne dépend pas de l'angle d'incidence ni de la résolution du radar ; pas d'écho de pluie (seulement l'atténuation).
:::

### 5.1.7 Le creux Doppler

Les radars à **traitement Doppler** (radars de conduite de tir et multimodes aéroportés, radars de guet aérien avancé) éliminent le fouillis en ne gardant que les échos qui ont une vitesse radiale. Ils ne subissent ni fouillis de mer ni fouillis de sol, mais ont un **creux** : quand ils regardent vers le bas, ils perdent les cibles dont la vitesse radiale est trop faible.

| Situation | Règle |
|---|---|
| Radar Doppler à plus de 300 m au-dessus d'un aéronef | l'aéronef est invisible si sa vitesse radiale est inférieure à **25 m/s** (≈ 49 kt) |
| Radar Doppler contre un navire | pas de creux : mode de recherche maritime, fouillis de mer et 3 dB de perte |
| Radar Doppler avec mode « cibles mobiles au sol », contre un véhicule | invisible sous **2 m/s** de vitesse radiale (allure d'un piéton) |
| Radar Doppler regardant à l'horizontale ou vers le haut | pas de creux contre un aéronef |

La vitesse radiale est la composante de la vitesse de la cible le long de la ligne de visée. Un avion qui vole perpendiculairement au faisceau (« mise en faisceau », 2.5.5) l'annule, un hélicoptère en vol stationnaire aussi.

**Cartographie à synthèse d'ouverture.** Un radar qui dispose d'un mode de cartographie publié fait une image du sol **toutes les 60 s**, devant l'avion (dans un secteur de ±60° autour de son cap) et jusqu'à 50 km. Les véhicules à l'arrêt qui s'y trouvent sont détectés avec une perte de 10 dB. Hors de ces images, ils restent dans le creux.

:::attention
Contre les navires, un radar Doppler aéroporté passe en **mode de recherche maritime** : pas de creux, mais le fouillis de mer d'un radar sans Doppler et 3 dB de perte. Un chasseur ou un avion de guet aérien avancé voit donc les navires, un peu moins bien qu'un radar maritime de patrouille.
:::

:::fiche Creux Doppler
**Déclenchement** : à chaque balayage d'un radar à traitement Doppler, contre une cible de surface, terrestre, ou aérienne quand le radar est à plus de 300 m au-dessus d'elle.
**Ce que fait l'unité** : si la vitesse radiale de la cible est sous le seuil, la probabilité de détection est nulle pour ce balayage (sauf image de cartographie contre un véhicule).
**Valeurs** : 25 m/s (hypothèse STORM) ; 2 m/s pour le mode « cibles mobiles au sol » (estimation) ; marge de hauteur 300 m (hypothèse STORM) ; cartographie : une image par 60 s, secteur ±60°, 50 km, perte 10 dB (hypothèses STORM).
**Réglage** : par l'altitude relative de votre chasseur (rester au-dessus de l'ennemi expose au creux, rester au niveau ou en dessous l'évite).
**IA** : identique ; les équipages de l'IA pratiquent la mise en faisceau comme les vôtres (2.5.5).
**Journal** : aucun.
**Limites** : le seuil ne dépend pas de la vitesse du porteur ni de l'angle de site ; pas de mode radar sélectionnable (un radar multimode ne bascule pas en mode recherche maritime).
:::

### 5.1.8 Détection des munitions et identification

**Munitions en vol.** Chaque radar allumé qui voit les aéronefs voit aussi les munitions ennemies en vol au-dessus de la mer ou du sol, dans sa portée et sous son horizon, avec la SER de la munition (donnée de la base, sinon 0,1 m²). Une munition vue dans les 3 dernières secondes est une **menace connue** du camp : c'est sur elle que réagissent les défenses et les réflexes d'esquive. Un missile rasant reste longtemps sous l'horizon ; il n'apparaît qu'au dernier moment.

**Identification non coopérative (NCTR).** Un radar dont la base publie un mode d'identification non coopérative **identifie le type** d'un aéronef (et non seulement son milieu) quand deux conditions sont réunies : il le voit à moins de 30° de son nez (les entrées d'air sont visibles) et à moins de la moitié de sa portée de détection contre lui.

**IFF.** Tous les porteurs de radar sont réputés interroger les aéronefs qu'ils suivent. STORM ne simule ni trafic civil ni neutres : un contact aérien **confirmé**, dont la position est connue et qui a été vu par un radar dans les 10 dernières secondes, est déclaré **hostile** s'il ne répond pas. L'infobulle affiche « hostile (IFF sans réponse) ». Cela suffit pour tirer en règles d'engagement restreintes, sans connaître le type.

:::fiche Identification par le radar
**Déclenchement** : à chaque détection radar d'un aéronef.
**Ce que fait l'unité** : NCTR : si les deux conditions sont réunies, le contact passe « identifié ». IFF : le contact est jugé hostile à chaque instant tant que sa position radar a moins de 10 s.
**Valeurs** : demi-angle 30° autour du nez (au-delà, la modulation des réacteurs disparaît : thèse d'A. French, UCL, 2010), moitié de la portée de détection (hypothèse STORM) ; fraîcheur de l'IFF 10 s, un tour du radar de veille le plus lent de la base (hypothèse STORM).
**Réglage** : aucun.
**IA** : identique.
**Journal** : aucun ; l'infobulle et la colonne Classe changent.
**Limites** : tous les radars ont un interrogateur de même portée ; pas de mode IFF falsifié ni de panne de transpondeur ; le NCTR ne tient pas compte de l'altitude ni du type d'entrée d'air.
:::

### 5.1.9 Le brouillage

Un **brouilleur de bruit** allumé noie l'écho dans le bruit. Le moteur remplace le rapport signal sur bruit par un rapport signal sur (bruit + brouillage) :

J/S = PAR × G × 4π × R⁴ / (P_t × G_t × σ × R_j² × G_p)

où PAR est la puissance apparente rayonnée du brouilleur dans la bande du récepteur (1 MHz), R la distance de la cible, R_j celle du brouilleur, P_t et G_t la puissance crête et le gain du radar, σ la SER de la cible et G_p le gain de traitement du radar (compression d'impulsion, intégration : 30 dB) que le bruit ne partage pas.

- **Autoprotection** : le brouilleur est sur la cible ; il entre par le lobe principal.
- **Brouillage d'escorte** : le brouilleur est sur une autre unité ; il entre par le lobe principal s'il est à moins de 2° de la cible vue du radar, sinon par les lobes secondaires (−30 dB). Il doit être au-dessus de l'horizon du radar.

**Portée de brûlage.** Comme le brouillage décroît en 1/R² et l'écho en 1/R⁴, le radar finit par « brûler » le brouillage en se rapprochant. Exemple : un radar de 100 kW et 33 dBi contre une cible de 5 m² protégée par un brouilleur de 100 W, 10 dB de gain, réparti sur 100 MHz (10 W dans la bande du radar) : la portée à 50 % tombe à environ **20 km**, quelle que soit la portée nominale du radar.

Le détail des règles de brouillage (allumage, brouillage des communications, effets sur les missiles) est au chapitre 8.2.

### 5.1.10 Limites

- Pas de résolution en distance ni en angle : les cibles proches se confondent (5.4).
- Pas de modes radar sélectionnables ; pas de basse probabilité d'interception pour les radars.
- Pas de multitrajets, de conduits atmosphériques ni de diffraction.
- Pas de fausses pistes ni de leurres électroniques (déception) : seul le brouillage de bruit est simulé.
- L'armement emporté ne change pas la SER d'un avion.
