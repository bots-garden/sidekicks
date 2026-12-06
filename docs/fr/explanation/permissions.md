# Les permissions : pourquoi « jamais » passe avant « refuser une fois »

Un agent peut lancer des commandes et modifier des fichiers dans son sandbox. ACP lui permet de demander d'abord : il décrit l'appel d'outil (un genre comme `execute` ou `edit`, un titre comme `bash: ls`, son entrée brute, les fichiers qu'il touche) et propose des options. Sidekicks transforme cette demande en carte dans la conversation de l'agent qui demande. Cette page explique les choix qui la fondent ; les décisions sont l'ADR 0001 (liste des faits) et l'ADR 0008 (décisions 3 et 6), le comportement exact est dans la [référence des événements](../reference/evenements.md#les-demandes-de-permission), et ce que montre la carte dans [la référence de la conversation](../reference/la-conversation.md#les-cartes-de-permission).

## Les options se lisent par genre, pas par position

Chaque agent formule et ordonne ses options à sa façon (mm propose `allow`, `allow_always`, `reject`, `never` ; Claude a ses propres libellés). Ce qui ne change pas, c'est le *genre* de chaque option : autoriser une fois, toujours autoriser, refuser une fois, toujours refuser. Sidekicks lit le genre, montre les options sous ses propres libellés dans un ordre fixe, et garde le libellé de l'agent comme indication. La même carte fonctionne alors avec tous les agents.

## Les petits modèles n'acceptent pas un non

Pendant les spikes de la version Go, un petit modèle local refusé une fois a réessayé quarante fois. Refusé « jamais dans cette session », il a cessé de demander. Donc :

- « jamais » (`reject_always`) est montré **avant** « refuser une fois », et un simple « Refuser » choisit « jamais » quand l'agent le propose ;
- Sidekicks compte les refus qu'un agent reçoit pendant un tour ; après deux, sa demande suivante porte une marque qui dit à la carte de proposer d'arrêter l'agent.

Le compte repart à chaque tour : un refus dans une conversation précédente ne dit rien de celle-ci.

## Arrêter arrête toujours

ACP exige que le client réponde « annulée » aux demandes de permission en attente quand il annule un tour. Certains agents attendent cette réponse avant de terminer le tour : si la réponse dépendait de la carte, un Arrêter pressé pendant qu'une carte est ouverte ne terminerait jamais le tour. Le client ACP répond donc « annulée » lui-même, au moment où il envoie `session/cancel`, quoi que fasse l'interface ; le canal ferme ses cartes en même temps. Une demande reçoit une seule réponse : un clic qui arrive après Arrêter est refusé plutôt qu'envoyé à un agent qui n'attend plus.

## La demande appartient à sa conversation

La carte apparaît sous la réponse que l'agent est en train d'écrire, pas dans une fenêtre par-dessus tout : les autres conversations continuent, et la question reste à côté de ce qui l'a amenée. Quand l'agent ne nomme que l'appel d'outil dans sa demande, Sidekicks la complète avec ce que la réponse montre déjà de cet appel (son titre et son genre).
