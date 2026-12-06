# Comment modifier ou changer de configuration depuis Sidekicks

Ce guide montre comment modifier le fichier de configuration depuis le panneau **Réglages**, et comment ouvrir un autre fichier de configuration. Il suppose que vous connaissez le [format de la configuration](../reference/configuration.md).

## Modifier le fichier en cours

1. Cliquez sur **Réglages** (⚙) dans le dock. Le panneau affiche le chemin du fichier et son texte, coloré comme du YAML. Sidekicks démarre toujours avec un autre panneau ouvert : Réglages ne s'affiche que quand vous le demandez.
2. Tapez votre modification. Le texte est vérifié pendant la frappe, avec les mêmes règles qu'au chargement du fichier : sous l'éditeur, chaque problème est listé avec sa ligne et sa clé, dans la langue de l'interface ; une marque dans la marge montre la ligne. « Aucun problème : la configuration est valide. » veut dire que le texte peut être enregistré.
3. Cliquez sur **Enregistrer**. Le bouton reste désactivé tant que le texte a une erreur (les avertissements, comme un runtime non pris en charge, n'empêchent pas d'enregistrer) ou tant qu'il est identique au fichier. Le texte est écrit exactement tel qu'il a été tapé, commentaires compris, et pris en compte aussitôt. Si le fichier ne peut pas être écrit, le panneau dit pourquoi et quoi faire ([messages d'erreur](../reference/messages-d-erreur.md)).
4. **Revenir au fichier** remet dans l'éditeur le texte du fichier tel qu'il est sur le disque.

## Ouvrir un autre fichier de configuration

1. Dans **Réglages**, tapez le chemin d'un fichier `.yaml` dans le champ du bas et cliquez sur **Ouvrir…**.
2. Sidekicks arrête d'abord tous les agents du fichier précédent (même occupés : leurs réponses s'arrêtent ; l'`afterStop` de chaque agent s'exécute), puis charge le nouveau fichier, même s'il a des problèmes, qui sont alors affichés ; le fichier est surveillé à la place du précédent. Le panneau des agents et la barre d'état montrent les agents et le nom du fichier de la nouvelle configuration. Un chemin qui n'est pas un fichier est refusé avec un message qui dit quoi faire ([messages d'erreur](../reference/messages-d-erreur.md)), et le fichier en cours reste.
3. Le fichier est retenu : **Fichiers récents** liste les derniers ouverts (8 au plus), chacun un bouton qui le rouvre, et le prochain lancement ouvre le dernier (sauf si `--config` ou `SIDEKICKS_CONFIG` en décide autrement).

## Variantes

- **Vous préférez votre propre éditeur** : modifiez le fichier où vous voulez ; Sidekicks le recharge à chaque enregistrement. Le panneau Réglages, même ouvert, affiche aussitôt le nouveau texte, sauf si vous y avez des modifications pas encore enregistrées : votre texte est alors gardé, et **Revenir au fichier** ramène le texte du fichier.
- **Un agent est en marche quand vous le modifiez** : il garde la définition avec laquelle il a démarré, et le panneau des agents affiche « à redémarrer pour appliquer les changements » à côté de son état jusqu'à ce que vous le redémarriez (↻) ou qu'il s'arrête. Les agents ajoutés apparaissent arrêtés ; les agents retirés sont arrêtés.
- **Revenir au fichier par défaut** : ouvrez `~/Library/Application Support/sidekicks/config.yaml` (macOS) ou `~/.config/sidekicks/config.yaml` (Linux).
- **Oublier les fichiers récents** : supprimez `preferences.json` à côté de la configuration par défaut.

## Pas encore là

- Une boîte de dialogue pour choisir le fichier (le chemin se tape pour l'instant).
- Le changement d'historique des canaux à l'ouverture d'un autre fichier : il arrive avec le stockage de l'historique.
- La suggestion des clés pendant la frappe.

## Voir aussi

- Toutes les clés du fichier, le rechargement, l'ajout d'un agent → [Référence : le fichier de configuration](../reference/configuration.md)
- Pourquoi le domaine valide et l'éditeur ne fait qu'afficher → [ADR 0008](../../adr/0008-conversations.md), décision 9
