# STORM — points bloqués à confier à GPT (27/12/2026)

L'onglet « Blocages » de la feuille de route contenait encore **40 points ouverts**. Trois agents les ont évalués (état réel dans les dépôts, valeur pour la simulation, faisabilité). Ils sont rangés ici en quatre lots de 10.

## Priorités
L'ordre suit d'abord la valeur (théâtre Baltique, trous de capacité), puis l'effort et le risque. Les fiches qui partagent des composants restent ensemble : quelques points passent donc avant d'autres mieux notés.

Effort : S variante, M fiche neuve, L fiche avec composants à créer ou travail de moteur.

### Lot 1 — Trous de capacité du théâtre Baltique

| Rang | Point | Sujet | Valeur (0 à 5) | Effort | Risque sur les sources |
|---|---|---|---|---|---|
| 1 | B1 | Tornado IDS | 4 | L | faible |
| 2 | B2 | Tornado ECR | 5 | S | moyen |
| 3 | B3 | Tigre UHT | 4 | M | faible |
| 4 | B5 | NH90 Sea Tiger | 5 | M | moyen |
| 5 | B6 | Sea Lynx Mk 88A | 4 | M | moyen |
| 6 | B7 | Heron TP | 4 | M | moyen |
| 7 | R11 | Parchim II (projet 1331M) | 5 | M | moyen |
| 8 | R9 | Tarantul III (projet 1241.1M) | 4 | M | faible |
| 9 | R8 | Nanuchka III (projet 1234.1) | 4 | L | faible |
| 10 | B21 | Emploi des drones FPV (moteur) | 4 | L | sans objet |

### Lot 2 — Compléments utiles et rapides

| Rang | Point | Sujet | Valeur (0 à 5) | Effort | Risque sur les sources |
|---|---|---|---|---|---|
| 11 | B9 | NH90 Sea Lion | 3 | S | moyen |
| 12 | B4 | H145M LKH | 2 | S | moyen |
| 13 | B10 | H145M LUH SOF | 1 | S | faible |
| 14 | B8 | CH-53G/GS/GA | 3 | M | faible |
| 15 | B13 | KZO | 3 | M | moyen |
| 16 | D43 | Hero-120 | 3 | M | faible |
| 17 | D44 | Harop | 3 | M | moyen |
| 18 | R10 | Grisha V (projet 1124M) | 3 | L | faible |
| 19 | R13 | Raptor (projet 03160) | 3 | M | faible |
| 20 | B14 | Manuel vol. 2, § 6.3 « Suivre un tir » | 2 | M | sans objet |

### Lot 3 — Séries terrestre et sous-marine

| Rang | Point | Sujet | Valeur (0 à 5) | Effort | Risque sur les sources |
|---|---|---|---|---|---|
| 21 | C5 | Équipe 9K111 Fagot | 2 | M | faible |
| 22 | C6 | Équipe 9K113 Konkurs | 2 | M | faible |
| 23 | C1 | Équipe Carl Gustaf | 2 | S | faible |
| 24 | C2 | Équipe AT4 | 1 | S | faible |
| 25 | D45 | Spike Firefly | 2 | M | faible |
| 26 | R12 | Bora (projet 1239) | 2 | L | faible |
| 27 | R14 | Grachonok (projet 21980) | 2 | M | moyen |
| 28 | R6 | Lada (projet 677) | 2 | M | moyen |
| 29 | C8 | Spike NLOS (lanceur terrestre) | 2 | L | moyen |
| 30 | B11 | Global 6000 PEGASUS | 3 | M | fort |

### Lot 4 — Faible priorité et recontrôles

| Rang | Point | Sujet | Valeur (0 à 5) | Effort | Risque sur les sources |
|---|---|---|---|---|---|
| 31 | C3 | Équipe M72 LAW | 1 | M | faible |
| 32 | C4 | Équipe RGW 90 | 2 | M | faible |
| 33 | C7 | Équipe MILAN | 1 | M | faible |
| 34 | B12 | LUNA NG | 3 | M | fort |
| 35 | R7 | Buyan (projet 21630) | 1 | S | faible |
| 36 | R2 | Oscar II (projet 949A) | 1 | L | faible |
| 37 | D13 | Katran (drone de surface) | 2 | M | fort |
| 38 | D17 | Morok | 1 | M | fort |
| 39 | D29 | Toloka (drone sous-marin) | 1 | M | fort |
| 40 | B19 | Sept photos libres manquantes | 1 | S | fort |

## Contenu
- `CONSIGNES-COMMUNES.md` : règles valables pour les quatre lots.
- `prompt-lot-1.md` à `prompt-lot-4.md` : un prompt par lot.
- `donnees-p/` : valeurs déjà relevées par P (NH90 Sea Lion, Hero-120, Harop, Spike Firefly).
- `storm-dbs/` : copie de la base (commit 521a7e1), sans images ni rapports.
- `outils/` : contrôle de la base et préparation des traductions.

## Message à donner à GPT
Remplacer N par le numéro du lot.

> Dépôt `pamram-git/storm-gpt`, branche `gpt/blocages`. Lis `gpt/blocages/CONSIGNES-COMMUNES.md`, puis exécute `gpt/blocages/prompt-lot-N.md`. Vérifie d'abord que tu as accès au web. Livre sur la branche `gpt/blocages-lotN` avec le bilan demandé.

**L'accès à Internet doit être activé dans l'environnement de GPT/Codex.** Au lot P37b, il était refusé (erreur 403) et les fiches n'ont pas pu être sourcées.

Donner un lot à la fois, dans l'ordre : le lot 2 repart du lot 1, et ainsi de suite.

## Retour vers Claude
Donner à Claude le nom de la branche. Il relit les sources, reporte les fiches dans `storm-dbs`, ajoute les photos, recompile la base et relève les empreintes.
