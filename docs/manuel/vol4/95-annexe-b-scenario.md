# Annexe B. Un scénario complet commenté : « Raid sur Sébastopol »

Cette annexe reprend en entier un scénario intégré à STORM, « Raid sur Sébastopol », avec des commentaires qui expliquent ses choix. Il montre, en un peu plus de trois cents lignes, la plupart des tables d'un scénario : en-tête, fin, espace, météo, bases, itinéraires, IA et renseignement initial, objectifs des deux camps, unités des quatre milieux, batterie, cible planifiée, missions différées et escorte.

**La situation.** Nuit de mars 2027, mer calme. L'Ukraine (bleu, le joueur) lance un raid sur le groupe naval russe mouillé devant Sébastopol : dix drones de surface Magura V5 en trois groupes, partis de l'ouest et du sud pour arriver ensemble ; deux Bayraktar TB2 qui tournent au large ; une batterie de missiles côtiers Neptune sur la presqu'île de Kinbourn ; à T+30, deux Su-24M qui tirent des Storm Shadow sur le poste de commandement de la flotte, escortés par deux MiG-29. La Russie (rouge, IA) défend avec une frégate, un patrouilleur, deux navires de débarquement, une batterie S-400, un Pantsir, un Bastion, des Su-30SM, des Ka-52 et des hélicoptères de lutte contre les drones de surface.

Pour l'étudier dans l'éditeur, ouvrez-en une copie : à l'accueil, choisissez « Raid sur Sébastopol » puis Modifier une copie. Les commentaires ci-dessous ne figurent pas tous dans le fichier livré.

## B.1 Le fichier

