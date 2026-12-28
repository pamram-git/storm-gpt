## 2.5 Tactiques et réflexes des équipages

Les équipages agissent d'eux-mêmes, sans attendre vos ordres, dans deux familles de comportements :

- les **réflexes** (esquive d'un missile, leurres, retour sans munitions), communs à tous les domaines ;
- les **tactiques aériennes** (tir puis dégagement, mise en faisceau, émissions selon la menace, profil d'attaque), propres aux avions.

Deux **règles de jeu aériennes**, inactives par défaut, complètent ces tactiques (2.5.9).

Ils valent pour les unités de tous les camps, les vôtres comme celles de l'IA, et s'appuient sur ce que sait le camp (son image tactique), sauf l'alerte du détecteur de radar et du détecteur d'approche de missile, qui renseigne directement l'équipage visé.

### 2.5.1 Réglages

| Réglage | Où | Portée |
|---|---|---|
| Réflexes de mes unités | Options › Réalisme (fixé au lancement de la simulation) | tous les réflexes de votre camp ; sans effet sur les tactiques aériennes |
| Tactiques aériennes du camp | fenêtre Doctrine et ROE, rubrique « Tactiques aériennes » : actif, inactif, défaut (actif) | chaque tactique, pour tout le camp |
| Tactiques d'un aéronef | fiche d'unité, rubrique « Tactiques aériennes » : hérité, actif, inactif | chaque tactique, pour cet aéronef ; l'emporte sur le réglage du camp |
| Règles de jeu aériennes | fenêtre Doctrine et ROE, rubrique « Tactiques aériennes » (sous la note des règles de jeu), et fiche d'unité : actif, inactif, défaut (inactif) | chaque règle, pour le camp ou l'aéronef (2.5.9) |
| Scénario | table `[[air_tactics]]` : `side`, `unit` (facultatif), `crank`, `notch`, `emcon`, `profile`, `radar_battery`, `plan_first` | idem |

« Comportements des équipages du camp, actifs par défaut ; le réglage propre d'un aéronef (fiche d'unité) l'emporte sur celui du camp. Indépendants de l'option « Réflexes de mes unités ». »

:::attention
Les réflexes et les tactiques aériennes sont deux réglages distincts. Désactiver les réflexes dans les options de réalisme coupe l'esquive des missiles, le retour sans munitions, le dégagement devant une torpille et les fumigènes, mais pas les quatre tactiques aériennes : celles-ci ne suivent que leur réglage de camp et d'avion.
:::

### 2.5.2 Esquive et leurres

:::fiche Esquive d'un missile
**Déclenchement** : un missile se dirige vers l'avion (il l'a accroché, ou il vise le contact qui le représente) et entre dans la portée d'alerte : 25 km pour un missile à guidage radar (détecteur de radar), 8 km pour un missile infrarouge ou optique (détecteur d'approche).
**Ce que fait l'unité** : virage serré pour mettre le missile par son travers (du côté le plus proche de son cap), au facteur de charge structural, à pleine postcombustion ; contre un missile radar, il plonge en plus de 2 000 m (pas sous 300 m). Au bout de 60 s ou dès que le missile a disparu, il remonte à son altitude précédente et reprend sa patrouille ou son transit ; s'il est alors au bingo, il rentre. Une esquive est menée à son terme avant le bingo.
**Valeurs** :

| Grandeur | Valeur |
|---|---|
| Alerte missile radar | 25 km |
| Alerte missile infrarouge ou optique | 8 km |
| Plongée contre un missile radar | 2 000 m, plancher 300 m |
| Durée | 60 s ou fin du missile |
| Puissance | postcombustion ; plein gaz sec seulement si le carburant est sous 1,5 fois le bingo |

**Réglage** : Options › Réalisme › Réflexes de mes unités.
**IA** : identique.
**Journal** : tâche « esquive un missile » ; Raisonnement de l'unité « Esquive un missile : virage serré à pleine vitesse. »
**Limites** : l'esquive ne choisit pas entre plusieurs missiles : elle répond au premier. Ses virages sont bornés par la portance et la structure, pas par la poussée : l'avion y perd de la vitesse et de l'altitude.
:::

