# Capteurs et image tactique

## 5.0 Vue d'ensemble

Ce chapitre décrit comment les unités de STORM voient, entendent et interceptent l'ennemi, et comment ces observations deviennent l'**image tactique** de votre camp : la liste des contacts que vous voyez sur la carte et dans la fenêtre Contacts, et sur laquelle vos unités et celles de l'IA décident de tirer.

Il suit le chemin d'une information : le capteur qui détecte (radar en 5.1, détection passive des émissions en 5.2, optique et infrarouge en 5.3), la fusion des détections en contacts (5.4), puis la façon dont vous contrôlez ce que vos propres unités rayonnent (5.5). Le sonar, qui obéit à une physique à part, est traité au chapitre 3.3. Le transport des détections d'une unité à l'image de son camp, à travers les réseaux et avec leurs délais, est traité au chapitre 8.

### 5.0.1 Principes communs

**Le camp ne connaît que ce qu'il mesure.** STORM ne donne jamais à un camp la position vraie d'une unité ennemie. Chaque détection est une **mesure bruitée** : une position entachée d'erreur (radar, optique, sonar actif) ou une simple direction (détecteur de radar, sonar passif). L'image du camp est reconstruite à partir de ces mesures seules ; l'association d'une mesure à un contact ne sait pas de quel objet elle vient. Deux avions en formation serrée peuvent ne faire qu'un contact, un contact peut passer d'un objet à un autre.

**La même physique pour les deux camps.** L'IA lit la même image tactique que vous, avec les mêmes contacts confirmés et les mêmes erreurs. Elle ne voit pas à travers le brouillard de guerre (voir 5.4.7).

**Un tirage par balayage.** Chaque capteur balaie à sa propre cadence (donnée de la base : période de rotation d'un radar, par exemple ; 1 s au minimum). À chaque balayage, le moteur calcule pour chaque cible à portée une **probabilité de détection** à partir de la physique du capteur, puis tire au sort. Les balayages des différents capteurs sont étalés dans le temps : deux radars de même période ne balaient pas à la même seconde.

**Unités physiques.** Distances en mètres, puissances en watts et en décibels, surfaces équivalentes radar en mètres carrés. L'interface convertit selon vos options.

### 5.0.2 Ce qu'un capteur peut voir

Avant toute physique, quatre filtres s'appliquent dans cet ordre :

1. **le milieu de la cible** : chaque capteur ne voit que certains milieux (air, surface, terre ; sous-marin pour le sonar seul). Un radar de veille aérienne ne voit pas les chars ; une nacelle de désignation ne regarde que vers le sol ;
2. **la portée maximale** du capteur (donnée de la base) : au-delà, rien, quelle que soit la cible ;
3. **l'horizon** : sauf pour le sonar, la cible doit être au-dessus de l'horizon radioélectrique ou optique (5.1.4) ;
4. **le masque du relief** : le relief et ce qui le couvre (forêts, bâtiments) peuvent cacher la cible. Ce test, coûteux, n'est fait que pour une détection que le tirage aurait accordée.

Ne sont jamais détectés comme unités :
- un **sous-marin à plus de 2 m d'immersion** par un autre capteur que le sonar ;
- un **avion posé sur sa base** : il fait partie de la base et n'est pas une cible aérienne.

Un sous-marin plus profond que 20 m ne se sert plus que de ses sonars et de son détecteur de radar (3.3.7). Un avion au sol ne détecte rien.

### 5.0.3 Les grandeurs et leur origine

Comme dans les chapitres précédents, chaque chiffre cité a l'une de trois origines :

- **donnée de la base** : une valeur publiée propre à un matériel (portée d'un radar contre une cible donnée, puissance crête, période de rotation, précision d'un détecteur de radar, surface équivalente radar d'un avion…) ;
- **estimation** : une grandeur non publiée que STORM calcule par un modèle à partir de données publiées (portée de détection visuelle d'un objet d'après sa hauteur, signature infrarouge d'un avion d'après sa poussée, gain d'antenne d'après son diamètre) ;
- **hypothèse STORM** : une règle commune choisie faute de source (largeur du creux Doppler, pertes de fouillis, seuils de fusion des contacts).

Quand la base ne publie pas une caractéristique d'un capteur, STORM emploie un **gabarit par type** (radar de conduite de tir aéroporté, radar de veille navale…) ; ces gabarits sont des estimations, signalées comme telles dans les sous-chapitres.

### 5.0.4 Comment lire les fiches

Les fiches de ce chapitre suivent le format du volume : déclenchement, ce que fait l'unité, valeurs, réglage, IA, journal, limites. Beaucoup de comportements de capteurs sont **permanents** et n'écrivent aucune ligne de journal : leur effet se lit dans la fenêtre **Contacts**, dans l'infobulle d'un contact sur la carte et sur la **fiche d'unité** (ligne des capteurs, ligne « Émissions »).

### 5.0.5 Où lire l'image tactique

| Où | Ce que vous y trouvez |
|---|---|
| **Carte** | les contacts confirmés de votre camp, leur zone d'incertitude (légende « Zone d'incertitude d'un contact ») et, pour un contact sans position, son relèvement (« Relèvement passif (direction seule) ») |
| **Infobulle d'un contact** | « Contact C{n} », le niveau (« détecté », « classé », « identifié ») et le type ou le milieu, « hostile (IFF sans réponse) » le cas échéant, l'erreur, la vitesse et le cap, les capteurs qui l'ont vu au dernier balayage, « vu il y a … » |
| **Fenêtre Contacts** | tableau triable : N°, Type, Classe, Vitesse · cap, Erreur, Capteurs, Âge (« actif » si vu il y a moins de 5 s) |
| **Fiche d'unité** | les capteurs de l'unité (allumés, éteints, en émission), la ligne « Émissions » et ses quatre boutons, la consigne héritée (« consigne : {posture} ({niveau}) ») |
| **Options › Affichage › Portées affichées** | cercles de portée des armes, des capteurs ou des deux |

### 5.0.6 Ce que ce chapitre ne couvre pas

- **Le sonar** et l'acoustique sous-marine : chapitre 3.3.
- **Le transport des détections** par les réseaux (délais, unités isolées, silence radio) : chapitre 8.
- **Les leurres** (paillettes, leurres infrarouges, leurres remorqués) et le guidage des missiles : chapitre 2.5.
- **Le renseignement spatial** (prises de vue, écoute électronique par satellite) : ses produits arrivent dans leur propre fenêtre et n'entrent pas dans l'image tactique.
- **La guerre électronique offensive** (brouillage) : chapitre 8.2, avec ses effets sur le radar résumés en 5.1.9.