```toml
[scenario]
name = "Raid sur Sébastopol"
description = "Mars 2027, de nuit : drones de surface Magura, Neptune et TB2 ukrainiens contre la flotte russe de Sébastopol (IA)"
start = "2027-03-10T00:30:00Z"
seed = 20270310

# Fin : trois heures de nuit. Aucune autre condition : le raid se juge à l'aube.
[end]
hours = 3

# Espace : seuls les terminaux Starlink bleus fonctionnent (liaison des Magura), et ils sont brouillables.
[space]
starlink = true

# Météo : nuit claire de mars, mer calme, vent faible de nord-est.
[weather]
wind_from = 40
wind_kt = 6
cloud_cover = 0.3
cloud_base_m = 3500
cloud_top_m = 4500
visibility_km = 15
temperature_c = 6

# Bases russes de Crimée (Saky, Katcha, Belbek) et base ukrainienne de Koulbakino.
[[base]]
name = "Saky"
lat = 45.093
lon = 33.596
elevation_m = 11
[[base]]
name = "Katcha"
lat = 44.785
lon = 33.555
elevation_m = 30
[[base]]
name = "Koulbakino"
lat = 46.935
lon = 32.100
elevation_m = 50
[[base]]
name = "Belbek"
lat = 44.688
lon = 33.576
elevation_m = 100

# Itinéraires : orbites des TB2, patrouilles des hélicoptères, patrouille de chasse russe.
[[route]]
name = "Orbite TB2 sud"
points = [[44.50, 32.75], [44.80, 32.75]]
[[route]]
name = "Orbite TB2 nord"
points = [[44.80, 32.95], [44.80, 33.10]]
[[route]]
name = "Patrouille Ka-29"
points = [[44.70, 33.00], [44.62, 33.28]]
[[route]]
name = "Patrouille Ka-27"
points = [[44.66, 33.05], [44.58, 32.90]]
[[route]]
name = "CAP Crimée"
points = [[45.25, 32.80], [44.85, 32.70]]

# La flotte est confiée à une IA russe prudente : elle garde les règles d'engagement du scénario.
[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"
# Ce que la flotte attend avant le premier contact : des drones de surface venus de l'ouest.
[[ai.intel]]
lat = 44.60
lon = 32.40
domain = "surface"
count = 4
error_km = 30

# Objectifs bleus : couler les navires de débarquement (valeur 10), frapper l'escorte et le PC (5 chacun).
[[objective]]
side = "blue"
name = "Couler les navires de débarquement"
kind = "detruire"
zone = { lat = 44.63, lon = 33.30, radius_km = 25 }
platforms = ["dbs:surface:ropucha"]
value = 10
[[objective]]
side = "blue"
name = "Frapper l'escorte"
kind = "detruire"
zone = { lat = 44.63, lon = 33.20, radius_km = 30 }
platforms = ["dbs:surface:admiral-grigorovich", "dbs:surface:project-22160"]
value = 5
[[objective]]
side = "blue"
name = "Frapper le poste de commandement"
kind = "detruire"
zone = { lat = 44.616, lon = 33.525, radius_km = 5 }
platforms = ["dbs:facility:command-bunker"]
value = 5
# Objectifs rouges : protéger les deux Ropoucha (10), interdire le ciel de Sébastopol (3).
[[objective]]
side = "red"
name = "Protéger les navires de débarquement"
kind = "proteger"
units = ["Ropoucha 1", "Ropoucha 2"]
value = 10
[[objective]]
side = "red"
name = "Interdire le ciel de Sébastopol"
kind = "interdire"
zone = { lat = 44.65, lon = 33.45, radius_km = 40 }
domains = ["air"]
value = 3

# --- Rouge (IA) : la flotte au mouillage et la défense de Sébastopol ---------------------------
[[unit]]
name = "Admiral Essen"
platform = "dbs:surface:admiral-grigorovich"
side = "red"
lat = 44.660
lon = 33.200
goto = [44.66, 33.21]
speed_kt = 4
roe = "libres"
[[unit]]
name = "Sergueï Kotov"
platform = "dbs:surface:project-22160"
side = "red"
lat = 44.600
lon = 32.950
goto = [44.60, 32.96]
speed_kt = 4
roe = "libres"
[[unit]]
name = "Ropoucha"
platform = "dbs:surface:ropucha"
side = "red"
count = 2
lat = 44.630
lon = 33.300
goto = [44.63, 33.31]
speed_kt = 3
roe = "libres"
[[unit]]
name = "Triumf"
platform = "dbs:ground:s-400-tel"
side = "red"
lat = 44.660
lon = 33.560
roe = "libres"
[[unit]]
name = "Grave Stone"
platform = "dbs:ground:92n6e"
side = "red"
lat = 44.665
lon = 33.570
emcon = "radars"
# La batterie S-400 relie le radar Grave Stone au lanceur.
[[battery]]
name = "Batterie S-400"
members = ["Grave Stone", "Triumf"]
[[unit]]
name = "Pantsir"
platform = "dbs:ground:pantsir-s1"
side = "red"
lat = 44.610
lon = 33.480
roe = "libres"
emcon = "radars"
[[unit]]
name = "Bastion"
platform = "dbs:ground:k-340p"
side = "red"
lat = 44.720
lon = 33.600
roe = "libres"
[[unit]]
name = "PC de la flotte"
platform = "dbs:facility:command-bunker"
side = "red"
lat = 44.616
lon = 33.525
[[unit]]
name = "Helix"
platform = "dbs:aircraft:ka-29"
side = "red"
count = 2
base = "Katcha"
patrol = "Patrouille Ka-29"
alt_m = 150
roe = "libres"
[[unit]]
name = "Helix ASM"
platform = "dbs:aircraft:ka-27pl"
side = "red"
base = "Katcha"
patrol = "Patrouille Ka-27"
alt_m = 300
roe = "libres"
[[unit]]
name = "Flanker"
platform = "dbs:aircraft:su-30sm"
side = "red"
count = 2
base = "Saky"
patrol = "CAP Crimée"
alt_m = 7000
roe = "libres"
[[unit]]
name = "Alligator"
platform = "dbs:aircraft:ka-52"
side = "red"
count = 2
base = "Belbek"
alt_m = 150

# --- Bleu (joueur) : drones de surface, drones aériens, missiles côtiers, frappe aérienne -------
[[unit]]
name = "Magura sud"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 3
lat = 44.560
lon = 32.450
goto = [44.60, 32.96]
speed_kt = 22
roe = "libres"
[[unit]]
name = "Magura nord"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 3
lat = 44.700
lon = 32.500
goto = [44.68, 33.15]
speed_kt = 35
roe = "libres"
# Le groupe est part 20 minutes plus tard pour arriver avec les deux autres.
[[unit]]
name = "Magura est"
platform = "dbs:surface:magura-v5"
side = "blue"
count = 4
lat = 44.300
lon = 33.300
goto = [44.63, 33.31]
speed_kt = 30
delay_min = 20
roe = "libres"
[[unit]]
name = "Bayraktar sud"
platform = "dbs:aircraft:bayraktar-tb2"
side = "blue"
lat = 44.600
lon = 32.700
patrol = "Orbite TB2 sud"
alt_m = 3000
roe = "hold"
[[unit]]
name = "Bayraktar nord"
platform = "dbs:aircraft:bayraktar-tb2"
side = "blue"
lat = 44.800
lon = 32.000
patrol = "Orbite TB2 nord"
alt_m = 3000
roe = "hold"
[[unit]]
name = "Neptune"
platform = "dbs:ground:uspu-360"
side = "blue"
count = 2
lat = 46.530
lon = 31.580
roe = "libres"
[[unit]]
name = "Fencer"
platform = "dbs:aircraft:su-24m"
side = "blue"
count = 2
base = "Koulbakino"
alt_m = 300
stores = [{ weapon = "dbs:munition:storm-shadow", count = 2 }]
[[unit]]
name = "Fulcrum"
platform = "dbs:aircraft:mig-29"
side = "blue"
count = 2
base = "Koulbakino"
alt_m = 3000

# Cible planifiée : le poste de commandement, localisé par le renseignement avant le raid.
[[planned_target]]
side = "blue"
units = ["PC de la flotte"]

# À T+30, deux Su-24M tirent des Storm Shadow sur le PC, escortés par deux MiG-29.
[[mission]]
side = "blue"
name = "Frappe PC"
kind = "frappe"
domains = ["terre"]
zone = { lat = 44.616, lon = 33.525, radius_km = 10 }
units = ["Fencer 1", "Fencer 2"]
alt = 300
delay_min = 30
[[mission]]
side = "blue"
name = "Escorte frappe"
kind = "escorte"
lead = "Frappe PC"
units = ["Fulcrum 1", "Fulcrum 2"]
delay_min = 30
```

