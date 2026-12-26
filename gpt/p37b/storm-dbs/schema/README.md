# Schéma des fichiers DBS

Format TOML, un objet par fichier, unités SI. Le modèle conceptuel est dans `mcd.html`.

## Clés
Courtes, lisibles, en minuscules avec tirets, uniques dans leur espace : `su-35s`, `s-400`, `9m96e2`, `pl-1-bde-blindee`. Le nom de fichier est la clé (`platforms/air/su-35s.toml`). Dans le moteur, la clé complète est `dbs:<espace>:<clé>` ; espaces : `aircraft`, `surface`, `subsurface`, `ground`, `facility`, `engine`, `sensor`, `comm`, `weapon`, `munition`, `formation`, `site`, `country`, `source`, `model`.

## Valeur tracée
Toute grandeur est une table avec sa classe :

```toml
[length]
value = 21.9
unit = "m"
class = "P"                 # public
source = "sukhoi-su-35"     # identifiant du registre
ref = "fiche technique"     # page ou section

[rcs_front]
value = 3.0
unit = "m2"
class = "C"                 # calculé
model = "rcs-shape"         # modèle de calcul STORM (versionné dans storm)
inputs = ["length", "span", "category"]

[ceiling]
class = "E"                 # estimation par analogie
value = 18000.0
unit = "m"
like = "dbs:aircraft:su-30sm"
why = "même cellule et mêmes moteurs"

[crew]
class = "I"                 # inconnu : valeur par défaut du moteur
```

## Plateforme (premiers champs)
`key`, `name` (nom STORM), `official`, `nato`, `category` (taxonomie), `nations`, `manufacturer`, `derived_from`, `in_service`, `retired`, puis grandeurs tracées : dimensions, masses, équipage, vitesses, plafond ou immersion ; tables `signature`, `protection`, `tank`, `mount`, `engine`, `sensor`, `comm`, `loadout`, `stock`.

## Contrôles (`storm-tools dbs-check <storm-dbs>`)
- Clé = nom du fichier, minuscules, chiffres et tirets, 48 caractères au plus ; unique dans son espace.
- Plateformes : `name`, `category` présente dans `taxonomy.toml` et du domaine du dossier, `nations` en codes ISO 3166 à deux lettres.
- Classe P : `value`, `unit`, `source` inscrite au registre. Classe C : `value`, `unit`, `model`, `inputs`. Classe E : `value`, `unit`, `like` (clé existante), `why`. Classe I : aucune valeur.
- Unités admises : m, m2, m3, kg, s, m/s, m/s2, rad, rad/s, N, W, J, Hz, K, Pa, kg/s, kg/(N.s), dB, dBsm, 1, kg/m, persons, year (une valeur texte n'a pas d'unité).
- Registre : `id`, `title`, `publisher`, `url`, `kind` (official, manufacturer, publication, encyclopedia, press), `consulted` (AAAA-MM-JJ), `lang`.

`storm-tools dbs-report <storm-dbs> reports/couverture.md` régénère le rapport de couverture. La compilation vers le moteur est décrite plus bas (« Compilation vers le moteur »).

## Emports et groupes d'emport (plateformes)
Une table `[[weapon]]` par arme fixe et une table `[[store]]` par munition emportée : `key` (clé complète), `source`, `ref`, et `[store.count]`, nombre tracé (unité `1`).

Arcs de tir (lot 76) : une arme fixe de navire peut porter `[weapon.arc]`, valeur texte tracée donnant sa place sur la coque (`bow` plage avant, `stern` plage arrière, `port` bâbord, `starboard` tribord, `all` axe dégagé). La compilation en tire les secteurs de tir par le modèle `mount-arc-v1` : ±157,5° autour de l'avant pour `bow`, autour de l'arrière pour `stern`, un demi-cercle pour un bord ; sans valeur, tous azimuts. La place est un fait public (classe P, photographie ou description de la source citée).

Place des capteurs d'un navire (lot M28, point 1b.1) : un lien `[[sensor]]` peut porter `[sensor.place]`, valeur texte tracée donnant la tranche de la coque qui porte son mât, son îlot ou son dôme, dans le découpage du modèle de dégâts : `fore` (cinquième avant), `centre` (milieu avant), `machinery` (milieu arrière, au-dessus des machines), `aft` (cinquième arrière). Un sonar reste sous la flottaison. La place est un fait public (classe P, description ou plan de la source citée). Sans valeur, le chargeur du scénario applique la règle `sensor-place-v1` (hypothèse H) : sonar remorqué à l'arrière, autres sonars à l'avant ; radars multifonctions et de désignation de surface sur le mât avant (tranche centrale) ; illuminateurs près des armes avant (tranche centrale), le deuxième sur le hangar (tranche des machines) ; premier radar de veille sur le grand mât (tranche centrale), ou sur le mât arrière (tranche des machines) quand un radar multifonction occupe le mât avant, les suivants sur le mât arrière ; le reste (ESM, optronique) sur le grand mât.

Navires, données de la fiche reprises pour la vue en coupe (lot M28, point 3.10) : `draught` (tirant d'eau, m) et `helicopters` (nombre d'hélicoptères en tête du texte, hangar sauf mention « sans hangar ») sont compilés dans la base.

Charge des aéronefs (lot 76) : `payload_max` (kg), masse maximale d'armes et d'emports. La compilation la reporte dans la base et le scénario refuse un emport plus lourd (leurres et munitions de masse inconnue non comptés). Sans valeur publiée, `payload-useful-load-v1` la calcule.

Quand plusieurs munitions se partagent les mêmes emplacements (cellules de lancement vertical, tubes et soute à torpilles) et que seule la capacité totale est publiée, une table `[[store_group]]` les regroupe (lot 29) : `key` (court, minuscules et tirets), `name`, `members` (clés complètes des munitions, au moins deux), `default` (le membre qui reçoit toute la capacité quand le scénario ne choisit rien) et `[store_group.capacity]`, nombre tracé. Chaque membre porte `group = "<key>"` et n'a pas de `[store.count]` : la répartition est donnée par le scénario ou par le joueur, dans la limite de la capacité. `dbs-check` vérifie ces liens.

## Configurations publiées (aéronefs, lot 107)

Une table `[[loadout]]` décrit une configuration d'emport **publiée par une source** (constructeur, armée, presse de défense, encyclopédie) : `key` (court, minuscules et tirets), `name` (libellé français), `items` (liste de `{ store = "<clé d'un emport de la plateforme>", count = <entier ≥ 1> }`), `source` (identifiant du registre), `ref` et `note` facultatifs. Aucune configuration n'est inventée ni reprise d'une base de jeu : sans source, pas de configuration. Le scénario la choisit par `loadout = "<key>"` (ou une partie de son nom) ; sans choix, l'aéronef emporte tous ses emports compatibles dans la limite de sa charge utile. `dbs-check` vérifie les emports, les nombres et la source.

