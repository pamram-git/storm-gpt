# storm-dbs — consignes du dépôt

Base de matériels de STORM (DBS, *Database STORM*), **reconstruite à partir de sources ouvertes** (lot P10). Projet personnel de P, dépôt privé. Le code (moteur, `storm-tools`) est dans `pamram-git/storm` ; ce dépôt ne contient que des données et leur documentation.

## Règles absolues (fiche P10, validée par P le 21/11/2026)
1. **Aucune valeur importée** (CMO, WinSPMBT ou toute base de jeu) : ni copie, ni valeur provisoire, ni colonne de comparaison, ni nom, code ou structure repris.
2. **Saisie à l'aveugle** : chercher la valeur dans les sources ouvertes sans consulter l'ancienne base. Comparaison seulement après, hors dépôt ; un écart se tranche par les sources, jamais en recopiant.
3. **Chaque valeur a une classe** : P (public, source citée), C (calculé par un modèle STORM, modèle et entrées cités), E (estimation par analogie avec un matériel comparable, justifiée), I (inconnu, absent). Seuil : P + C ≥ 95 % (abaissé de 97 % par P le 02/12/2026, à remonter plus tard : registre 14.29).
4. **Faits publics** repris tels quels ; **estimations non publiées** (SER, probabilités, dommages, détection, sonar, guerre électronique) toujours calculées (classe C).
5. **Grandeurs physiques en unités SI**, jamais d'échelle de jeu.
6. **Sources admises** : documents officiels et constructeurs, publications spécialisées, encyclopédies, presse de défense. **Exclues** : bases de jeux, forums, données sous licence restrictive.
7. Toute source citée est inscrite dans `sources/registre.toml` (identifiant, titre, éditeur, adresse, nature, date de consultation).

## Langues
- Noms de fichiers, clés et noms de champs : anglais, minuscules, tirets.
- Documentation, justifications : français (France).

## Organisation
Voir `README.md` et `schema/README.md` (schéma des fichiers), `schema/mcd.html` (modèle conceptuel).

## Travail
- **Toute nouvelle plateforme reçoit sa photo dans le même lot** (règle de P du 26/11/2026) : photo libre de Wikimedia Commons (domaine public, CC0, CC BY, CC BY-SA ou licence « Attribution » de Commons, acceptée par P le 27/11/2026 ; Open Government Licence britannique (OGL), avec crédit, acceptée par P le 04/12/2026 ; Licence Ouverte française (Etalab), avec crédit, acceptée par P le 17/12/2026 ; jamais NC ni ND), recadrée en 16:9, 480 × 270 en WebP, dans `images/<domaine>/<clé>.webp`, avec son bloc `[image]` (titre, auteur, licence, page). Outils : `storm/tools/images/`. Sans photo libre trouvée, la plateforme est inscrite au registre des points restants.
- **Toute nouvelle plateforme reçoit sa description dans le même lot** (règle de P du 27/11/2026, applicable dès que le format du lot ML2 est en place) : texte d information générale de 2 000 caractères au plus, original, écrit à partir de sources admises, dans le bloc `[description]` du fichier de la plateforme (une sous-clé par langue, sources inscrites au registre). Fiche `lots\ML-multilingue.md` du projet.
- **Tout nom saisi en français reçoit sa traduction dans le même lot** (lot ML1, 01/12/2026) : nom anglais et nom français dans `i18n/en/` et `i18n/fr/` (format dans `schema/README.md`) ; `dbs-check` liste les noms d'allure française sans traduction anglaise.
- **Toute note ou justification ajoutée ou modifiée reçoit sa traduction anglaise dans le même lot** (lot ML1.6, 01/12/2026) : entrée de `i18n/en/notes.toml` avec l'empreinte du texte français (`note_fr`, `why_fr`, FNV-1a 64 bits) ; une note recalculée par `dbs-compute` dont le texte change est à retraduire. `dbs-check` liste les traductions périmées, qui ne sont pas compilées.
- **Après tout ajout ou remplacement de photo** (règle de P, conversations du 24 et du 27/11/2026) : régénérer `reports/` (`dbs-credits`, `dbs-dashboard`, `dbs-coverage`) et le pousser ; copier sur pCloud `STORM\database\tableau-de-bord-dbs.html` (+ copie datée) **et** le dossier `STORM\database\images\` régénéré par `storm-tools dbs-images` (sinon le tableau de bord pCloud affiche des fiches sans photo) ; contrôler les empreintes. Si les données compilées changent, recopier `storm-base-osint.bin` dans `storm/data/base/`. Les images à côté des exécutables sont réexportées par `build.cmd` (étape 5).
- Un commit par lot de matériels, message en anglais, sources consultées listées dans le corps du commit.
- Avant chaque commit : `storm-tools` (dépôt `storm`) vérifie le dépôt (schéma, références, unités) et régénère `reports/`.
