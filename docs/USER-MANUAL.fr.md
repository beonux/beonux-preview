<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Aperçu : guide

Aperçu affiche une image ou un PDF. Il ne modifie jamais le fichier, et il n’envoie rien sur Internet.

## Ouvrir un fichier

Appuyez sur un fichier dans Fichiers, choisissez Aperçu pour l’ouvrir, ou appuyez sur Ctrl et O. Chaque fichier a sa propre fenêtre.

Aperçu affiche les images PNG, JPEG, TIFF, HEIC et AVIF, et les fichiers PDF. Une photo est toujours à l’endroit, quelle que soit la façon dont vous avez tenu l’appareil.

Certains PDF ont un mot de passe. Aperçu le demande, et ne le garde pas.

## Se déplacer

| Ce que vous voulez | Souris ou pavé tactile | Doigt | Touches |
| :--- | :--- | :--- | :--- |
| Défiler | La molette | Déplacer un doigt | |
| Agrandir ou réduire | La molette avec Ctrl, ou les boutons | Deux doigts | Ctrl avec plus ou moins |
| Sur toute la largeur, ou la page entière | Son bouton. Appuyez de nouveau pour la page entière | Le même bouton | |
| 100 % | | | Ctrl+0 |
| Une autre page | Les deux flèches | Les deux flèches | Alt+Haut, Alt+Bas |
| Tourner à droite | Le bouton | Le bouton | Ctrl+R |

La barre indique la page affichée et sa taille. À 100 %, un point de l’image est un point de l’écran.

## Trouver des mots

Appuyez sur Ctrl et F, puis tapez. La recherche commence à la page affichée et parcourt tout le fichier. Les flèches à côté du champ mènent au résultat suivant et au précédent. Échap termine la recherche.

Une page numérisée est une image. Elle ne contient pas de lettres, donc la recherche n’y trouve rien.

## Copier des mots

Passez sur les lettres avec la souris, ou posez un doigt sur un mot, puis déplacez-le. Deux clics ou deux appuis choisissent un mot, et Ctrl et A toute la page. Ctrl et C copie. Votre choix reste sur une seule page.

## Liens

Un lien vers une autre page vous y mène tout de suite. Pour un site web ou une adresse e-mail, Aperçu affiche d’abord l’adresse entière. Il nomme aussi l’ordinateur auquel elle mène. Le lien ne s’ouvre que si vous appuyez sur Ouvrir.

Aperçu écarte les liens qui lanceraient un programme ou ouvriraient un fichier de cet ordinateur. Ctrl et L passe d’un lien à l’autre sans souris.

## À propos du fichier, et imprimer

Le bouton avec la lettre i, ou Ctrl et I, affiche ce que le fichier dit de lui-même :

- son nom, sa taille et son type
- le titre et l’auteur d’un PDF
- l’appareil, le jour et le lieu d’une photo

Le lieu est donné en chiffres, jamais sur une carte. Toute personne qui reçoit la photo peut aussi les lire.

Le même panneau propose Imprimer, et Ouvrir avec une autre app.

## Touches

| Touche | Ce qu’elle fait |
| :--- | :--- |
| Ctrl+O | Ouvrir un fichier |
| Ctrl+F | Rechercher |
| Ctrl+plus, Ctrl+moins | Agrandir, réduire |
| Ctrl+0 | 100 % |
| Alt+Haut, Alt+Bas | La page précédente, la page suivante |
| Ctrl+R | Tourner à droite |
| Ctrl+A, Ctrl+C | Choisir les lettres de la page, copier |
| Ctrl+L | Le lien suivant |
| Ctrl+I | À propos de ce fichier |
| Ctrl+P | Imprimer |
| Échap | Ranger ce qui est posé sur les pages |
| F1 | Ouvrir ce guide |
| Ctrl+W | Fermer la fenêtre |
| Ctrl+Q | Quitter Aperçu |

## Quand un fichier ne s’affiche pas

| Aperçu dit | Que faire |
| :--- | :--- |
| Le fichier est endommagé, ou ce n’est ni une image ni un PDF | Récupérez-le de nouveau, ou ouvrez-le avec une autre app |
| Il contient plus de 100 000 pages | Aperçu ne l’ouvre pas |
| Impossible de l’ouvrir | Vérifiez qu’il existe toujours, et que vous avez le droit de le lire |

- **Une photo HEIC ou AVIF ne s’ouvre pas.** Il manque la bibliothèque libheif, ou son décodeur pour ce type.
- **Aucun fichier ne s’ouvre.** Linux est plus ancien que la version 6.2. Aperçu a besoin de sa protection et ne fonctionne pas sans elle.
- **Une image trop grande ne s’ouvre pas.** La limite est de 100 millions de points.

Aperçu ne garde rien. Il n’a ni réglages ni liste des fichiers que vous avez ouverts.
