## 3.0 Domaines naval et sous-marin : vue d'ensemble

Ce chapitre décrit ce que font les navires de surface, les sous-marins, les drones sous-marins et les hélicoptères de lutte anti-sous-marine de STORM, pourquoi ils le font, ce que vous pouvez régler et ce que l'IA en fait. Il suit l'ordre dans lequel un commandant naval rencontre les problèmes : faire avancer ses bâtiments (3.1), les garder à flot (3.2), entendre et ne pas être entendu (3.3), conduire un sous-marin (3.4), mouiller et déminer (3.5), ravitailler et escorter (3.6), enfin comprendre ce que l'IA décide en mer (3.7).

### 3.0.1 Principes communs

**Une seule physique pour tous.** Vos unités et celles de l'IA obéissent aux mêmes règles. Un sous-marin de l'IA ne voit pas mieux sous la couche que le vôtre ; une mine de l'IA ne choisit pas sa victime mieux que la vôtre. Les comportements automatiques des équipages (esquive d'une torpille, choix d'immersion d'un sous-marin, chasse aux mines d'un chasseur ralenti) s'appliquent aux deux camps, sauf si vous les coupez.

**Unités physiques.** Le moteur calcule en mètres, secondes, kilogrammes et décibels. L'interface convertit à l'affichage : nœuds (kt), milles nautiques, tonnes. Les valeurs citées dans ce chapitre suivent l'usage marin (nœuds, milles) quand c'est plus parlant.