**Emports par pays (lot P16.8)** : un `[[store]]`, un `[[weapon]]` ou un `[[loadout]]` peut porter `nations = ["GB"]` (codes ISO pris parmi les `nations` de la plateforme) quand seuls certains pays l'emploient, avec la source qui l'établit : un Typhoon britannique emporte l'ASRAAM, un allemand l'IRIS-T. Sans cette liste, l'emport vaut pour tous les pays de la plateforme. Le scénario donne le pays d'une unité par `nation = "GB"` ; à défaut, celui de sa formation, sinon le pays de la plateforme le plus représenté dans son camp. `dbs-check` vérifie les codes et qu'une configuration limitée à des pays n'emploie que leurs emports. La base compilée porte ces limites depuis le format 24.

## Image (plateformes, lot 107)

Une table `[image]` documente la plateforme par une photo libre : `file` (`images/<domaine>/<clé>.webp`, 480 × 270, WebP), `title` (nom du fichier d'origine), `author`, `license` (domaine public, CC0, CC BY ou CC BY-SA ; jamais NC ni ND), `license_url`, `page` (page d'origine, Wikimedia Commons le plus souvent) ; `illustration = true` et une `note` pour une installation générique illustrée par un exemple réel. Le crédit est affiché avec l'image. Les images restent dans `images/`, à part de la base compilée.

## Informations générales (plateformes, lot ML2)

Une table `[description]` donne le texte d'information générale affiché au-dessus de la photo (décision de P du 27/11/2026) : `sources` (identifiants du registre consultés pour le texte), `updated` (AAAA-MM-JJ), puis une sous-clé par langue, `en` et `fr` obligatoires (`de`, `it`, `es` ensuite), **2 000 caractères au plus** chacune. Texte original écrit pour STORM à partir de sources admises : histoire du programme, rôle, versions, particularités, entrée en service, utilisateurs ; jamais de copie ni de paraphrase serrée. Ses faits restent cohérents avec les valeurs de la fiche. Un paragraphe par ligne vide. Lien interne possible vers un objet de la base : `[[dbs:aircraft:rafale-m]]` ou `[[dbs:aircraft:rafale-m|Rafale M]]` (le texte après la barre est affiché). `dbs-check` vérifie les sources, la date, les deux langues, la longueur et les liens ; le rapport de couverture compte les plateformes décrites. `storm-tools dbs-images` exporte les textes avec les photos, et la fiche d'unité les affiche dans la langue de l'interface.

```toml
[description]
sources = ["wikipedia-rafale"]
updated = "2026-11-30"
en = """The Rafale M is the carrier-borne version…"""
fr = """Le Rafale M est la version embarquée…"""
```

## Bâtiments nommés (navires et sous-marins, lot P16.7)

Une fiche de navire ou de sous-marin décrit une **classe** ; ses bâtiments sont listés dans des tables `[[ship]]` (demande de P du 01/12/2026 : placer un bâtiment précis, par exemple *Le Terrible*, dans un scénario). Champs : `name` (nom officiel, sans préfixe HMS, USS, TCG… ; unique dans la classe), `pennant` (numéro de coque, chaîne, vide si non publié), `commissioned` (année d'admission au service, omise si non publiée), `status` (`active`, `refit`, `reserve` ou `trials`, état dans l'année de la base), `source` (identifiant du registre), `note` facultative en français (référence, non affichée). Ne sont listés que les bâtiments en service, en refonte, en réserve ou en essais. Ces tables ne sont pas des valeurs tracées : elles n'entrent pas dans le décompte P/C/E/I. La compilation les place dans les textes d'affichage de la base (format 23) ; l'éditeur de scénario les propose comme nom d'unité.

## Porte-avions (lot 123 ter)

Un navire doté d'un pont d'envol porte `catapults` (nombre de catapultes, unité `1`), `launch_interval` (intervalle le plus court entre deux catapultages du navire, `s`) et `aircraft_max` (aéronefs embarqués au plus, hangar et pont, unité `1`), et une table `[[air_wing]]` par type d'aéronef du groupe aérien type : `key` (clé complète de l'aéronef), `source`, `note`, et `[air_wing.count]`, nombre tracé. Sans `launch_interval` publié, pas de pont d'envol dans la base compilée. Le moteur catapulte les avions de ce navire à cette cadence, les récupère un par un (hypothèse de 45 s entre deux appontages) et leur sert de base mobile ; le scénario les embarque par `ship = "<nom du navire>"`.

## Pays et marines (`countries/`, registre 26.79)

Un fichier par pays, nommé d'après son code ISO 3166 à deux lettres en minuscules (`us.toml`, clé `us`, espace `dbs:country:`), avec `key` et `name` (nom français ; nom anglais dans `i18n/en/countries.toml`, nom français repris dans `i18n/fr/countries.toml`).