## B.2 Lecture commentée

### B.2.1 En-tête, fin, espace, météo

L'en-tête prend la date comme graine (`seed = 20270310`), habitude des scénarios intégrés : elle se retrouve facilement. La description tient en une ligne et annonce l'adversaire (« (IA) »).

La fin est une simple durée, `hours = 3` : un raid nocturne se juge à l'aube. Aucune fin sur objectifs, car le camp rouge a un objectif « interdire » qui ne se tranche qu'à la fin (10.4) ; aucune fin sur pertes, qui arrêterait la simulation au premier navire coulé si le seuil était bas.

La section `[space]` ne contient que `starlink = true` : avec l'espace actif, seuls les terminaux Starlink bleus fonctionnent, ce qui donne leur liaison aux Magura et les expose au brouillage. Sans l'espace (option du joueur), tous les terminaux fonctionnent : le scénario reste utilisable.

La météo est une nuit claire de mars : vent faible du nord-est, nébulosité 0,3, visibilité 15 km. La date et l'heure (00:30 UTC, soit 03:30 à l'heure de Moscou, en vigueur à Sébastopol) donnent la nuit : les caméras thermiques et les systèmes de vision nocturne décident de la détection des drones.

### B.2.2 Bases et itinéraires

Quatre bases : trois russes en Crimée, qui servent de bases de rattachement aux hélicoptères et aux chasseurs, et Koulbakino pour les Su-24M et MiG-29 ukrainiens. Aucune n'a de stock : la partie dure trois heures, personne ne réarme. Aucune n'a de gabarit d'installations : le raid ne vise pas les bases.

Les itinéraires font des hippodromes de deux points : orbites des TB2 au large, patrouilles des hélicoptères devant la rade, patrouille de chasse des Su-30SM au nord-ouest.

### B.2.3 L'IA et son renseignement

Le camp rouge est confié à une IA de doctrine russe, **prudente** et **vétérane**. Prudente, elle garde les règles d'engagement du scénario au lieu de passer en armes libres ; ici, les unités rouges ont déjà `roe = "libres"`, une à une. Le renseignement initial lui annonce quatre drones de surface venus de l'ouest, à 30 km près : elle orientera sa vigilance vers l'ouest, alors que le troisième groupe de Magura viendra du sud.

### B.2.4 Les objectifs

Le camp bleu a trois objectifs « détruire », chacun limité à des plateformes précises par `platforms` : les navires de débarquement (valeur 10), l'escorte (5), le poste de commandement (5). Le camp rouge a un objectif « protéger » des deux Ropoucha (10) et un objectif « interdire » du ciel de Sébastopol (3).

Les valeurs se répondent : 20 au bleu, 13 au rouge, et les deux objectifs principaux (10 contre 10) portent sur les mêmes navires. Le total des valeurs vaut 33 : un écart de moins de 3,3 points donne un nul, un écart d'au moins 16,5 points une victoire décisive (10.5). Deux issues extrêmes :

