# Pharmakon
**Pharmakon** est un logiciel *open-source* permettant de croiser des données de différentes fiabilités et d'en tirer un ensemble de conclusions.

Sa version initiale doit être considérée comme un simple démonstrateur.

## Objectifs du logiciel

### Une forte modularité, adaptée à differents usages

Ce projet s'est créé pour répondre au besoin d'avoir un outil très facile d'usage, permettant de visualiser facilement des relations entres acteurs et d'en extraire les informations essentiels.

Il doit autant pouvoir servir à la constitution de petits modèles simples (économiques, physiques) qu'à un recoupement rapide d'information vérifiable (liens entres acteurs, etc...).

### Limiter les saisies multiples pour se concentrer sur l'essentiel

L'objectif est de minimiser les saisies inutiles. Par exemple, si l'objectif est de connaitre la richesse d'une entreprise en fonction de son patrimoine, la formule permettant ce calcule mérite d'être uniquement renseignée au niveau du modèle.

## Fonctionalités intégrées

### Création de briques, liens et cartes relationnelles

Les briques représentent les objets élémentaires renseignés par l'utilisateur et peuvent contenir différents champs. Ils peuvent être ratachés à un modèle pour en hériter certaines propriétés.

Ces briques peuvent être reliées entres elles par des liens.

Les briques peuvent être affichées dans différentes cartes.

Une brique peut être créée par Ctrl+click gauche dans la vue "carte relationnelle" et un lien peut être créé en selectionnant deux briques puis en cliquant sur 'l' (L).

### Modularité de l'interface

Les différentes vues disponibles sont :
- la liste des objets regroupant l'ensemble des briques, liens, cartes et modèles créés
- la vue carte des relations qui permet d'afficher une carte
- la vue détaillée d'un objet qui permet dans voir les parametres. Par exemple, dans le cas d'une brique, cela permet de lui associer un modèle, des champs et des formules.
- La vue chronologique qui permet de voir la durée de vie des objets.
- La vue "courbe" qui permet de voir un tracer (cliquer sur la flech à gauche d'un champ pour l'ajouter à la vue).

L'ensemble de ces vues ont vocation a fortement évoluées.

L'interface est constitué de blocs pouvant être scindés ou fermés.

### Prise en compte de différents types de données
Les différents types de données actuellement pris en charge sont :
- les nombres (avec unités)
- les courbes (valeurs numériques séquancées dans le temps, avec unités)
- les dates
- le texte libre

### Intégration des formules

Les différentes briques peuvent avoir des formules reliant les champs les uns aux autres. Les opérateurs actuellement pris en charge sont '+', '-', '*', '/' et '='. Les différentes fonctions prises en comptes sont "somme(<liste>)", "int(courbe)" (calcul de l'intégrale, en commençant à l'origine des temps) et "retard(courbe)" (décale d'un pas de temps la courbe).

Au sein d'une formule, il peut être fait appel aux éléments "enfants" et "parent" avec ':' et '!'.

Par exemple, sur un lien ':prix' est relié au champ 'prix' de l'element enfant.
De même, sur une brique 'somme(:type_lien(prix))' renvoie la somme de tous les champs 'prix' des liens dont la brique est parent et de type 'type_lien'.

Pour lancer un calcul, appuyer sur F5.

## Suite du développement anticipé

### Corrections de nombreux bugs et ajout de fonctions manquantes

A date, plusieurs fonctions essentielles sont manquantes (ajout d'une brique à une carte, manque d'informations dans les vues 'courbes' et 'chronologies') et certaines actions sont à améliorer (non parralélisation des calculs [résolu], etc.).

### Intégration d'un historique

Le logiciel ne contient aucun historique (ctrl-Z). Le code étant basé par une modification par message, l'ajout de cette fonction ne devrait cependant pas être trop complexe.

### Intégration des probabilités

Les probabilités et les courbes de probabilités permettent de gérer des données incertaines. Leurs intégrations sont en cours.

### Intégration de sources de données extérieures [en cours]

Pistes envisagées :
- Pouvoir intégrer l'accès à des API JSON
- ouvrir des CSV
- ouvrir des flux RSS

### Intégration de la fiabilité des sources

La logique est de pouvoir traiter la donnée en intégrant la fiabilité de la source, de la donnée et du traitement.

### Intégration de la localisation d'évènements et de lieux

A plusieurs reprises, j'ai rencontré le besoin de cartographier des événements dans le temps et l'espace. L'idée est d'ajouter un nouveau type de donnée "localisation" pour les identifier.

## Pistes d'évolutions possibles

### Intégration d'une bibliographie

Les sources pourraient être traitées selon une logique de "bibliographie" lorsque différents éléments proviennent d'un même document/acteur/etc...
## Contributions

Ce logiciel est avant-tout un projet personnel ; cependant toute contribution sous quelque forme qu'elle prenne est la bienvenue.

