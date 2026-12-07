# Documentation de Sidekicks (français)

Organisée selon la méthode [Diátaxis](https://diataxis.fr), en quatre sortes de pages : les **tutoriels** apprennent en faisant, les **guides pratiques** résolvent une tâche, les pages de **référence** décrivent avec exactitude, les pages d'**explication** disent pourquoi. Les pages s'ajoutent au fil des fonctionnalités, en français et en anglais en même temps (`make lint-docs` vérifie que les deux langues ont les mêmes pages) ; cet index liste ce qui existe. Les tutoriels viendront avec la première version utilisable.

## Guides pratiques

Pour les personnes qui utilisent Sidekicks :

- [Comment modifier ou changer de configuration](how-to/modifier-ou-changer-la-configuration.md) : le panneau Réglages, son éditeur vérifié, Enregistrer, Revenir au fichier, Ouvrir… et les fichiers récents.

Pour les personnes qui développent Sidekicks :

- [Ce que le propriétaire vérifie avant la v0.2.0 (guide de test, 2026-12-06)](how-to/test-2026-12-06-2200-ce-que-le-proprietaire-verifie-avant-la-v0.2.0.md) : **à faire en premier** — la conversation, les cartes d'outil et de permission, les panneaux et les erreurs, VoiceOver, les vrais agents, en une page.
- [Comment revérifier le client ACP avec de vrais agents (guide de test, 2026-12-06)](how-to/test-2026-12-06-0048-comment-reverifier-le-client-acp-avec-de-vrais-agents.md) : remplace la partie 1 de l'entrée suivante (`--workdir`, une annulation qui marche avec Claude).
- [Ce que le propriétaire vérifie avant la v0.1.0 (guide de test, 2026-12-05)](how-to/test-2026-12-05-2324-ce-que-le-proprietaire-verifie-avant-la-v0.1.0.md) : vrais agents (#39), la fenêtre (#48, #49), le kit de développement (#116), en une page.
- [Comment lancer les tests](how-to/lancer-les-tests.md) : `make check`, les lancements ciblés, et que faire quand une vérification échoue.
- [Comment lancer la CI sur le Mac](how-to/lancer-la-ci-sur-le-mac.md) : `make ci PR=<n>`, le statut `ci/macos` qu'une pull request doit avoir avant d'être fusionnée.
- [Comment écrire un test d'interface](how-to/ecrire-un-test-d-interface.md) : monter une vue sans écran, trouver les éléments par nom ou rôle, cliquer, appuyer sur des touches, vérifier.
- [Comment vérifier la fenêtre sur le Mac (guide de test, 2026-12-05)](how-to/test-2026-12-05-2132-comment-verifier-la-fenetre-sur-le-mac.md) : barre de titre, couleurs, redimensionnement, panneaux et disposition enregistrée (tickets #48, #49).
- [Comment vérifier le client ACP avec de vrais agents (guide de test, 2026-12-05)](how-to/test-2026-12-05-2036-comment-verifier-le-client-acp-avec-de-vrais-agents.md) : la poignée de main, un tour et une annulation pendant une permission, avec les agents de démonstration sur le Mac (ticket #39).
- [Comment préparer le sandbox de développement](how-to/preparer-le-sandbox-de-developpement.md) : les hôtes réseau à autoriser, le secret à définir et le script d'installation.
- [Comment tester les spikes (guide de test, 2026-12-04 16:50)](how-to/test-2026-12-04-1650-comment-tester-les-spikes.md) : lancer les trois sondes, ce qu'il faut voir, et les vérifications que seul le propriétaire peut faire sur une vraie machine.
- [Comment tester les vrais agents (guide de test, 2026-12-04 17:55)](how-to/test-2026-12-04-1755-comment-tester-les-vrais-agents.md) : la sonde ACP contre Claude, Antigravity, Codex et mini-me, commande par commande (remplacé par l'entrée suivante).
- [Comment tester les vrais agents avec `sbx env` (guide de test, 2026-12-04 18:20)](how-to/test-2026-12-04-1820-comment-tester-les-vrais-agents-avec-sbx-env.md) : la même chose, en partant du `sbxenv.yaml` de chaque agent avec `sbx env create`, `exec` et `rm`.
- [Comment tester la sonde async (guide de test, 2026-12-04 19:00)](how-to/test-2026-12-04-1900-comment-tester-la-sonde-async.md) : les vérifications automatiques du ticket #21 et celles, en vraie fenêtre, que seul le propriétaire peut faire sur un Mac.

## Référence

- [Le panneau des agents](reference/panneau-des-agents.md) : la liste des agents, leurs avatars, états et actions, et la conversation directe.
- [États et transitions des agents](reference/etats-des-agents.md) : quand un agent démarre et s'arrête, la limite d'agents en marche, les runtimes non pris en charge, `afterStop`, quitter, journaux et événements.
- [Le fichier de configuration](reference/configuration.md) : ses clés, valeurs par défaut, durées, runtimes non pris en charge, messages de validation, où il est cherché.
- [Les cibles du Makefile](reference/cibles-make.md) : chaque cible, les fichiers de configuration, les lints et l'en-tête de licence.
- [Les événements](reference/evenements.md) : le bus d'événements, le catalogue, les événements qui fusionnent et les demandes de permission.
- [La barre d'état et le panneau des journaux](reference/barre-d-etat-et-journaux.md) : les agents en marche et ceux en erreur, le journal d'un agent, transmis seulement tant qu'il est affiché.
- [Le thème et le logo](reference/theme-et-logo.md) : `ui.theme`, les couleurs, les règles de contraste, les fichiers du logo et des icônes.
- [La fenêtre](reference/la-fenetre.md) : le dock, les panneaux, la disposition enregistrée, la barre de titre de macOS.
- [La langue de l'interface](reference/langue-de-l-interface.md) : la table des textes, `t!`, le changement en direct, les règles pour ajouter des textes.
- [Les messages d'erreur](reference/messages-d-erreur.md) : où les erreurs s'affichent, et le catalogue des échecs connus avec leur message et quoi faire.
- [La conversation](reference/la-conversation.md) : les messages et leurs parties, la ligne du tour, la file, Arrêter, le bandeau « tourne en rond », la zone de saisie, le suivi de la réponse.

## Explication

- [L'architecture du workspace](explanation/architecture.md) : les crates, leurs couches, et comment les règles sont vérifiées.
- [Les permissions](explanation/permissions.md) : pourquoi les options se lisent par genre, pourquoi « jamais » passe avant « refuser une fois », et pourquoi Arrêter termine toujours le tour.

## Décisions d'architecture

[`../adr/`](../adr/) (en anglais uniquement).