- `[damage_control]` (décision de P du 10/12/2026) : qualité de la lutte contre les avaries de la marine du pays, multiplicateur sans dimension (unité `1`, strictement positif) de l'efficacité de la lutte contre les avaries du modèle de compartiments du moteur (feux combattus, voies d'eau aveuglées, cloisons étayées) ; 1 pour une marine moyenne, valeur par défaut d'un pays sans fichier ou sans bloc. Valeur de classe E, tirée de cas documentés (rapports d'enquête officiels, publications spécialisées, presse de défense) : `like` donne la classe de navire du cas (`dbs:surface:…`), `why` le raisonnement, `sources` la liste des identifiants du registre (contrôlée par `dbs-check`).
- Une fiche de navire ou de sous-marin peut porter son propre `[damage_control]` quand une source décrit la classe ; il prime sur celui de la marine.
- La compilation (base au format 27) range les valeurs des pays par code ISO en capitales ; le scénario donne à chaque navire celle de sa classe, sinon celle de son pays (`nation` de l'unité, de sa formation ou règle du camp).

## Sites (`sites/`, format réservé)

**Format réservé** (décision de P du 10/12/2026) : la compilation ne lit pas encore ce dossier, qui est vide ; les scénarios placent eux-mêmes leurs bases. `dbs-check` contrôle déjà les fichiers qu'on y déposerait, pour que le format soit fixé avant leur saisie. Un fichier par site, clé = nom du fichier (espace `site`, `dbs:site:<clé>`). Ce ne sont pas des valeurs tracées : aucune classe, aucun décompte P/C/E/I.

| Champ | Type | Contenu |
|---|---|---|
| `key` | texte | clé, égale au nom du fichier |
| `name` | texte | nom du site (obligatoire) |
| `kind` | texte | `air-base` (base aérienne), `naval-base` (base navale), `port` (port civil), `garrison` (base terrestre, caserne) ; mots des catégories d'installations de `taxonomy.toml` |
| `latitude` | nombre simple | degrés décimaux, de -90 à 90 (Nord positif) |
| `longitude` | nombre simple | degrés décimaux, de -180 à 180 (Est positif) |
| `country` | texte, facultatif | code ISO 3166 à deux lettres, en capitales |
| `source` | texte | identifiant du registre des sources (obligatoire) |

```toml
key = "exemple-base"
name = "Base aérienne d'exemple"
kind = "air-base"
latitude = 43.65
longitude = -1.0
country = "FR"
source = "identifiant-du-registre"
```

## Formation (`orbats/`)
`key`, `name`, `nations`, `echelon`, puis une table `[[member]]` par type de matériel ou par sous-formation : `key` (clé complète `dbs:<espace>:<clé>` de la plateforme, ou `dbs:formation:<clé>` d'une autre formation du dossier), `role` (`line`, `command`, `support`, `launcher`, `radar`…), et `[member.count]`, valeur tracée sans dimension (unité `1`, nombre entier d'au moins 1, jamais I). L'effectif vient d'une organisation publiée (doctrine, presse spécialisée), jamais d'une base de jeu ; à défaut, estimation (E) justifiée.

- **Échelons** (lot P16.6) : `section`, `platoon`, `company`, `battery`, `combat-group`, `battalion`, `battalion-hq`, `squadron` (aéronefs seulement), `naval-group` (navires et sous-marins seulement), `site` (installations génériques `xx-…`, sans pays). Les autres échelons ne contiennent ni aéronef ni navire : le scénario les dispose autrement.
- **Sous-formations** (lot P16.6) : un bataillon liste ses compagnies (`key = "dbs:formation:pl-leopard-2a5-company"`, `count = 3`) et ses éléments propres (char du chef de corps). Le scénario développe les sous-formations dans l'ordre ; la formation entière reçoit les ordres ensemble.
- **Formations types** (décision de P du 03/12/2026) : organisation type d'un pays pour un matériel (clé `<pays>-<matériel>-<échelon>`), d'après les tableaux d'organisation publiés ; les unités réelles nommées viendront ensuite.
- `dbs-check` contrôle l'échelon, les pays, les clés des membres, l'effectif, les domaines, l'absence de boucle, et que chaque plateforme membre est en service dans un pays de la formation.
- **Scénario** : `[[formation]] formation = "dbs:formation:…"` ; un escadron prend `base = "<base du scénario>"` (au sol jusqu'au premier ordre), ou `ship = "<porte-avions>"`, sinon il part en vol à `alt_m` (6 000 m par défaut). Un escadron envoyé vole en ligne de front (500 m entre avions), un groupe naval aussi (1 km entre bâtiments), à la vitesse du plus lent.

## Valeurs calculées (classe C)
Jamais saisies à la main : `storm-tools dbs-compute <storm-dbs>` les dérive des valeurs P ou E du même objet et les réécrit dans le fichier (commande idempotente ; à relancer après toute modification des valeurs d'entrée). `storm-tools dbs-models` liste les modèles ; `dbs-check` refuse un modèle inconnu. Exception : les **règles STORM** (modèle `main-gun-bow-v1`, place du canon principal unique sur la plage avant quand elle n'est pas publiée) s'écrivent à la main en classe C et `dbs-compute` les conserve telles quelles.

| Modèle | Calcule | Entrées |
|---|---|---|
| `radar-range-norm-v1` | `range_1m2` : portée d'un radar contre 1 m² (équation radar, R ∝ σ^1/4) | `range_max`, `range_ref_rcs` |
| `rcs-ship-skolnik-v1` | `rcs_mean` : SER médiane d'un navire à incidence rasante, à 3 GHz, formule empirique de Skolnik (NRL, 1973) | `displacement_full` |
| `rcs-sub-surfaced-v1` | `rcs_mean` d'un sous-marin en surface (lot V0c) : formule de Skolnik appliquée au seul volume émergé, déplacement en plongée − déplacement en surface (réserve de flottabilité), pris comme la partie hors d'eau d'un navire de ce déplacement ; quelques centaines à quelques milliers de m² (Gotland environ 100 m², Astute environ 700 m², Kilo et SNLE 6 000 à 7 000 m²) au lieu de 10⁵ m² par le travers en appliquant la formule à tout le déplacement en surface. Volumes émergés sous le domaine d'ajustement (2 à 17 kt) : hypothèse H à valider par P | `displacement_submerged`, `displacement_surfaced` |
| `rcs-air-size-v1` | table des SER frontales d'aéronefs classiques d'après la longueur, interpolée entre les valeurs types publiées (MIT Lincoln Laboratory) ; depuis le lot M28, table de taille de `rcs-air-shape-v1` | `length` |
| `rcs-air-shape-v1` | `rcs_front`, `rcs_side`, `rcs_rear`, `rcs_top` d'un aéronef (lot M28, point 1.5) : SER de face de la table de taille × facteur de forme de la famille (bombardier 1,5, hélicoptère d'attaque 0,5, autres 1), autres aspects : SER de face classique × facteur d'aspect de la famille (avion de combat travers 5, arrière 1,5, dessus 6 ; bombardier 4, 1,5, 5 ; cellule de type transport 3, 1,2, 4 ; hélicoptère 2, 1,2, 3 ; drone 4, 1,5, 5) ; furtif `generation-5` : −33 dB de face, −25 dB par le travers et par le dessus, −20 dB par l'arrière. Coefficients en hypothèse H (à valider par P) | `length`, `category`, `low_observable` |
| `rcs-aspect-v1` | `rcs_front`, `rcs_side`, `rcs_rear`, `rcs_top` d'un navire ou d'un sous-marin en surface (SER médiane × 0,5 de face, 2 par le travers, 0,6 par l'arrière, 1 par le dessus) et `rcs_side`, `rcs_rear`, `rcs_top` d'un véhicule terrestre (SER de face × 1,5, 1, 1,5), lot M28 ; coefficients en hypothèse H | `rcs_mean` ou `rcs_front` |
| `rcs-lo-v1` | SER médiane d'un navire furtif : SER classique réduite de 20 dB (`naval-stealth`) ; les aéronefs furtifs sont traités par `rcs-air-shape-v1` | `displacement_full`, `low_observable` |
| `fuel-per-distance-v1` | `fuel_per_distance` : consommation moyenne d'un aéronef (carburant interne / distance franchissable publiée) | `fuel_internal`, `range_ferry` (ou distance interne) |
| `visual-johnson-v1` | `visual_range` : portée maximale de détection à l'œil nu par temps clair (hauteur / 2 minutes d'arc, critère de Johnson) | `height` |
| `noise-ross-v1` | `noise_spectrum_1khz` : niveau spectral du bruit rayonné d'un navire de surface à 1 kHz et 10 nœuds, dB re 1 µPa²/Hz à 1 m (Ross, 1976 : 154 − 20 log f + 60 log(V/10) + 9 log D, D en tonnes) ; hélice cavitante, au-dessus de 100 Hz ; pas appliqué aux sous-marins en plongée | `displacement_full` |
| `admiralty-power-v1` | `power` d'un sous-marin : coefficient de l'Amirauté (D^2/3 v³ / P) moyen des sous-marins publiés | `displacement_submerged`, `speed_max_submerged` |
| `snorkel-range-v1` | `range_snorkel` et `range_snorkel_speed` d'un sous-marin : distance par tonne de déplacement en plongée, moyenne des sous-marins publiés | `displacement_submerged` |
| `aip-reserve-v1` | `aip_energy` (J) d'un sous-marin anaérobie (registre 27.9) : puissance de propulsion à la vitesse sous AIP par la loi du cube (P × (v_aip / v_max)³, la loi de sea-perf-v1 avec laquelle le moteur brûle la réserve) × endurance sous AIP publiée ; réserve du modèle qui garde l'endurance publiée à la vitesse publiée, pas l'énergie de l'oxygène et du combustible emportés | `power`, `speed_max_submerged`, `aip_speed`, `aip_endurance` |
| `artillery-dispersion-v1` | `cep` d'un obusier non guidé : 0,64 % de la portée maximale (obus de 155 mm M107, NPS 2016) | `range_max` |
| `payload-useful-load-v1` | `payload_max` d'un aéronef armé (au moins un `[[store]]`) : (masse maximale − masse à vide) × rapport charge publiée / (masse maximale − masse à vide) médian des aéronefs publiés ; borne des emports du scénario | `mass_max`, `mass_empty` |
| `shaped-charge-calibre-v1` | `penetration_shaped` d'un missile antichar (air-sol de 100 kg au plus) : diamètre × rapport pénétration / diamètre moyen des missiles antichars publiés | `diameter` |
| `fuel-volume-v1` | `fuel_internal` d'un aéronef qui publie le volume de ses réservoirs : volume × masse volumique usuelle du carburant publié (essence 0,72 kg/L, kérosène 0,80 kg/L) | `fuel_volume` (m³), `fuel_type` |
| `endurance-range-v1` | `range_ferry` d'un drone qui publie son endurance et sa vitesse de croisière mais pas de distance (sa portée publiée est celle de sa liaison) : endurance × vitesse de croisière, sans montée ni réserve | `endurance`, `speed_cruise` |
| `ecm-v1` | paramètres de brouillage des brouilleurs dédiés (lot P24, valeurs validées par P le 22/12/2026), règle STORM écrite à la main en classe C (puissances presque jamais publiées). **Brouilleur de radars** (`radar-jammer`, brouillage de bruit) : `jam_peak_power` (W), `jam_gain` (dB) et `jam_bandwidth` (Hz) fixés par classe de brouilleur, d'après la puissance apparente rayonnée qui tombe dans 1 MHz de bande de récepteur radar : brouilleur aéroporté à distance 10 W (crête 1 kW, gain 10 dB, bande 1 GHz), station au sol stratégique 100 W (crête 10 kW, gain 10 dB, bande 1 GHz). Hypothèses : classes choisies pour que l'effet en jeu retrouve les portées publiées avec le modèle de brouillage du moteur (lot P5.6 : gain de traitement 1 000, lobes secondaires à −30 dB). **Brouilleur de communications** (`comms-jammer`, `hf-comms-jammer`) : `jam_erp` (W) = puissance de référence × (portée / distance de référence)², référence V/UHF une radio de 50 W sur une liaison de 10 km, référence HF un émetteur de 400 W à 300 km ; une liaison de référence est ainsi coupée à la portée `range_max` du brouilleur. Valeurs à trois chiffres significatifs | `kind`, `range_max` (communications) |

## Sous-marins à propulsion anaérobie (registre 27.9)

Un sous-marin classique doté d'une propulsion anaérobie (AIP) porte, en plus des champs des sous-marins diesel-électriques :
- `aip_type` : valeur texte tracée, `stirling` (moteurs Stirling), `fuel-cell` (piles à combustible à hydrogène stocké), `reformer-fuel-cell` (hydrogène produit à bord par reformage, module BEST), `mesma` (turbine à vapeur) ;
- `aip_power` (W) : puissance de l'installation anaérobie, quand elle est publiée ;
- `aip_endurance` (s) : endurance en plongée sous AIP publiée, à la vitesse `aip_speed` (m/s) ;
- `aip_energy` (J) : réserve de l'installation, calculée par `aip-reserve-v1` (classe C, `dbs-compute`) ;
- `range_battery` (m) et `range_battery_speed` (m/s) : distance sur batterie seule. La distance en plongée publiée d'un sous-marin anaérobie (`range_submerged`, `range_submerged_speed`) est celle de l'AIP ; la batterie est donc dimensionnée sur `range_battery`, obligatoire dès que `aip_type` est présent (estimation E par un sous-marin diesel-électrique comparable quand elle n'est pas publiée). Un sous-marin sans AIP peut aussi la porter : elle passe alors devant `range_submerged`.

Compilation (`sea-perf-v1` complété par `aip-reserve-v1`) : une installation anaérobie (moteur `sea-perf:aip:<type>`, réservoir anaérobie) de l'immersion maximale à la surface, aux vitesses moitié de `aip_speed`, `aip_speed` et, si `aip_power` est publiée, la vitesse où la loi du cube atteint cette puissance (entre `aip_speed` et la vitesse maximale en plongée). Dans le moteur, en plongée, le sous-marin marche sur l'AIP tant qu'il reste de la réserve et que la vitesse demandée ne dépasse pas la vitesse maximale de l'installation ; plus vite, ou réserve épuisée, il passe sur batterie ; au schnorchel, les diesels gardent la main et rechargent la batterie. Hypothèses H : l'AIP ne recharge pas la batterie ; bruit rayonné sous AIP égal au bruit sur batterie (`sub-noise-v1`, d'après Papangelopoulos). La fiche d'unité affiche la réserve AIP et ce qu'elle dure encore à la vitesse maximale de l'installation.

## Attributs laser (P37b)

- Dans `munitions/` et `weapons/`, `[laser_guided]` indique qu’une munition nécessite la désignation laser prévue par la règle de jeu. Le champ `[guidance]` garde son rôle descriptif.
- Dans `sensors/`, `[laser_designator]` indique la capacité de désignation. Pour un équipement optronique compilé en variantes jour et thermique, la valeur s’applique aux deux.

Les deux blocs portent un booléen TOML `value = true` ou `value = false`, la classe et la source, sans unité. Une valeur explicite prévaut sur le nom. Un champ omis ou en classe I sans valeur conserve le repli historique. La base au format 29 conserve les valeurs par clé de matériel et lit le format 28 sans ces valeurs.

## Capteurs (`sensors/`)

`kind` décide du traitement par le compilateur :
- `radar-…` : radar (portée contre 1 m², bande, puissance ; bandes L, S, C, X, Ku, Ka, E, UHF et VHF) ; `illumination_channels` sur un radar multifonction (APAR) ajoute ses canaux de tir.
  - `radar-ground-air-search` : radar terrestre de défense aérienne (veille, acquisition, conduite de tir d'un système sol-air) : voit les aéronefs et les munitions ; `radar-ground-surveillance` : radar de surveillance du champ de bataille : voit les véhicules et les embarcations.
- `illuminator` : illuminateur de conduite de tir ; `illumination_channels` (1 par défaut). Le lien de la plateforme porte `count` quand plusieurs sont installés (`[[sensor]] key = … count = 3`).
- `sonar-hull`, `sonar-bow`, `sonar-submarine` : sonar actif et passif (le mode écoute est ajouté sous la clé `<clé>-passive`) ; `source_level` (dB re 1 µPa à 1 m), `range_max`.
- `sonar-towed` : antenne remorquée passive ; `range_max`.
- `sonar-side-scan` (point 24.28) : sonar latéral de charge utile d'UUV ; `beamwidth_horizontal` (rad, valeur tracée) : ouverture horizontale du faisceau publiée, reportée dans la base comme angle de résolution du capteur. Sans valeur publiée (ou en classe I), l'angle reste nul.
- `esm-naval`, `esm-surveillance`, `esm-airborne` : détecteur d'émissions radar ; une ESM navale ou de surveillance (avion de guet) identifie l'émetteur, un détecteur d'alerte radar d'avion de combat le classe seulement.
- `irst` : veille infrarouge ; `range_rear` (avion de combat vu de l'arrière), `range_front`.
- `targeting-pod` (lot 97) : nacelle de désignation d'avion de combat ; voies jour et thermique avec leur champ étroit (`tv_fov_narrow`, `flir_fov_narrow`, rad) et leur nombre de pixels (`tv_pixels`, `flir_pixels`). Le compilateur en tire le grossissement (pod-zoom-v1) ; la nacelle ne voit que la surface et le sol.
- Radars de localisation d'armes (lot M26) : `weapon_locating_range` (portée de localisation des positions de tir de roquettes et de missiles, m) et `weapon_locating_shell_range` (contre les obus de canon, m, facultatif). Le compilateur les porte dans le type (`-wl<m>`, `-wls<m>`) ; le moteur localise alors les tireurs indirects adverses dans ces portées.
- Modes des radars aéroportés (lots 97 et 97 bis) : `gmti = "yes"` (indication des véhicules terrestres en mouvement), `sar = "yes"` (cartographie par synthèse d'ouverture, qui voit aussi les véhicules arrêtés, par balayages espacés).
- `electro-optical` (lot 88) : tourelle optronique de drone ; caméra de jour, plus une voie thermique (jumelle `<clé>-thermal`) quand `thermal` vaut `yes`. Sans valeur publiée, sensor-kit-v1 lui donne 20 km de portée et les grossissements des meilleurs viseurs terrestres du moteur (jour 10 et 15, thermique 8 et 12).
- Brouilleurs (lot P24) : `radar-jammer` (brouilleur de radars) porte `jam_peak_power` (puissance crête de brouillage, W), `jam_gain` (gain d'antenne du brouilleur, dB) et `jam_bandwidth` (largeur du bruit de brouillage, Hz) ; `comms-jammer` (V/UHF) et `hf-comms-jammer` (ondes courtes) portent `jam_erp` (puissance apparente rayonnée de brouillage, W). Avec `range_max`, `frequency_min` et `frequency_max`. Puissances non publiées : modèle `ecm-v1` (classe C). `gnss-jammer` et `satcom-jammer` gardent leurs portées de jeu (`range_max`, `range_air`) et `peak_power` publiée pour l'écoute électronique.

Valeurs non publiées : modèle sensor-kit-v1 du compilateur (niveau d'émission, plafond de portée, sensibilité ESM).

## Véhicules de combat terrestres (chars, véhicules de combat d'infanterie)

- Blindage en m d'acier à blindage homogène : `armour_hull_front_ke`, `armour_hull_front_ce`, `armour_turret_front_ke`, `armour_turret_front_ce`, `armour_hull_side`, `armour_turret_side`, `armour_rear`, `armour_top`. Faces manquantes : arrière = flanc, toit = moitié du flanc, avant de tourelle = avant de caisse.
- Plaques publiées (`steel_<face>`, `aluminium_<face>`) : blindage calculé par aluminium-rha-v1 ; menace arrêtée publiée (`threat_<face>`, `threat_angle_<face>`) : blindage calculé par threat-rha-v1.
- `era` (light, heavy, relikt), `rangefinder` (laser), `thermal_generation` (1 à 3), `stabiliser_axes`, `smoke_salvos`.
- Protection active : `aps` (`hard` : destruction de la menace, Trophy, Arena ; `soft` : brouillage de son guidage) ; `aps_shots`, nombre de contre-mesures emportées quand il est publié, sinon 10 (aps-load-v1 du compilateur : 18 000 contre-mesures Trophy livrées pour 1 800 systèmes commandés, Janes 2022 ; borne haute).
- Armes : `penetration_kinetic` et `penetration_range`, ou `penetration_oblique` et `penetration_angle` (obliquity-v1) ; `penetration_shaped` ; `ap_rounds`, `atgm_rounds` (répartition de la dotation).

## Drones (lot 88)

- Plateforme aérienne de catégorie `male-drone` ou `tactical-drone`, `crew = 0`. Moteur de `kind = "piston"` ou `"turboprop"` : performances par perf-propeller-v1 (puissance, carburant, vitesse maximale, endurance, distance de convoyage, plafond). `speed_cruise` y est la croisière de meilleure distance ; une vitesse de patrouille publiée va dans `speed_patrol` (m/s, non lue par le compilateur, lot V0c : Atlantique 2).
- Carburant : `fuel_internal` publié, sinon `fuel_volume` et `fuel_type` (fuel-volume-v1). Distance : `range_ferry` publiée, sinon endurance-range-v1.

## Aéronefs électriques et liaisons de pilotage (lot P17)

Champs lus par `compile.rs` (modèle de performance `perf-electric-v1`) et `dbs-compute` (`air-battery-v1`). Aucun n'est obligatoire pour un aéronef à carburant.

- `propulsion` (plateforme aérienne) : texte, simple (`propulsion = "electric"`) ou texte tracé (`value = "electric"`, classe P ou E). Seule valeur lue : `electric`, aéronef à batterie (drone FPV, multirotor, drone à voilure fixe). Toute autre valeur, ou l'absence du champ, laisse l'aéronef à carburant. Avec `electric`, la compilation applique `perf-electric-v1` au lieu de `perf-propeller-v1` : puissances de croisière et pleine puissance recalées sur la distance de convoyage publiée, réservoir de type lithium-ion contenant `battery_energy`. Elle exige `battery_energy`, `speed_max`, `endurance`, `range_ferry` et `ceiling` ; sinon l'aéronef est listé au rapport avec ce qui manque. Une distance de multirotor est mesurée à 300 m. Les catégories `fpv-drone`, `multirotor-bomber` et `multirotor-interceptor-drone` (drone intercepteur quadricoptère, comme le Sting ; `interceptor-drone` reste la voilure fixe) sont traitées en multirotors (finesse équivalente 4 au lieu de 10).
- `battery_energy` (J) : énergie utile de la batterie, valeur tracée. Publiée (classe P) ou calculée par `air-battery-v1` (classe C, `dbs-compute`) à partir de `mass_max`, `speed_max` et `endurance` : E = endurance × puissance à la vitesse d'attente (0,45 × vitesse maximale), rendement 0,7 × 0,85, éléments à 250 Wh/kg. Le modèle refuse (pas de valeur) une endurance qui demanderait plus de la moitié de la masse au décollage en éléments ; le rapport le signale. Un sous-marin sans équipage (UUV) porte aussi `battery_energy`, calculée par `uuv-battery-v1`.
- Moteur `kind = "electric"` (`engines/`) : moteur électrique d'un aéronef, avec `power_max` (W, par moteur), lié à la plateforme par `[[engine]]` avec `count`. Facultatif : sans lui, la compilation prend un moteur générique (`air-electric:motor`) dont la puissance sur l'arbre est le rendement du moteur (0,85) × la puissance électrique à pleine puissance du modèle ; avec lui, `power_max × count` donne cette puissance sur l'arbre. Un moteur `electric` ou `piston` laisse s'appliquer le modèle infrarouge d'hélice (`ir-propeller-v1`), à la différence des turbomoteurs.
- `control_link` (plateforme aérienne, drones) : liaison de pilotage, texte simple (`control_link = "fiber"`) ou texte tracé (`value = "fiber"`, classe P ou E). Valeurs admises : `radio` (liaison radio FPV) et `fiber` (fibre optique déroulée) ; `dbs-check` refuse toute autre valeur. Défaut : `radio` pour la catégorie `fpv-drone`, aucune liaison pour les autres aéronefs. La compilation range une clé de liaison réservée dans les liaisons de la plateforme (`storm:operator-link:fpv-radio`, ou `storm:operator-link:fiber:<longueur en m>`) que le chargeur de scénario transforme en liaison du moteur : une liaison par fibre n'est ni brouillable, ni écoutée par les détecteurs d'émissions, ni limitée par la ligne de vue ; sa portée est la longueur de la fibre.
- `fiber_length` (m) : longueur de la fibre d'un drone `control_link = "fiber"`, valeur tracée strictement positive. Défaut : 10 000 m (`FIBER_LENGTH_DEFAULT`), classée valeur par défaut ; une valeur publiée garde sa classe.
- `propulsion` d'une munition (`munitions/`) : valeur tracée textuelle (`value = "electric"`). La compilation y cherche l'un des mots `ramjet`, `turbojet`, `turbofan`, `piston`, `electric` (casse indifférente) : alors la munition est à propulsion entretenue (statoréacteur, turboréacteur, hélice ou moteur électrique : munitions rôdeuses, missiles de croisière), sinon c'est une fusée à poussée limitée dans le temps. Sans `propulsion`, une munition qui ne publie que `speed_cruise` (sans `speed_max`) est aussi traitée comme à propulsion entretenue. Un sous-marin ou un navire peut porter `propulsion` avec la valeur `nuclear` (texte tracé) : propulsion nucléaire.

## Munitions rôdeuses (lot 88 bis)

- Munition de `kind = "loitering-munition"` (Lancet, Shahed-136/Geran-2) : `mass`, `range_max`, `speed_cruise`, `warhead_mass`, `guidance`, `propulsion` (`electric`, `piston`). Le compilateur la traite comme un missile d'attaque au sol à propulsion entretenue, au profil de croisière du gabarit. Les ailes portent : surface portante agrandie pour tenir 3 g à la vitesse de croisière au niveau de la mer.
- Lanceur au sol de catégorie `drone-launcher` (catapulte, camion), lié à la munition avec `[store.count]`.
- Rôdeur dans le moteur (lot 96) : tirée vers une zone, la munition y tourne pendant son `endurance` (publiée, sinon calculée), cherche une cible et plonge sur elle ; tirée vers une cible connue, elle y va comme un missile de croisière.

## Groupes d'infanterie (lot 89)

- Plateforme terrestre de catégorie `infantry-team` : `crew`, `in_service`, un lien `[[store]]` vers son missile avec `[store.count]` (1 : le missile prêt au tir dans le lanceur, la dotation de l'équipe n'étant pas publiée). Pas de blindage, pas de stabilisateur, la plus petite classe de taille ; `rangefinder` et `thermal_generation` du poste de tir quand ils sont publiés.
- Plateforme terrestre de catégorie `infantry-section` (lot P20.2) : section d'infanterie débarquée d'un véhicule, une fiche par armée. `crew` = soldats débarqués (ils tiennent dans le porteur national) ; la mitrailleuse en `[[weapon]]` sans dotation (le compilateur prend la médiane mg-load-v1 et la tire en rafales, mg-burst-v1) ; l'arme antichar en `[[store]]` avec `[store.count]` (projectiles ou armes jetables portés). Les lance-roquettes sans guidage (RPG-7, Carl-Gustaf, AT4, comme le Panzerfaust 3) sont des munitions de genre `anti-tank-missile` avec `guidance = "unguided"`.
- Missile antichar de `kind = "anti-tank-missile"` : `penetration_shaped`, `warhead_type` (`tandem`), `attack_profile` (`top` : le coup frappe le toit), `range_min`, `range_max`, `speed_max`. Il tire par la chaîne du combat terrestre (tir visé, pénétration contre la face touchée).
- Missile sol-air portable : `kind = "surface-to-air-missile"`, tiré comme les autres missiles sol-air.

## Installations fixes (lot 91)

- Dossier `platforms/facility/` (espace de clés `facility`) : installations génériques du jeu, de catégorie `air-base`, `depot`, `industrial-site`, `garrison`, `command-post`… Chaque fichier porte `template = "<genre>"` : emprise et hauteur viennent de `[facility.<genre>]` de `templates.toml` (facility-template-v1), la résistance aux dégâts (kg de TNT qui mettent l'installation hors de combat, comme pour les navires) de l'emprise × la valeur de sa classe de construction dans `[facility-damage]` (facility-dp-v1). Ce sont des gabarits de jeu, à régler au banc des frappes.
- Sites (dossier `orbats/`) : base aérienne, base terrestre et site industriel génériques (`xx-…`, effectifs de gabarit en classe C) ; batterie Patriot et bataillon S-400 (effectifs publiés).
- Le moteur les traite comme des unités terrestres immobiles, utilisables dans les scénarios (`[[unit]] platform = "dbs:facility:…"` ou `[[formation]] formation = "dbs:formation:…"`).

Mise hors service (lot 92, recalé au lot 94) : `[out-of-action.<genre>]` de `templates.toml` donne, par genre d'installation, la part de résistance perdue qui met l'installation hors service (`threshold`) et le délai de remise en service (`repair_h`) ; `[out-of-action.ground-system]` vaut pour un radar, un lanceur ou un camion endommagé par une explosion proche (modèle out-of-action-v1).

## Capacité de chargement (lot P20.1)

Trois valeurs tracées, classe P (source citée), donnent ce qu'un porteur (véhicule, aéronef, navire) peut embarquer ; la compilation les range dans `PlatformPhysics::transport` (base au format 28) et `storm-tools show` les affiche (« chargement : N personnes, M kg, K véhicules »). Un champ absent vaut 0 : le porteur n'emporte pas cette sorte de charge.

| Champ | Unité | Contenu |
|---|---|---|
| `troops` | `persons` | personnes transportées en plus de l'équipage : fantassins assis, passagers ou, à défaut de sièges publiés, parachutistes (à préciser dans la note) ; quand la source donne une fourchette, la note la reprend et la valeur basse est retenue si la source ne tranche pas |
| `transport_mass` | `kg` | charge utile transportable (fret, véhicules, unités) ; pour un avion de transport ou un hélicoptère de transport, la charge utile maximale publiée, c'est-à-dire la valeur de `payload_max` quand celle-ci est publiée (même valeur, même source, la note le rappelle) ; fret interne pour un hélicoptère qui ne publie que lui. `payload_max` calculée par `payload-useful-load-v1` (charge d'armes) est une autre grandeur et n'est jamais recopiée |
| `transport_vehicles` | `1` | nombre de véhicules embarqués à la fois, dans la configuration publiée la plus lourde : chars de bataille d'un navire amphibie (radier et garage), sinon véhicules blindés ; la note donne les configurations de remplacement (autres véhicules, camions) |

Un nombre de véhicules qui dépend du type embarqué sans valeur publiée unique (« deux M113 ou un Boxer ») n'est pas saisi.

**Vitesse dans l'eau** : un véhicule terrestre qui flotte porte `speed_max_water` (m/s, valeur tracée, classe P quand une source publie la vitesse à la nage ou en flottaison ; un variant de structure inchangée la reprend en classe C par `variant-structure-v1`). Le compilateur en tire `GroundKit::amphibious` (vrai dès qu'une vitesse positive est publiée) et `GroundKit::amphibious_speed` (m/s, 0 sans valeur). Un véhicule amphibie sans vitesse publiée (par exemple FNSS ACV-15) n'est pas marqué amphibie. Aucun champ `amphibious_speed` n'existe dans les fiches : `speed_max_water`, déjà saisi sur les véhicules amphibies, en tient lieu.

## Avions de transport (lot 98)

- Plateforme aérienne de catégorie `transport` : `payload_max` (charge utile maximale, kg) sert de capacité de fret aux missions de ravitaillement des scénarios ; `range_max_payload` quand elle est publiée.
- Les stocks d'armes des bases et les missions de ravitaillement sont des données de scénario, hors de la base.

## Hélicoptères (lot 65)

- Plateforme aérienne de catégorie `attack-helicopter` ou `utility-helicopter` ; moteur (`engines/`) de `kind = "turboshaft"` avec `power_max` (W, par moteur), lié avec `count`.
- Champs lus par perf-rotorcraft-v1 (compilateur) : `rotor_diameter`, `rotor_layout` (texte simple : `single` ou `coaxial`), `mass_normal` (sinon `mass_max`), `fuel_internal`, `speed_max`, `speed_cruise`, `range_internal` (sinon `range_ferry`), `ceiling` ; `climb_rate`, `endurance` facultatifs.
- `ir_suppressor` (lot N4, registre 26.6) : valeur tracée textuelle `value = "fitted"`, classe P (source qui publie la pose d'un réducteur infrarouge sur les échappements) ou E (analogie justifiée). Lu par le compilateur dans le modèle `ir-turboprop-v1` (turbomoteurs et turbopropulseurs) : chaleur à l'échappement × 0,5 (`IR_SUPPRESSOR_FACTOR`, hypothèse H décidée par P le 09/12/2026, faute de source admise sur l'atténuation), soit une portée infrarouge divisée par √2. Absent : pas de réducteur.
- Un hélicoptère d'attaque reçoit un kit de tir direct : ses missiles air-sol antichars (avec `penetration_shaped`, `warhead_type` contenant « tandem » le cas échéant) et son canon passent par la chaîne du combat terrestre (tir visé, pénétration contre le blindage de la face touchée).

## Tir indirect (lot 64)

- Obusier : arme (`weapons/`) de `kind = "howitzer"` ; `caliber`, `range_max` (portée publiée avec l'obus retenu, précisé en note), `rate_of_fire`, `range_min` facultatif. La charge explosive vient de shell-fill-v1, l'écart circulaire probable (`cep`, m, à portée maximale) de artillery-dispersion-v1 ; le moteur le garde proportionnel à la distance.
- Roquette d'artillerie ou missile balistique : munition (`munitions/`) de `kind` `guided-rocket`, `artillery-rocket` ou `ballistic-missile` ; `range_max`, `range_min`, `warhead_mass` ou `explosive_mass`, `cep` publié (constant pour une munition guidée), `guidance`.
- Le compilateur en fait des armes à tir indirect (trajectoire balistique vers un point au sol, éclatement autour de l'écart circulaire probable, effets de zone sur toutes les unités terrestres proches).

## Bombes guidées (lot 87)

- Munition (`munitions/`) de `kind = "guided-bomb"` : `mass`, `range_max`, `diameter`, `explosive_mass`, `guidance`, `cep` ; `launch_altitude_max` facultatif.
- Sans moteur : le compilateur cale la traînée pour que la bombe, larguée selon le gabarit `[reference.guided-bomb]` de `templates.toml` (10 000 m à défaut d'altitude publiée, 250 m/s, en palier), plane jusqu'à la portée publiée. Le moteur la fait planer à vitesse constante ; larguée plus bas ou plus lentement, elle va moins loin.
- Bombe guidée en chute libre, sans ailes (lot 87 bis) : `kind = "free-fall-bomb"`, sans `range_max` ; `launch_altitude_max` (m) et `launch_speed_max` (m/s) quand ils sont publiés, sinon le gabarit `[reference.free-fall-bomb]` (5 000 m, 300 m/s). Le compilateur calcule sa portée par bomb-fall-v1 : trajectoire balistique depuis ce largage, avec la traînée du gabarit des missiles. Le moteur la laisse tomber sans portance tant que sa cible est au-delà de son point de chute, puis l incline vers la cible ; elle ne peut pas allonger sa trajectoire.

## Gabarits des missiles (`templates.toml`, lot 77)
Les hypothèses des modèles `missile-calib-v1` (tir de référence du calage de la portée par famille, profil de croisière par défaut) et `seeker-template-v1` (portée d'acquisition d'un autodirecteur sans valeur publiée) sont dans `templates.toml`, à la racine, avec leur justification. Ce ne sont pas des valeurs de matériel. La compilation refuse un fichier incomplet. Une valeur publiée du missile passe toujours devant le gabarit.

## Compilation vers le moteur (P10.3)

`storm-tools dbs-compile <storm-dbs> <base.bin> [reports/compilation.md]` lit le dépôt et écrit la base binaire du moteur ; le rapport est facultatif.

- **Format produit** : base **format 27** (constante `BASE_FORMAT` de `crates/storm-data/src/lib.rs`). Le format 27 ajoute la lutte contre les avaries des marines (`countries/`, registre 26.79).
- **Formats relus** : aucun autre. Le moteur et `storm-tools` refusent une base d'un autre format en le nommant (« base format N not supported ») ; depuis le format 25 (lot M28, point 1b.2), les bases des formats 24 et antérieurs ne sont plus lues. Une base ancienne se recompile depuis ce dépôt, il n'y a pas de conversion.
- **Provenance** : chaque valeur garde sa classe (P : identifiant de la source ; C : identifiant du modèle ; E : clé du matériel comparable). Les valeurs I sont absentes et le moteur applique ses valeurs par défaut, signalées. Les valeurs que le compilateur fixe lui-même (gabarits de `templates.toml`, modèles de performance, liaison de pilotage par défaut) sont rangées en classe C ou en valeur par défaut, avec leur modèle.
- **Rapport** (`reports/compilation.md`) : plateforme par plateforme, ce que le moteur lit et que la base ne fournit pas encore, les lignes des modèles de performance (hélice, rotor, électrique, navires, sous-marins) et les hypothèses de la version 1.
- **Hors compilation** : les photos (`images/`, exportées par `storm-tools dbs-images`), les éléments orbitaux (`orbits/`) et le dossier `sites/` (format réservé) ne sont pas dans la base.
- La base compilée est recopiée dans `storm/data/base/storm-base-osint.bin` à chaque lot de données.

## Satellites (`platforms/space/`, lots P11.1 et P11.2)

Domaine `space` de la taxonomie, espace de clés `satellite` (`dbs:satellite:cso`). **Hors de la règle du seuil P + C (95 %)** (décision de P du 27/11/2026) : le rapport de couverture et le tableau de bord les comptent à part ; chaque valeur garde sa classe P, C, E ou I. Un fichier décrit un système (une constellation ou une série de satellites identiques), pas un satellite isolé.

Champs : `name`, `official`, `category` (`imint-optical-satellite`, `imint-radar-satellite`, `sigint-satellite`, `ocean-surveillance-satellite`, `early-warning-satellite`, `navigation-constellation`, `milsatcom-satellite`), `nations`, `manufacturer`, `operator`, puis grandeurs tracées :

| Champ | Unité | Contenu |
|---|---|---|
| `count` | 1 | satellites en service (ou lancés, selon la note) |
| `planes` | 1 | plans orbitaux (constellations) |
| `first_launch` | year | premier lancement de la série |
| `perigee`, `apogee` | m | altitudes au-dessus de la surface (orbite de référence de la série) |
| `inclination` | rad | inclinaison (la note donne les degrés) |
| `period` | s | période ; sans valeur publiée, calculée par `orbit-period-kepler-v1` |
| `mass` | kg | masse au lancement |
| `resolution` | m | meilleure résolution au sol publiée (capteurs d'imagerie) |
| `swath` | m | fauchée (scène du mode de la résolution retenue) ; satellites optiques sans valeur publiée : `optical-swath-detector-v1` |
| `night_imaging` | texte | `infrared` : voie infrarouge pour les prises de vue de nuit (lot P11.4) |
| `night_resolution` | m | résolution de nuit, calculée par `ir-night-resolution-v1` |
| `ocean_radar` | texte | `sar` : radar actif de recherche des navires (surveillance océanique, lot P11.4 bis) |
| `frequency` | Hz | fréquence du radar |
| `mission` | texte | `optical`, `sar`, `sigint`, `ir-early-warning`, `navigation`, `satcom` |

Table `[tle]` (non tracée) : requête des éléments orbitaux publics de CelesTrak : `group` (groupe GP, toute la constellation) ou `names` (noms d'objets, recherche par nom) ou `catnr` (numéros du catalogue NORAD), `note` facultative. Elle sert au script `storm/tools/space/storm-tle-telecharger.ps1` et, compilée dans la base depuis le format 26, au téléchargement de l'application.

**Éléments orbitaux (lots P11.2 et diffusion 2)** : les téléchargements de P sont copiés dans `orbits/AAAA-MM-JJ/<clé>.tle` (voir `orbits/README.md`, source `celestrak-gp-AAAA-MM-JJ`). Depuis le format 26, `storm-tools dbs-compile` ne les met plus dans la base : chaque système y garde sa requête CelesTrak et son orbite de référence (`perigee`, `apogee`, `inclination`, `planes` ; un système sans périgée ou sans inclinaison est refusé). L'application télécharge les éléments dans un fichier d'orbites de l'utilisateur ; `storm-tools dbs-orbits <storm-dbs> <date|latest> <sortie.tle>` écrit celui du développeur (`build.ps1 -Check`, variable `STORM_ORBITS`, tests). Un satellite sans élément vole sur l'orbite de référence de son système. Sans élément public au 27/11/2026 : CSO, SARah, CERES, KH-11 et quatre SAR-Lupe sur cinq.

## Traductions (lot ML1)

Le texte français des fichiers de données reste la référence (noms, notes, justifications). Les traductions sont rangées à part, dans `i18n/<langue>/` (`en`, `fr`, puis `de`, `it`, `es`) :

- **Noms** : un fichier par domaine (`platforms.toml`, `weapons.toml`, `munitions.toml`, `sensors.toml`, `comms.toml`, `engines.toml`, `orbats.toml`), une table par objet sous sa clé complète, avec `name` et `short_name` facultatif. Les configurations et groupes d'emport d'une plateforme prennent la clé de la plateforme suivie de `#loadout:<clé>` ou `#group:<clé>`. Un objet traduit en anglais l'est aussi en français (sinon l'interface française afficherait l'anglais). Les noms internationaux (T-90M, Rafale M) ne sont pas listés.

```toml
["dbs:weapon:mg-7-62-average"]
name = "Average 7.62 mm machine gun (model not published)"
```

- **Notes et justifications** : `i18n/<langue>/notes.toml`, une table par objet puis par chemin de valeur (`length`, `signature.rcs_front`, `store[dbs:munition:mk-82].count`), avec `note` et `why` et l'empreinte du texte français traduit (`note_fr`, `why_fr`, FNV-1a 64 bits en hexadécimal). Une note française modifiée depuis rend sa traduction périmée : signalée et non compilée.

```toml
["dbs:ground:2s19m2".in_service]
note = "2S19 in 1989; 2S19M2 produced since 2013"
note_fr = "…"
```

`dbs-check` refuse une clé ou un chemin inconnu, un nom traduit en anglais sans nom français, une traduction de note sans empreinte ; il compte les noms d'allure française traduits et les notes traduites par langue, et liste les noms d'allure française sans traduction anglaise et les traductions périmées (rapport de couverture et tableau de bord). La compilation (format 22) range les noms traduits, la provenance de chaque valeur (classe, source, modèle, comparable, notes par langue) et les sources citées du registre dans la base ; l'application les affiche dans la langue choisie, avec le panneau « Sources et justification » de la fiche d'unité.