Exemple : un F-16 à 6 000 m et 250 m/s, alerté d'un missile radar à 22 km, vire à 9 g (environ 20°/s) pour le mettre par son travers, allume la postcombustion et plonge vers 4 000 m. Le missile, qui vient de le perdre dans le creux Doppler s'il regarde vers le bas, doit encore le retrouver ; une minute plus tard, le F-16 remonte à 6 000 m et reprend sa route.

:::fiche Leurres automatiques
**Déclenchement** : un missile à autodirecteur a accroché l'avion. Un autodirecteur radar est toujours entendu par le détecteur de radar ; un autodirecteur infrarouge n'est signalé qu'à 5 km.
**Ce que fait l'unité** : il déploie son leurre remorqué dès l'accrochage par un radar (une fois), puis largue paillettes (contre un radar) ou leurres infrarouges (contre un autodirecteur infrarouge) quand le missile est à moins de 6 s, au rythme de son lance-leurres et tant qu'il en reste. Chaque leurre dans le champ de l'autodirecteur peut le séduire.
**Valeurs** : leurres aériens (hypothèses STORM) :

| Leurre | Montée en puissance | Durée | Puissance |
|---|---|---|---|
| Paillettes | 1 s | 20 s | 50 m² de surface équivalente radar (valeur absolue) |
| Leurre infrarouge | 0,3 s | 5 s (il tombe de 15 m/s) | 3 fois la signature de l'avion |
| Leurre remorqué | immédiate | tout le vol, 100 m derrière l'avion | 4 fois la signature de l'avion |

