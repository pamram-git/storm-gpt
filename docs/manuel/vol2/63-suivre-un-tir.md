## 6.3 Suivre un tir

Vous donnez un ordre **Attaquer**, puis vous voyez le tireur changer de cap. Un peu plus tard, une ligne apparaît dans le **Journal des engagements** et un point se détache sur la carte. Ces indications correspondent à des moments différents. L'ordre exprime ce que vous demandez à l'unité, le journal date le départ de la munition et la carte montre son vol. Pour suivre un tir jusqu'au bout, partez du nom du tireur et du contact, puis gardez l'heure de départ comme repère.

### 6.3.1 De l'ordre à l'attente

Pour un contact, **Attaquer** donne un ordre permanent aux unités sélectionnées. Avec **Attaquer avec…**, vous choisissez l'arme et la salve d'une seule unité. Dans le premier cas, le message « Attaque de C… ordonnée à … unité(s) » indique combien d’unités ont reçu la demande. Si seule une partie de la sélection peut prendre l'ordre, l'avis le signale. Si aucune ne dispose d'une arme adaptée, vous voyez « Aucune unité de la sélection n'a d'arme qui atteigne C… ». Ce premier retour vous aide à choisir quel tireur surveiller.

Dans **Attaquer avec…**, l'entrée peut être grisée avec une indication comme « sous la portée minimale » ou « hors de portée ». L'avis « Salve de … · … » confirme l'envoi de la commande. La simulation vérifie ensuite si le tir est autorisé. Le **Journal des engagements** peut afficher « tir sur … refusé par les règles d'engagement » ou une ligne de refus liée à l'enveloppe de tir. La section 6.1 explique les autorisations et la section 6.2 explique les portées. Si l'horloge est arrêtée, laissez-la avancer pour que la simulation puisse traiter la commande et afficher son résultat.

Quand l'ordre a été pris en compte et que le journal ne montre aucun départ, sélectionnez le tireur et ouvrez **Raisonnement de l'unité**. La fenêtre présente la situation actuelle de vos unités sélectionnées. Vous pouvez y trouver un ordre en attente de liaison, l'attaque en cours et la distance au contact, ou une indication que l'unité est engagée dans une autre action. La fiche de l'unité permet aussi de vérifier un lanceur déjà occupé par une **salve**. Ces indications portent sur l'état présent. Si elles changent, l'heure et les lignes du journal restent les meilleurs repères pour reconstituer ce qui s'est passé. Pour savoir pourquoi une unité se rapproche avant de tirer ou pourquoi son tir automatique attend, reportez-vous à la section 6.2.4.

### 6.3.2 Repérer le départ

Ouvrez le **Journal des engagements** et choisissez **tirs**. Pour un départ de munition, lisez la ligne dans l'ordre « tireur tire arme sur visée ». Par exemple, « Frégate tire Missile d'exercice sur le contact C12 » donne trois repères à retrouver ensuite. Notez l'heure affichée à gauche de la ligne. Le tir peut viser un contact, un point ou, selon la commande, une zone. Gardez le libellé de la visée tel qu'il apparaît dans le journal. Le numéro de contact appartient à l'image tactique de votre camp.

Si plusieurs lignes semblables apparaissent sous la forme « ×… », décochez **Regrouper les répétitions** pour relire les événements séparément. Une salve peut produire plusieurs départs et plusieurs fins, à des heures différentes. Quand plusieurs unités emploient le même modèle d'arme, le nom du tireur et l'heure aident à distinguer les salves. Un clic sur la ligne peut sélectionner et centrer votre unité ou recentrer la carte sur le contact cité, s'il est encore affiché. La section 8.2 du volume 1 décrit la navigation générale dans le journal.

### 6.3.3 Suivre la munition sur la carte

Une munition en vol que votre camp peut voir est représentée par un petit point suivi d'une traînée dans la couleur du camp. Rapprochez la vue de la zone du départ et placez le pointeur sur le point. Pour une munition de votre camp, l'infobulle indique son nom et son type, son tireur et, quand elle est affichée, sa visée. Elle présente aussi l'altitude et la vitesse lorsque ces données sont disponibles. Pour un tir adverse aperçu, certains champs sont masqués. L'infobulle peut alors se limiter à un type apparent ou porter la mention « type non identifié ». Le volume 1, chapitre 5, décrit les symboles de la carte.

La ligne « en vol depuis … » compte le temps simulé à partir de la première image où cette munition a été affichée. Si vous la voyez pour la première fois après son lancement, le compteur peut donner une durée plus courte que l'écart depuis la ligne de départ. Le journal reste la référence pour l'heure du tir. L'infobulle suit la munition tant que le survol est actif et se ferme lorsque le point disparaît.

