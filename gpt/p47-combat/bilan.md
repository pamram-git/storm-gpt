# STORM — bilan P47, règles de combat du jeu

Branche de départ `gpt/p47-combat`, moteur v0.0.237. Le scénario d’observation TA‑08 bis et la base compilée sont identiques à ceux de cette branche. Les seuils ajoutés sont des règles d’équilibre de STORM.

## Causes et corrections

| Point | Constat dans le moteur | Correction de jeu |
|---|---|---|
| Répartition du tir direct | L’ordre stable des unités donnait à plusieurs tireurs le même premier choix. La sélection ignorait les projectiles déjà partis et ceux tirés plus tôt dans la même passe. | Une unité cherche une autre cible si un missile ami de tir direct la vise déjà ou si deux tireurs amis y envoient déjà des projectiles. Le calcul se base sur les identifiants des unités. Un ordre d’attaque explicite garde la priorité. |
| Guidage antichar | La cadence du tube permettait de lancer un autre missile alors que le premier était en vol. | Un tireur attend la fin du guidage avant de lancer un deuxième missile qu’il doit guider, en tir automatique comme sur ordre. Les missiles autonomes gardent leur cadence. |
| Riposte des véhicules | Le moteur essayait le premier type de munition disponible, puis écartait l’arme si ce type ne franchissait pas le seuil contre le blindage présenté. | La sélection essaie les munitions disponibles dans l’ordre prévu jusqu’à en trouver une adaptée. La ligne de vue, la distance, les règles d’engagement et le seuil de toucher continuent de s’appliquer. |
| Rafales au sol | Le classement pouvait faire passer un véhicule léger proche devant un blindé. Les cycles très courts permettaient de répéter les rafales sur le même véhicule. | Les chars puis les véhicules de combat ou de transport prennent la priorité à portée. Le canon automatique ou la mitrailleuse de tir direct au sol espace automatiquement ses rafales de 15 secondes au minimum, soit au plus quatre par minute et par arme. |
| Munitions rôdeuses | La frappe planifiée pouvait passer directement par la visée sur contact ou unité. Une zone compatible avec la mer et la terre pouvait aussi conserver son domaine maritime après la sélection. Au terme d’une recherche, la munition repassait dans le guidage générique et pouvait manquer la cible sélectionnée. L’identification pouvait aussi devenir impossible même lors d’un survol rapproché. | Une mission de frappe circulaire peut envoyer la munition chercher dans la zone. La recherche permet l’identification sur un passage proche et oublie une cible qui sort du cercle. Le moteur détermine le domaine de la cible au moment de la sélection. Le plongeon suit cette cible sur le budget de vol restant. L’arrivée et les dégâts restent deux événements distincts. |
| Canons antiaériens terrestres | La vérification tardive comparait principalement la distance horizontale à la portée maximale. Les cycles courts autorisaient des tirs rapprochés contre une même piste. | Le canon emploie la plus courte de la portée de la base et de 3 km en distance oblique. Le moteur revérifie cette enveloppe au départ de chaque rafale et impose une pause minimale de cinq secondes. |

La sauvegarde reste au format 68. Le moteur s’appuie sur les projectiles en vol et les délais de tir déjà sauvegardés.

## Vérifications

- `cargo test --release --locked -p storm-core p47_` passe avec les six tests de régression P47 (profil release local, optimisation du seul paquet `storm-core` désactivée pour la compilation des tests).
- Les tests existants de règles d’engagement, d’arrêt pour tirer, de perte de guidage dans la fumée et de canon antiaérien contre un drone lent passent.
- `cargo clippy --release --locked --all-targets -- -D warnings` passe.
- `python3 tools/manual/check_annex.py` confirme la concordance de l’annexe A. Les sections 4.3, 6.3 et 6.4 ont été mises à jour en français et en anglais.
- `storm bench 2000 600` conserve `212722c3450212c3`, l’empreinte attendue. Cette exécution ne déclenche pas les règles de tir terrestre modifiées.

## TA‑08 bis à T+360 min

Exécution sans interface avec 361 minutes demandées, `STORM_SHOTS=1` et `STORM_LOG=1`. Les coups au but des munitions rôdeuses sont comptés dans le journal détaillé. Une destruction consécutive au même impact ne compte pas une seconde fois. La colonne Gepard compte les départs enregistrés par le moteur, soit les unités débitées de sa dotation. La riposte CV90 compte les tirs sur les deux compagnies de l’assaut.

| Graine | Vainqueur | Points bleus | Points rouges | CV90 perdus (sur 14) | Refleks tirés | Tirs CV90 sur l’assaut | Coups au but Hero / Harop / Lancet | Tirs Gepard | Empreinte |
|---|---|---:|---:|---:|---:|---:|---:|---:|---|---:|
| 8301 | Nul | 0 | 2 | 14 | 39 | 0 | 0 / 1 / 0 | 750 | `10f6dda69eb1af73` |
| 8302 | Nul | 0 | 2 | 14 | 24 | 0 | 1 / 1 / 0 | 274 | `91b310438677a0da` |
| 8303 | Nul | 0 | 2 | 14 | 32 | 0 | 0 / 1 / 0 | 149 | `70de4ec32f382a9b` |
| 8304 | Bleu | 6 | 2 | 14 | 41 | 0 | 1 / 0 / 0 | 136 | `084d620d3c22cbad` |
| 8305 | Bleu | 6 | 2 | 14 | 22 | 0 | 0 / 0 / 0 | 789 | `c64f7309e3bb3790` |

Pour la graine 8301, les tirs de Refleks se répartissent sur **14 cibles distinctes**. Le journal relève aussi 21 rafales explosives des CV90 sur les véhicules de soutien cités dans le brief. La compagnie CV90 est perdue dans les cinq parties sans aucun tir sur les deux compagnies de l’assaut. Lors du relevé de diagnostic à T+181 sur la graine 8301, les CV90 survivants étaient à plus de 3 km des deux compagnies de l’assaut. Leur canon porte à 2 km dans la base du jeu. Le test ciblé couvre la riposte lorsqu’une cible compatible est à portée et en vue.

Les scénarios qui déclenchent un tir terrestre modifié ou une recherche de munition rôdeuse sont susceptibles de produire une nouvelle empreinte, dont TA‑08 bis. Les références de `build.ps1` ont été conservées. Les autres scénarios de référence et les empreintes Windows restent à relever à l’intégration.