Probabilité qu'un leurre séduise l'autodirecteur : S_leurre / (S_leurre + D × S_cible), avec un pouvoir de discrimination D de 3 pour un autodirecteur radar actif, 2 pour un semi-actif ou un infrarouge. Un leurre s'affaiblit sur la seconde moitié de sa vie.
**Réglage** : automatique (il faut que l'avion emporte des leurres).
**IA** : identique.
**Journal** : « {0} largue des paillettes », « {0} largue des leurres IR », « {0} largue son leurre remorqué » ; « {0} de {1} détourné par un leurre » ; perte du missile « leurré ».
**Limites** : la réjection Doppler, cinématique ou bicolore des autodirecteurs modernes n'est pas modélisée une à une : elle est résumée par le pouvoir de discrimination. Un missile séduit par le leurre remorqué peut encore tuer l'avion, 100 m plus loin, si sa charge est assez puissante (rayon létal d'environ 4 m par racine cubique de la masse d'explosif en kg : 10,5 m pour 18 kg).
:::

Exemple : un Rafale vu de face présente 2,45 m² (donnée de la base). Contre un autodirecteur radar actif, une gerbe de paillettes à pleine puissance l'emporte avec une probabilité de 50 / (50 + 3 × 2,45) ≈ 0,87. Les paillettes étant une surface absolue, elles protègent d'autant mieux que l'avion est discret. Un leurre infrarouge, à 3 fois la signature contre une discrimination de 2, l'emporte avec 3 / 5 = 0,6.

:::fiche Retour sans munitions (Winchester)
**Déclenchement** : un avion en patrouille, en balayage ou en escorte qui emportait des munitions air-air n'en a plus.
**Ce que fait l'unité** : il rentre à sa base.
**Valeurs** : sans objet.
**Réglage** : Options › Réalisme › Réflexes de mes unités.
**IA** : identique.
**Journal** : tâche « retour à la base ».
**Limites** : une frappe rentre de même quand elle n'a plus de munition contre ses domaines (2.3.2).
:::

### 2.5.3 Le guidage des missiles air-air et le creux Doppler

Deux règles physiques, communes à tous les camps, donnent leur sens au crank et au notch.

:::attention
Un missile air-air tiré par un avion sur un contact, et un missile sol-air ou mer-air à guidage radar tiré sur un contact aérien, suivent la **règle forfaitaire** (2.8.2) : guidés vers l'avion derrière le contact, ils ne sont ni leurrés ni perdus dans le creux Doppler, et leur issue est tirée au sort d'un coup. Les règles détaillées de ce sous-chapitre (leurres, creux Doppler, soutien par le radar du tireur) valent pour les autres tirs. Le crank, le notch et l'esquive restent utiles : ils changent la géométrie du tir et l'énergie qu'il reste au missile.
:::

:::fiche Soutien d'un missile par le radar du tireur
**Déclenchement** : un avion a tiré un missile air-air qui a encore besoin de lui : semi-actif jusqu'à l'impact, actif jusqu'à l'accrochage de son autodirecteur, guidé par commande toujours.
**Ce que fait l'unité** : le missile ne reçoit ses mises à jour (et un semi-actif son illumination) que tant que le radar air du tireur est allumé, garde la cible dans la limite de son antenne et dans sa portée, et — pour un radar Doppler qui regarde vers le bas — ne la perd pas dans le creux Doppler. Sinon, le missile vole vers le dernier point reçu et son autodirecteur cherche là.
**Valeurs** : limite d'antenne ±60° de l'axe de l'avion (hypothèse STORM).
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre ; voir crank.
**Limites** : un tireur qui n'est pas un avion (navire, batterie) soutient toujours ses missiles.
:::

:::fiche Creux Doppler
**Déclenchement** : un radar Doppler (radars de conduite de tir aéroportés) ou un autodirecteur radar regarde vers le bas (plus de 300 m au-dessus de sa cible).
**Ce que fait l'unité** : une cible dont la vitesse radiale (vers le radar ou en s'éloignant) est inférieure à 25 m/s se confond avec l'écho du sol : le radar ne la voit pas. Un autodirecteur radar ne peut pas l'accrocher, et perd un accrochage avec 90 % de chances par seconde.
**Valeurs** : seuil 25 m/s ; à 250 m/s, la cible doit présenter un cap à moins de 5,7° du travers exact ; à 150 m/s, à moins de 9,6°.
**Réglage** : automatique.
**IA** : identique.
**Journal** : aucun propre ; le missile qui manque sa cible apparaît comme « manqué » dans le Journal des engagements.
**Limites** : un radar sans traitement Doppler n'a pas de creux, mais souffre de l'écho de mer sous 100 m (1,5 dB par degré d'état de la mer) et de l'écho du sol.
:::

### 2.5.4 Tir puis dégagement (crank)

:::fiche Crank
**Déclenchement** : l'avion vient de tirer un missile à guidage radar qui a encore besoin de lui.
**Ce que fait l'unité** : il met la cible à 50° de son nez, du côté le plus proche de son cap, et la tient là tant que le missile en a besoin : il se rapproche moins vite de l'ennemi et de ses missiles (la vitesse de rapprochement est multipliée par cos 50° ≈ 0,64), tout en gardant la cible dans la limite de son antenne. Si sa coupure des émissions avait éteint son radar, il le rallume. Le missile autonome ou disparu, il reprend sa tâche, qu'il n'avait pas quittée (seul son cap était remplacé).
**Valeurs** : 50° (10° à l'intérieur de la limite d'antenne de 60°) ; virage à 4 g dans la limite de l'avion.
**Réglage** : fenêtre Doctrine et ROE › Tactiques aériennes › « Crank » ; fiche d'unité ; clé `crank`.
**IA** : actif.
**Journal** : « Aéronef {0} : tir puis dégagement (crank), cible tenue à {2}° du nez pour guider le missile {1}. », puis « Aéronef {0} : fin du dégagement, missile {1} autonome (autodirecteur accroché). » ou « … missile {1} perdu ou arrivé. » ; « Aéronef {0} : radar rallumé pour guider le missile {1}. »
**Limites** : un radar que vous avez éteint vous-même reste éteint, et le missile perd alors son guidage. Une esquive, un retour à la base ou un ravitaillement en vol passent avant le crank.
:::

### 2.5.5 Mise en faisceau (notch)

:::fiche Notch
**Déclenchement** : un missile à guidage radar se dirige vers l'avion, au-delà de la portée de l'esquive (25 km).
**Ce que fait l'unité** : il met par son travers le radar qui guide le missile (celui du tireur tant que le missile en dépend, le missile lui-même une fois son autodirecteur accroché), et, si l'image du camp connaît le porteur de ce radar, descend 1 000 m sous lui, sans descendre sous 1 000 m. Un radar Doppler qui regarde vers le bas le perd alors dans son creux. Le cap est choisi une fois pour toutes (l'avion ne bascule pas d'un travers à l'autre) ; l'altitude suit le radar. À 25 km, l'esquive prend le relais.
**Valeurs** : 1 000 m sous le radar guidant, plancher 1 000 m ; virage à 4 g.
**Réglage** : fenêtre Doctrine et ROE › Tactiques aériennes › « Notch » ; fiche d'unité ; clé `notch`.
**IA** : actif.
**Journal** : « Aéronef {0} : mise en faisceau (cap {2}°) face au radar qui guide le missile {1}. », puis « Aéronef {0} : fin de la mise en faisceau (missile {1}, perdu ou arrivé). » ou « (missile {1}, relais pris par l'esquive à courte portée). »
**Limites** : contre un radar au sol ou à plus basse altitude, la descente ne fait pas regarder le radar vers le bas : la mise en faisceau n'agit alors que sur l'antenne du tireur.
:::

:::conseil
Le notch et le crank se combattent : le tireur qui crank à 50° garde la vitesse radiale de sa cible ; la cible qui notch la ramène sous 25 m/s. Celui qui est au-dessus a l'avantage : un notch ne trompe qu'un radar qui regarde vers le bas. Faites patrouiller vos chasseurs plus haut que l'ennemi attendu.
:::

### 2.5.6 Émissions selon la menace

:::fiche Silence par menace
**Déclenchement** : chaque seconde, pour un avion doté d'un radar air qui n'en a pas besoin pour sa tâche, quand l'image du camp le place dans une menace : une défense sol-air ou de surface adverse (portée de son type si elle est identifiée, sinon 40 km pour une unité de surface et 8 km pour une unité terrestre, plus 20 km de marge), un avion adverse à moins de 150 km, ou une unité adverse dont le type porte un détecteur de radar, à moins de 300 km et sous son horizon.
**Ce que fait l'unité** : il coupe ses radars et vole sur ses capteurs passifs et sur l'image transmise par son camp. Il les rallume pour tirer, quand un contact aérien hostile entre dans 115 % de sa distance de tir air-air (45 % de la portée de ses missiles, 2.8.1), en armes libres contre l'aérien ou sur ordre d'attaque, et les garde allumés tant qu'une cible reste à moins d'une fois et demie cette distance ; il les rallume aussi pour guider un missile (crank). Hors de la menace, il revient à sa posture antérieure. Il garde en mémoire la menace qu'il ne voit plus : 15 min pour une défense ou un détecteur de radar, 10 min pour un avion, tant qu'il ne s'en est pas éloigné de 30 km de plus que la distance qui l'a fait taire.
**Valeurs** :

| Menace | Rayon |
|---|---|
| Défense identifiée | portée air de son type + 20 km |
| Défense non identifiée en mer | 40 km + 20 km |
| Défense non identifiée à terre | 8 km + 20 km |
| Avion adverse | 150 km |
| Détecteur de radar adverse | 300 km et horizon radio |

N'ont jamais besoin de couper : patrouille aérienne, patrouille sur route, reconnaissance, guet aérien, et tout avion dont le radar porte à 250 km ou plus.
**Réglage** : fenêtre Doctrine et ROE › Tactiques aériennes › « Silence par menace » ; fiche d'unité ; clé `emcon`.
**IA** : actif.
**Journal** : « Aéronef {0} : radars coupés, {1} (contact {2}) ; vol sur capteurs passifs et image transmise. » avec {1} = « défense sol-air connue à portée », « chasse adverse à moins de 150 km » ou « détecteurs passifs adverses à portée » ; « Aéronef {0} : radar allumé pour tirer sur le contact {1}. » ; « Aéronef {0} : posture d'émission rétablie (hors de la menace). » (ou « comportement désactivé », « radar nécessaire à la mission »).
**Limites** : un avion que vous avez rendu silencieux n'est jamais rallumé. La menace est celle que connaît le camp : une défense non détectée ne fait pas taire vos radars. Une batterie dont seul le radar ou le poste de commandement est identifié ne compte qu'avec la règle de jeu « Batteries connues par leur radar » (2.5.9) ; il en va de même pour le profil d'attaque.
:::

### 2.5.7 Signatures de l'avion vues par l'ennemi

:::fiche Signature infrarouge
**Déclenchement** : permanent.
**Ce que fait l'unité** : les portées de détection infrarouge de l'avion varient avec son régime et l'angle de vue : les parties chaudes et le panache passent de 750 K au ralenti à 1 200 K à plein gaz sec et 1 900 K en postcombustion (panache alors plus grand) ; la peau s'échauffe avec le nombre de Mach. Vu de l'arrière, les parties chaudes pèsent 90 % de la signature ; vu de face, 30 %.
**Valeurs** : en postcombustion, la portée de détection par l'arrière est multipliée par 2,85 (OLS-35 contre un F-16 : 85 à 100 km en postcombustion, 30 à 35 km à plein gaz sec, source publiée). Le régime est estimé par le carré du rapport entre la vitesse et la vitesse plein gaz sec.
**Réglage** : par la vitesse (fiche, plan de vol).
**IA** : identique.
**Journal** : aucun.
**Limites** : pas d'écran thermique ni de tuyères à signature réduite propres à un type.
:::

:::fiche Signature radar et détection
**Déclenchement** : permanent.
**Ce que fait l'unité** : la surface équivalente radar de l'avion dépend de l'angle sous lequel le radar le voit (face, flanc, arrière, dessus ; données de la base quand elles existent, 5 m² sinon). La portée de détection varie comme la racine quatrième de cette surface. Sous 3 000 m, le relief et la végétation peuvent masquer l'avion ; l'horizon radar vaut environ 4,1 km × (√h₁ + √h₂), h en mètres.
**Valeurs** : un avion à 100 m est vu par un radar à 20 m à environ 60 km au plus (horizon) ; à 9 000 m, à plus de 400 km.
**Réglage** : altitude, cap.
**IA** : identique.
**Journal** : aucun.
**Limites** : l'armement emporté ne change pas la surface équivalente radar.
:::

### 2.5.8 Profils d'attaque

:::fiche Profil d'attaque : contournement des défenses
**Déclenchement** : un avion d'une frappe ou d'une suppression est en route vers sa zone ou sur zone, et une bulle de défense connue (portée + 20 km) se trouve sur son chemin sans couvrir sa cible.
**Ce que fait l'unité** : il contourne la bulle par le côté le plus court qui ne mène pas dans une autre bulle, en suivant la tangente à la bulle agrandie de 10 %, si le détour ajoute moins de 50 % au trajet direct. La cible est le contact connu le plus proche dans la zone, à défaut le centre de la zone. Déjà à l'intérieur de la portée elle-même, il poursuit tout droit.
**Valeurs** : marge 20 km ; détour accepté jusqu'à 1,5 fois le trajet direct ; tangente à 1,1 fois le rayon.
**Réglage** : fenêtre Doctrine et ROE › Tactiques aériennes › « Profil d'attaque » ; fiche d'unité ; clé `profile`.
**IA** : actif.
**Journal** : « Aéronef {0} : route d'approche contournant la défense sol-air connue (contact {1}). »
**Limites** : une seule bulle est contournée à la fois (la première sur le chemin) ; le profil ne s'applique ni aux patrouilles ni aux escortes. Les drones de moyenne altitude et longue endurance (catégorie « male-drone » de la base) reçoivent au chargement un profil désactivé : ils gardent l'altitude de leur mission (« Drone {0} — altitude de mission conservée, profil de passe basse désactivé. »).
:::

:::fiche Profil d'attaque : pénétration à basse altitude
**Déclenchement** : même avion, à moins de 40 km du bord d'une bulle connue.
**Ce que fait l'unité** : il descend à 100 m au-dessus du sol, en suivi de terrain (le relief est lu sous l'avion, à 2 km et à 5 km devant lui ; il vole au-dessus du plus haut). Il garde cette hauteur pendant un crank.
**Valeurs** : 100 m sol (hypothèse STORM, suivi de terrain automatique de 200 à 500 ft) ; 40 km avant la bulle.
**Réglage** : comme ci-dessus.
**IA** : actif.
**Journal** : « Aéronef {0} : descente à {3} m du sol, défense sol-air connue (contact {1}) à {2} km. »
**Limites** : la consommation à basse altitude est bien plus forte ; un avion à court rayon d'action peut atteindre son bingo avant la cible.
:::

:::fiche Profil d'attaque : ressource et altitude de largage
**Déclenchement** : avion en pénétration basse qui n'a plus, contre ses cibles, que des bombes lisses ou planantes, arrivé à leur portée publiée plus la distance de montée jusqu'à l'altitude de la mission, plus 3 km.
**Ce que fait l'unité** : il remonte à l'altitude de la mission (ressource) et ne largue ses bombes qu'à 90 % de cette altitude au moins ; tant qu'il monte, il poursuit vers la cible sans larguer.
**Valeurs** : hypothèses STORM : montée à 60 m/s, convertie en distance à la vitesse de l'avion (200 m/s au moins) ; 3 km de marge ; largage à 90 % de l'altitude de mission.
**Réglage** : comme ci-dessus. Le seuil de largage s'applique aussi quand le profil d'attaque est désactivé, à tout avion d'une mission de frappe ou de suppression.
**IA** : actif.
**Journal** : « Aéronef {0} : ressource pour le largage des bombes, cible à {1} km. » Pour un ordre de tir en attente : « Aéronef {0} : attend son altitude de largage. » À la fin : « Aéronef {0} : fin du profil d'attaque (hors de la menace). » ou « (fin de la phase d'attaque). »
**Limites** : une esquive interrompt le profil, qui reprend après elle ; le retour à la base y met fin.
:::

:::fiche Profil d'attaque : avion furtif
**Déclenchement** : avion d'une mission de frappe ou de suppression dont la surface équivalente radar de face (bandes E à M) est inférieure à 0,01 m² (F-35, F-22, Su-57, B-2…).
**Ce que fait l'unité** : il ne descend jamais à basse altitude : il garde l'altitude de sa mission jusqu'au largage et contourne seulement les bulles connues.
**Valeurs** : seuil de 0,01 m² (hypothèse STORM).
**Réglage** : comme ci-dessus.
**IA** : actif.
**Journal** : « Aéronef {0} : furtif, garde son altitude de mission jusqu'au largage. »
**Limites** : la règle ne regarde que la signature de face ; un avion furtif chargé d'emports externes reste traité comme furtif.
:::

:::conseil
Le profil d'attaque ne connaît que les défenses de votre image tactique. Une reconnaissance ou une écoute électronique avant la frappe lui donne de quoi contourner ; sans elles, vos avions volent droit sur la zone à l'altitude de la mission.
:::

### 2.5.9 Règles de jeu aériennes

Deux règles de jeu complètent les tactiques. Elles sont **inactives par défaut** : sans elles, les avions se comportent comme avant leur création. Elles se règlent comme les tactiques, pour le camp (fenêtre Doctrine et ROE) ou pour un aéronef (fiche d'unité), et dans le scénario (clés `radar_battery` et `plan_first` de `[[air_tactics]]`). L'IA ne les active pas d'elle-même.

:::fiche Batteries connues par leur radar
**Déclenchement** : permanent, pour un avion dont la règle est active.
**Ce que fait l'unité** : une batterie sol-air dont votre camp a identifié le radar ou le poste de commandement, mais aucun lanceur, compte comme une défense connue pour le silence par menace (2.5.6) et pour le profil d'attaque (2.5.8) : coupure des radars, vol bas, contournement. Sa bulle est centrée sur l'unité identifiée, avec la portée aérienne des lanceurs de la batterie (la plus grande de leurs types). Dès qu'un lanceur de la batterie est identifié, seule sa propre bulle compte.
**Valeurs** : portée des lanceurs : donnée de la base ; marge de menace 20 km, comme pour les autres défenses.
**Réglage** : « Batterie connue par son radar » ; clé `radar_battery`.
**IA** : inactive, sauf réglage du scénario.
**Journal** : celui du silence par menace et du profil d'attaque.
**Limites** : sans la règle, ces batteries ne comptent que pour le brouillage d'accompagnement (2.4.6), qui les prend toujours en compte.
:::

:::fiche Plan de vol avant la ligne de largage
**Déclenchement** : avion d'une frappe à distance de sécurité (2.3.7) dont la mission a un plan de vol modifié (2.4.3), la règle active.
**Ce que fait l'unité** : il suit le plan de vol jusqu'à la ligne de largage ; les points du plan situés à l'intérieur de la ligne sont ignorés. Sur la ligne, le largage à distance de sécurité s'applique : fenêtre de tir, puis retour. Le calcul de l'heure de départ suit la durée du plan jusqu'à la ligne.
**Valeurs** : sans objet.
**Réglage** : « Plan de vol avant la ligne de largage » ; clé `plan_first`.
**IA** : l'IA ne crée pas de frappe à distance de sécurité.
**Journal** : celui du tir à distance de sécurité (2.3.7).
**Limites** : sans la règle, la ligne passe avant le plan : les avions vont droit vers le centre de la zone et ignorent le plan modifié.
:::
