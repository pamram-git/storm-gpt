# STORM — consignes communes aux quatre lots « blocages »

## Cadre
STORM est un **jeu** de stratégie militaire solo, projet personnel, dans la lignée des jeux de guerre sur ordinateur. Le travail consiste surtout à remplir des **fiches encyclopédiques** de matériels à partir de sources publiques (dimensions, masses, vitesses, équipement cité). On ne cherche **aucune optimisation de systèmes réels** ; les règles du moteur sont des simplifications de jeu assumées.

Si un point te pose problème, ne le contourne pas : passe au suivant et note-le dans le bilan avec la raison.

## Avant de commencer
**Vérifie que tu as un accès au web.** Au lot P37b, les pages publiques répondaient 403 et les valeurs n'ont pas pu être sourcées. Essaie d'ouvrir une page Wikipédia. Sans accès, arrête les parties « fiches », dis-le tout de suite, et traite seulement les points de moteur ou de manuel. **N'écris jamais une valeur de mémoire.**

## Dépôt
- `pamram-git/storm-gpt`, copie de travail de `pamram-git/storm`. Base de départ : branche `gpt/blocages`.
- La base de matériels est un autre dépôt, `storm-dbs`. Une copie complète, sans les images ni les rapports, est dans `gpt/blocages/storm-dbs/`. **C'est elle que tu modifies** ; elle sera reportée à l'intégration.
- Lis `CLAUDE.md` (racine), `gpt/blocages/storm-dbs/CLAUDE.md` et `gpt/blocages/storm-dbs/schema/README.md`.
- Ne fusionne rien, ne change ni la version, ni `build.ps1`, ni `data/base/storm-base-osint.bin`.
- Code et messages de commit en anglais ; notes et bilans en français de France.

## Règles des fiches
1. Aucune valeur reprise d'un jeu, d'une base de jeu ou d'un forum. Sources admises : armées, constructeurs, presse de défense, encyclopédies.
2. Chaque valeur porte sa classe : **P** (publiée, `source` obligatoire), **E** (analogie, `like` et `why` obligatoires), **C** (calculée par l'outil, jamais saisie à la main). Une valeur introuvable reste absente.
3. Préfère P. N'utilise E que pour un champ nécessaire au jeu, avec un matériel comparable déjà en base.
4. Unités SI : m, kg, m/s, s, W, N.
5. Sources contradictoires : garde la plus solide et cite l'autre dans `note`.
6. Toute source nouvelle est inscrite dans `sources/registre.toml` (`id`, `title`, `publisher`, `url`, `kind`, `consulted`, `lang`). Cherche d'abord si elle y est déjà. Date de consultation : le jour où tu as réellement ouvert la page.
7. `nations` : seulement les pays où une source confirme le service actuel.
8. Relie capteurs, armes, munitions, moteurs et radios par leur clé. Vérifie que la clé existe ; sinon crée la fiche du composant, avec les mêmes règles.
9. Ne modifie pas une fiche existante sans que le point le demande.
10. Description `[description]` en anglais et en français, texte original de 2 000 caractères au plus par langue, avec `sources` et `updated`. Ne recopie pas de phrases des sources.
11. Noms français : traduction dans `i18n/en/` **et** `i18n/fr/`.
12. Notes françaises (`note`, `why`) : traduction dans `i18n/en/notes.toml`. L'outil ci-dessous en prépare le squelette avec les empreintes.
13. Photo : n'ajoute **pas** de bloc `[image]` (le fichier manquerait). Donne dans le bilan l'adresse d'une photo libre de Wikimedia Commons, avec auteur et licence (domaine public, CC0, CC BY, CC BY-SA ; jamais NC ni ND).

## Ordre de travail pour une fiche
1. Composants manquants, puis la fiche, sur le modèle de la fiche indiquée.
2. `sh gpt/blocages/outils/controle.sh --calcul` : calcule les valeurs de classe C.
3. `python3 gpt/blocages/outils/notes_a_traduire.py <fiche> <clé complète>` : squelette des traductions, à compléter dans `notes.toml`. À faire après le calcul, car il ajoute des notes. Relève aussi les fiches existantes que le calcul aurait modifiées.
4. `sh gpt/blocages/outils/controle.sh` : doit afficher « aucune » erreur, aucune traduction périmée et autant de notes traduites que de notes.

`dbs-compute` peut modifier des fiches existantes (moyennes de famille). C'est normal : garde ces changements dans un commit séparé et cite les fichiers dans le bilan.

## Modèle du bilan
Pour chaque point :
- état : fait, partiel, non fait (raison) ;
- fichiers créés ou modifiés ;
- valeurs de classe E, avec leur analogie ;
- champs importants laissés vides ;
- contradictions entre sources, et choix ;
- photo proposée (adresse, auteur, licence).

Puis, pour le lot : sources ajoutées, résultat de `controle.sh`, fichiers modifiés par le calcul, tests et banc pour les points de moteur, décisions à prendre par P.