L'option **Trait munition – tireur** est activée par défaut. Quand vous sélectionnez le tireur, ou que vous survolez la munition, elle affiche un fin pointillé entre les deux si leurs positions sont disponibles. Utilisez-le pour associer un point à son tireur lorsque plusieurs traînées se croisent. L'infobulle et le journal portent les indications sur la visée et le guidage.

### 6.3.4 Lire les indications de guidage

Une ligne « … accroche … » indique que la simulation a journalisé un accrochage pour cette munition. Cherchez-la après le départ, puis continuez de suivre la munition sur la carte. Elle peut encore parcourir une partie de sa route et l'issue reste à lire dans les lignes suivantes. Selon l'arme et le type de tir, la simulation applique des règles différentes pendant le vol. Les missiles air-air couverts par la règle forfaitaire sont détaillés en 2.8.2.

Il existe deux indications à distinguer. Pour un tir direct guidé dont le suivi a échoué, « guidage perdu » peut figurer dans la ligne de résultat. Pour une munition suivie sur la carte, une perte d'accrochage n'ajoute pas à elle seule une ligne visible au journal des engagements. Après un accrochage, une ligne de fin comme « manqué », « leurré » ou « à court d'énergie » vous renseigne donc sur l'issue effectivement affichée. Si vous n'avez vu aucune ligne d'accrochage, poursuivez la lecture jusqu'à la fin du vol.

### 6.3.5 Suivre une recherche sur zone

Avec une unité équipée pour ce mode, sélectionnez **Rôder sur zone** dans le menu de la carte et choisissez le rayon proposé. Le bouton **Rôder** de la fiche de l'unité permet aussi de tracer le cercle sur la carte. Appuyez au centre, faites glisser le pointeur jusqu'au rayon voulu, puis relâchez. **Échap** quitte le tracé avant l'envoi. La simulation peut signaler « Zone hors de portée de la liaison ». Si l'ordre est envoyé, vous voyez l'avis « … envoyé rôder sur une zone de … km de rayon ».

La munition rejoint la zone et y cherche une cible pendant le temps que permet son modèle. La carte peut montrer la zone de recherche avec la mention « rôde ». Cette indication et le point de la munition servent à des lectures différentes. Le cercle désigne la zone demandée et le point donne la position actuellement affichée. Tant qu'aucune cible n'a été choisie, vous pouvez suivre la recherche à l'écran. Consultez le journal pour le départ et pour la fin, y compris si la munition s'épuise sans atteindre de cible.

Une mission de frappe sur une zone circulaire peut aussi y envoyer une munition rôdeuse. Tant que la liaison avec le lanceur est disponible, la recherche porte sur les véhicules éligibles dans le cercle. Un passage rapproché aide la caméra à les identifier dans le jeu. Le journal signale l’accrochage au moment du choix, puis la munition suit la cible sélectionnée jusqu’à l’impact, l’épuisement ou la disparition de la cible. Le résultat des dégâts reste distinct de l’arrivée.

### 6.3.6 Annuler l'ordre et retrouver la fin

**Annuler l'attaque** retire l'ordre **Attaquer** des unités concernées. Elles conservent leur route. Les munitions déjà parties continuent de voler selon leur règle de guidage. Si l'unité ouvre ensuite le feu d'elle-même, les règles de la section 6.1 s'appliquent. Pour les commandes d'annulation depuis la fiche, le menu d'unité ou la sélection, voir le volume 1, section 6.6.

Pour terminer le suivi, revenez à l'heure de départ dans le **Journal des engagements** et cherchez les lignes plus récentes du même tireur ou de la même arme. Le filtre **tirs** montre notamment les départs, les refus, le guidage visible et les fins classées comme tir manqué ou munition perdue. Si vous n'y trouvez pas l'issue, passez à **tout** ou **coups au but**. Un coup au but et certaines interceptions réussies sont classés parmi les résultats, hors du filtre **tirs**. Pour une munition adverse, « perdu de vue » indique la fin de son suivi par votre camp. La section 6.4 décrit l'interception. La section 6.5 explique comment lire une arrivée ou un effet sur la cible.

:::conseil
Pour suivre une salve mêlée à d'autres tirs, conservez ensemble le nom du tireur, l'arme et l'heure du premier départ. Basculez entre **tirs** et **tout** et désactivez le regroupement si les heures sont proches. Si le point a disparu de la carte, cherchez une ligne de fin avant de conclure à l'issue du tir.
:::