**Trois origines pour chaque chiffre.** Dans ce manuel :
- une **donnée de la base** vient de la base de matériels de STORM, reconstruite à partir de sources ouvertes (vitesse maximale, distance franchissable publiée, immersion opérationnelle, charge d'une mine, niveau d'émission d'un sonar…) ;
- une **estimation** est une grandeur non publiée que STORM calcule à partir d'un modèle physique et de données de la base (bruit rayonné d'un sous-marin, énergie d'une batterie, perte de propagation acoustique) ;
- une **hypothèse STORM** est un réglage choisi pour que le comportement soit plausible faute de source (seuil de batterie qui déclenche le schnorchel, durée de neutralisation d'une mine, coefficients d'incendie). Les hypothèses STORM sont signalées comme telles ; elles peuvent évoluer.

**Le temps.** La simulation avance par pas de 10 ms ; les navires et sous-marins sont déplacés une fois par seconde, les opérations navales (mines, ravitaillement, sonar trempé) sont traitées une fois par seconde, les avaries une fois par seconde, le choix d'immersion des sous-marins toutes les 10 secondes, les décisions navales de l'IA une fois par minute.

### 3.0.2 Le théâtre maritime

STORM connaît la mer réelle là où il dispose de données océaniques : une climatologie mensuelle des profils de célérité du son, de température et de salinité, moyennée sur dix ans de réanalyses, sur une grille d'environ 5 km et 25 niveaux. Ces données couvrent la Baltique et la mer Noire. Elles servent à trois choses :

1. la **propagation acoustique** des sonars (chapitre 3.3) ;
2. la **profondeur du fond**, qui limite l'immersion des sous-marins (3.4) et décide où une mine peut être mouillée (3.5) ;
3. la **couche** (profondeur où la célérité du son est maximale près de la surface), sous laquelle un sous-marin peut se cacher des sonars de coque.

Sans données océaniques (théâtre non couvert, paquet géographique absent), STORM utilise une mer fictive de 100 m de fond à célérité constante. Dans ce cas, ce fond fictif ne limite pas les sous-marins, et l'absence de couche réelle est signalée dans le journal des décisions.

Vous pouvez consulter la mer sous n'importe quel point : clic droit sur la carte, puis **« Eau ou terrain ici »**. La fenêtre affiche le profil de célérité du mois en cours (« Célérité du son — {mois} »), la vitesse du son et la température en surface et la profondeur du fond (« surface {0} m/s · {1} °C · fond {2} m »), le minimum de célérité (« minimum {0} m/s à {1} m ») et la thermocline si elle est marquée (« thermocline vers {0} m ({1} °C/m) »), sinon « pas de thermocline marquée ».

:::attention
La « thermocline » de cette fenêtre est l'endroit où la température baisse le plus vite. Les sous-marins, eux, raisonnent sur la **profondeur de couche** : la profondeur où la célérité du son atteint son maximum près de la surface. Les deux sont souvent proches en été, mais pas toujours. Le journal des décisions écrit « thermocline » pour désigner cette profondeur de couche.
:::

### 3.0.3 L'état de la mer

L'état de la mer est calculé à partir du vent à 10 m de la météo du scénario, à l'endroit de chaque unité. La hauteur significative des vagues est la plus petite de deux valeurs : la mer pleinement levée (formule de Pierson–Moskowitz) et la mer limitée par le fetch (formule JONSWAP). Le fetch est la longueur de mer sur laquelle le vent souffle pour lever les vagues : plus il est long, plus la mer grossit pour un même vent. STORM en retient un par bassin : 250 km en Baltique, 400 km en mer Noire, 2 000 km en haute mer (hypothèses STORM pour les deux derniers). Elle est convertie en échelle de Douglas (0 à 9) avec les bornes classiques : 0,1 m, 0,5 m, 1,25 m, 2,5 m, 4 m, 6 m, 9 m, 14 m.

| Vent à 10 m | Hauteur significative | État de la mer (Douglas) |
|---|---|---|
| 0 m/s | 0 m | 0 |
| 7 m/s (force 4) | ≈ 0,9 m | ≈ 3 |
| 19 m/s (force 8) | ≈ 4,8 m | entre 5 et 6 |

L'état de la mer agit sur :
- la **vitesse** des coques courtes en surface (3.1) ;
- le **bruit ambiant** et les pertes en surface des sonars (3.3) ;
- les **appontages et décollages** depuis un pont d'envol (3.6).

### 3.0.4 Ce que vous voyez et où

| Où | Ce qui concerne la mer |
|---|---|
| **Fiche d'unité** | vitesse, cap, immersion actuelle et ordonnée, carburant et batterie, cargaison de carburant d'un pétrolier, état du sonar trempé, mines restant à mouiller, état des compartiments, réglage d'immersion automatique d'un sous-marin |
| **Fenêtre Doctrine et ROE** | émissions (dont le sonar actif), immersion automatique des sous-marins du camp |
| **Menu radial sur la carte** (clic droit) | « Mouiller des mines ici », « Tremper le sonar ici », « Ravitailler {0} bâtiment(s) à couple », immersions rapides (surface, périscope, 100 m, 200 m) |
| **Journal des engagements** | mines mouillées, explosées, neutralisées, détectées ; avaries ; naufrages ; ravitaillements |
| **Décisions de l'IA** | choix d'immersion des sous-marins et missions navales de l'IA (visible en mode Ares et au débriefing) |
| **Carte** | vos mines et les mines ennemies connues (légende « Mines »), zones de mouillage en cours (« mouillage de mines ») |

### 3.0.5 Ce que ce chapitre ne couvre pas

Les armes elles-mêmes (missiles antinavires, torpilles, leurres), le tir et l'engagement automatique, les règles d'engagement et la conduite des aéronefs embarqués sont traités dans d'autres chapitres de ce volume. On n'y revient ici que lorsqu'ils touchent directement le comportement naval : point d'impact d'une arme sur la coque, esquive d'une torpille, opérations d'un pont d'envol vues du navire.

### 3.0.6 Limites générales du domaine naval

- Les navires de surface ne s'échouent pas : aucune collision avec la côte ni avec le fond n'est modélisée pour eux. C'est à vous de tracer des routes en eau libre.
- Il n'existe pas de ravitaillement au port : un navire ne refait le plein qu'auprès d'un pétrolier à la mer.
- Le fetch et le bruit de trafic maritime dépendent de trois bassins délimités grossièrement (Baltique 53–66° N, 9–31° E ; mer Noire 40,5–47,5° N, 27–42° E ; haute mer ailleurs). Une mer fermée hors de ces deux cadres (Méditerranée, mer du Nord) est traitée comme la haute mer.
- La profondeur du fond utilisée par le moteur (limite des sous-marins, choix des emplacements de mines) est celle du profil au centre d'une maille d'environ 25 km (0,25°), plus grossière que la grille de la fenêtre « Eau ou terrain ici ». Les deux valeurs de fond peuvent donc différer.
