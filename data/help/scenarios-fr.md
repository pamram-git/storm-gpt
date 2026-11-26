# Créer un scénario

Un scénario STORM est un fichier texte (TOML) qui décrit le théâtre au moment où la simulation commence : la date, la météo, les forces des deux camps, ce que chacun doit obtenir et qui commande le camp adverse. On le prépare dans l'**éditeur de scénario** (menu Éditeurs), ou à la main dans un éditeur de texte.

## En cinq minutes

1. **Éditeurs → Éditeur de scénario.** La fenêtre s'ouvre sur un scénario vierge. Pour partir d'un exemple, onglet *Fichier* → « Partir d'un scénario… » → une copie d'un scénario intégré.
2. **Général** : donnez un nom, une courte description (elle apparaît dans l'accueil et le briefing), la date et l'heure UTC de départ, puis la météo.
3. **Forces** : « Ajouter » une unité, tapez quelques lettres dans « chercher dans la base… » (par exemple *F-16*, *Visby*, *Leopard*), choisissez la plateforme, réglez le camp, puis « Sur la carte » et cliquez sa position sur la carte. Recommencez pour le camp rouge.
4. **Commandement** : mettez le camp rouge sous les ordres de l'IA (doctrine, profil, niveau), sinon il se contente d'exécuter ce que le scénario lui fait faire.
5. **Fichier** : « Vérifier » (le scénario se construit-il ? combien d'unités ?), « Enregistrer », puis « Essayer » : une nouvelle simulation démarre sur votre scénario, en pause, avec son briefing.

Le scénario enregistré apparaît ensuite dans l'accueil, rubrique *Vos scénarios*.

## Les onglets de l'éditeur

### Général

- **Nom**, **description** : affichés dans l'accueil, le briefing et le bandeau d'exercice.
- **Date**, **heure (UTC)** : début de l'horloge simulée. La position du soleil et de la lune, la nuit, la température de la mer en découlent.
- **Graine du hasard** : deux simulations avec la même graine et les mêmes ordres se déroulent exactement de la même façon ; changez-la pour obtenir d'autres tirages.
- **Météo** : vent (direction d'où il vient, force en nœuds), nébulosité en huitièmes, base des nuages, visibilité, température, précipitations. Elle agit sur les capteurs (radar, infrarouge, vue), le vol et la mer.
- **Fin du scénario** (facultative) : une heure de fin (« Fixer une heure de fin » propose 12 h après le début), et des fins sur événement :
  - **objectifs tranchés** : tous les objectifs du camp choisi (bleu, rouge, l'un des camps, les deux) sont atteints ou manqués pour de bon ;
  - **écart de score** : un camp mène de tant de points ;
  - **pertes** : un camp a perdu tel pourcentage de ses unités (de toutes, ou d'un milieu) ;
  - **sans tir** : aucun tir depuis tant d'heures, décompté à partir du premier tir.

  La première fin atteinte arrête le temps, affiche un bandeau et ouvre le débriefing avec le verdict (victoire décisive, victoire, match nul). « Continuer quand même » laisse la simulation repartir ; le verdict reste celui de la fin. « Tenir », « interdire » et « protéger » ne se tranchent qu'à la fin : jusque-là ils restent « en cours ». Sans aucune fin, la simulation s'arrête après la durée maximale des Options (96 h par défaut).

### Forces

**Unités** (avions, hélicoptères, navires, sous-marins, véhicules isolés, sites) :

- **Plateforme** : cherchée dans la base de matériels par son nom ou sa classe. La clé (`dbs:ship:509`) s'inscrit d'elle-même.
- **Camp** : bleu (le joueur) ou rouge.
- **Nombre** : 4 chasseurs identiques s'appellent alors « Sokol 1 » à « Sokol 4 ».
- **Base de départ** (avions) : l'appareil part de cette base aérienne, définie plus bas. Sinon, **position** prise sur la carte : un avion y est déjà en vol.
- **Altitude** (avions), **immersion** (sous-marins), **vitesse** en nœuds.
- **Destination** : point vers lequel l'unité se dirige au départ (« Sur la carte »).
- **Départ après** : délai en minutes avant que l'unité ne se mette en route (une seconde vague, par exemple).
- **ROE** : libres, restreintes (par défaut), tenues. **Émissions** : silence, navigation, radars, actif. **Emport** : une partie du nom d'un emport de la base, pour choisir l'armement d'un avion (sinon celui qui a le plus d'armes guidées).

**Formations terrestres** : une compagnie ou un bataillon réel de la base, avec tous ses véhicules. Cherchez-la par son nom ou le code de sa nation (*PL*, *RU*…), placez sa tête sur la carte, donnez son orientation (ses véhicules se rangent derrière), une destination, une vitesse et un départ différé si besoin.

**Bases aériennes** : nom, position, altitude du terrain. Les avions qui en partent les citent comme base de départ.

### Objectifs

Ce que chaque camp doit obtenir, jugé par l'arbitre à chaque instant et compté au débriefing :

| Type | Atteint quand… | À renseigner |
|---|---|---|
| tenir | aucune unité terrestre ennemie dans la zone | zone |
| prendre | vos unités terrestres sont dans la zone et l'ennemi n'y est plus | zone |
| interdire | aucune unité ennemie des milieux choisis dans la zone | zone, milieux |
| détruire | les unités ennemies visées de la zone sont détruites | zone |
| protéger | les unités cochées sont toujours en vie | unités |
| durer | le temps est écoulé | échéance en minutes |

La **zone** se trace sur la carte : appuyez au centre, glissez pour le rayon, relâchez. La **valeur** pèse dans le score du débriefing ; la **phase** permet d'enchaîner des objectifs (phase 1, puis 2…).

### Missions

Des ordres permanents donnés dès le départ à des unités nommées, comme le joueur le fait en jeu avec la fenêtre Missions : patrouille aérienne, balayage, frappe (cibles de surface ou terrestres), escorte (d'une autre mission), suppression des défenses, patrouille de surface ou anti-sous-marine, attaque ou défense d'une zone terrestre, freinage (avec une zone de repli), reconnaissance. Tracez la zone, cochez les unités du camp ; l'altitude se règle pour les missions aériennes.

L'IA crée elle-même ses missions si elle commande un camp : les missions du scénario servent surtout au camp rouge scripté et à préparer le camp bleu.

### Commandement

- **Bleu** : le joueur, ou l'IA (pour regarder deux IA s'affronter).
- **Rouge** : *scripté* (il suit les destinations, départs et missions du scénario) ou **IA** :
  - doctrine *OTAN* ou *Russie* ;
  - profil *prudent*, *agressif*, *méthodique* ou *opportuniste* ;
  - niveau *recrue*, *vétéran* ou *expert*.
- **Délais d'ordres** du scénario : aucun, simplifiés (temps de transmission), réalistes (plus le temps de réaction de l'échelon). Le joueur peut les remplacer dans Options → Réalisme.

### Fichier

- **Nom du fichier** : enregistré dans le dossier des scénarios (indiqué sous le nom), extension `.toml`.
- **Vérifier** : construit le scénario avec la base de matériels et dit combien d'unités il compte, ou ce qui ne va pas (plateforme introuvable, zone manquante…).
- **Enregistrer** écrit le fichier même s'il ne se construit pas encore : le travail n'est pas perdu.
- **Essayer** : nouvelle simulation sur ce fichier (enregistrez d'abord).

## Conseils

- Commencez petit : quelques unités de chaque côté, un objectif, puis enrichissez en essayant souvent.
- Un camp rouge sans IA ni ordres reste immobile : donnez-lui des destinations, des missions, ou confiez-le à l'IA.
- Les avions tiennent mieux leur rôle avec une mission (patrouille, frappe) qu'avec une simple destination.
- Les sites fixes (radars, batteries, postes de commandement) sont des unités comme les autres : cherchez-les par leur nom (*SNAR-10*, *S-400*…).
- Pour voir ce que fait l'IA pendant l'essai : Ctrl+Maj+A (mode Ares, avec son code d'accès), puis la fenêtre Décisions de l'IA ; au débriefing, l'onglet *Intentions de l'IA* montre toutes ses décisions.

## Ce que l'éditeur ne fait pas encore

Quelques éléments du format ne se règlent qu'à la main dans le fichier (ils sont conservés quand on ouvre et réenregistre un scénario) :

- les **routes** de patrouille nommées (`[[route]]`, citées par `patrol` dans une unité) ;
- les **zones météo** qui évoluent pendant la simulation (`[[weather.zone]]`) ;
- le **renseignement initial** de l'IA (`[[ai.intel]]` : ce qu'elle croit savoir de l'ennemi au départ) ;
- les **batteries** de défense aérienne (`[[battery]]`) et les **postes de commandement** (`post` dans `[[command]]`) ;
- le remplacement de véhicules dans une formation (`replace`).

Les commentaires écrits à la main dans un fichier (lignes commençant par `#`) ne sont pas repris quand l'éditeur le réenregistre.

## Le fichier, pour aller plus loin

L'éditeur produit un fichier comme celui-ci, que l'on peut aussi écrire ou retoucher à la main :

```toml
[scenario]
name = "Patrouille au large de Gotland"
description = "Une corvette suédoise face à deux chasseurs russes"
start = "2027-06-15T06:00:00Z"
seed = 1

[end]
hours = 6            # ou at = "2027-06-15T12:00:00Z"
score_margin = 10    # facultatif ; aussi objectives, attrition_pct, attrition_domains, quiet_hours

[weather]
wind_from = 270.0
wind_kt = 10.0
cloud_cover = 0.3
visibility_km = 20.0
temperature_c = 15.0

[[base]]
name = "Chkalovsk"
lat = 54.766
lon = 20.397
elevation_m = 40.0

[[unit]]
name = "Visby"
platform = "dbs:ship:509"
side = "blue"
lat = 55.6
lon = 17.4
speed_kt = 16.0

[[unit]]
name = "Sokol"
platform = "dbs:aircraft:268"
side = "red"
count = 2
base = "Chkalovsk"
alt_m = 8000.0

[[ai]]
side = "red"
doctrine = "russie"
profile = "prudent"
difficulty = "veteran"

[[objective]]
side = "blue"
name = "Survivre"
kind = "proteger"
units = ["Visby"]
value = 10.0
```

Les scénarios intégrés (`data/scenarios/` dans le dépôt) sont commentés et montrent toutes les possibilités, y compris celles que l'éditeur ne règle pas encore.