- le bleu coule les deux Ropoucha mais manque l'escorte et le PC, le ciel reste interdit : bleu 10 − 5 − 5 = 0, rouge −10 + 3 = −7 ; le bleu l'emporte de 7 points, sans victoire décisive ;
- le bleu ne coule rien : bleu −20, rouge 10 + 3 = 13 ; le rouge l'emporte de 33 points, victoire décisive.

Pour une victoire décisive, le bleu doit donc couler les navires de débarquement et au moins l'un des deux autres objectifs.

### B.2.5 Les forces rouges

Les navires sont **au mouillage** : chaque navire a une destination à 0,01° de sa position et une vitesse de 3 à 4 kt, ce qui les garde en place, prêts à manœuvrer. La batterie S-400 relie le radar Grave Stone (émissions « radars ») au lanceur Triumf : le lanceur tire par les canaux de conduite de tir de la batterie (5.7). Le Pantsir allume ses radars dès le départ ; le Bastion attend.

Le poste de commandement de la flotte est une installation (`dbs:facility:command-bunker`) : il ne bouge pas. Il n'est pas désigné comme poste de commandement du camp (pas de `[[command]]`) : sa destruction compte pour l'objectif bleu, sans couper les ordres rouges.

Les hélicoptères partent de Katcha sur leurs patrouilles, à 150 et 300 m : les deux Ka-29 et le Ka-27PL patrouillent devant la rade contre les drones de surface, les Ka-29 au canon. Les Su-30SM patrouillent au nord-ouest. Les deux Ka-52 de Belbek n'ont **aucun ordre** : ils sont libres pour l'IA, qui les emploiera selon ce qu'elle voit.

### B.2.6 Les forces bleues

Les dix Magura forment trois groupes (`count = 3`, `3` et `4`), lancés vers trois points de la rade à des vitesses différentes (22, 35 et 30 kt) pour arriver ensemble ; le groupe est part 20 minutes plus tard (`delay_min = 20`) parce qu'il est plus près. Ce réglage à la main, vitesse et délai, remplace pour des navires l'heure sur l'objectif des missions aériennes.

Les deux TB2 commencent **en vol** sur leur orbite (`lat`, `lon` et `patrol`, sans base) : ils n'ont pas besoin de décoller et ne rentreront pas ; l'éditeur le signale (« aéronef sans base »), à dessein. Leurs règles d'engagement sont tenues (`roe = "hold"`) : ils observent et relaient leur image, ils ne tirent pas.

Les Neptune (`dbs:ground:uspu-360`) attendent sur la presqu'île de Kinbourn, en armes libres : ils tireront sur les navires que l'image tactique bleue leur montrera, grâce aux TB2.

Les Su-24M emportent deux Storm Shadow chacun (`stores`), à la place de leur dotation par défaut. Ils volent bas (`alt_m = 300`) ; les MiG-29 d'escorte à 3 000 m.

### B.2.7 Cible planifiée et missions

Le poste de commandement de la flotte est une **cible planifiée** du camp bleu : il est connu dès la première seconde comme contact identifié, ce qui permet à la frappe de le viser sans le détecter.

La mission « Frappe PC » (frappe, milieu `terre`, zone de 10 km sur le poste, altitude 300 m) est donnée aux deux Su-24M au bout de 30 minutes (`delay_min = 30`) : ils attendent au sol à Koulbakino jusque-là. La mission « Escorte frappe » cite la frappe par `lead`, écrite juste au-dessus, et part au même moment.

## B.3 Variantes

- **Une heure sur l'objectif commune.** Remplacez les délais par un groupe de coordination : `coord = "Raid"` sur la frappe, `[[coord_group]]` avec `tot_min = 45`. Les Su-24M décollent alors à l'heure calculée pour frapper à T+45.
- **Une IA plus vive.** Passez `difficulty` à `expert` et `profile` à `opportuniste` : l'IA réagit en une vingtaine de secondes et frappe ce qu'elle voit.
- **Un renseignement juste.** Ajoutez un second `[[ai.intel]]` au sud (44,30° N, 33,30° E, `count = 4`) : la surprise du groupe est disparaît.
- **Des mines.** Un `[[minefield]]` rouge à l'entrée de la rade, avec `ship_count = 2`, laisse passer les deux premiers drones.
- **La météo.** Une zone de brouillard (11.1.4) sur la rade gêne les caméras des deux camps.
