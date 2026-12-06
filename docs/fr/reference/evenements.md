# Référence : les événements

Tout ce que le domaine signale à l'interface passe par le bus d'événements de `sidekicks-events`. L'API (traits, types, exemples) est documentée dans le code : `cargo doc -p sidekicks-events --open`. Cette page liste le catalogue et les règles de fusion.

## Le bus

| Élément | Rôle |
| --- | --- |
| `Emitter<E>` | Le trait dont dépendent les crates du domaine : `emit(event)`, ne bloque jamais, n'échoue jamais. Toute fermeture `Fn(E)` en est un. |
| `channel::<E>()` | Crée le bus : un `ChannelEmitter<E>` (cloné dans le domaine) et un `EventReceiver<E>` (le bout de l'interface). Non borné. |
| `EventReceiver::next_batch()` | Attend un événement, puis prend tout ce qui attend et fusionne les événements voisins ; `None` quand tous les émetteurs ont disparu. |
| `EventReceiver::try_batch()` | La même chose sans attendre ; vide quand rien n'attend. |
| `EventReceiver::backlog()` | Combien d'événements attendent ; proche de zéro tant que l'interface suit. |
| `Coalesce` / `coalesce` | Quels événements voisins fusionnent en un seul. |
| `Named` / `EventName` | Le nom d'un événement dans le catalogue (`agent:state`…). |
| `Recorder<E>` | Un émetteur qui garde tous les événements, pour les tests (`all`, `named`, `take`). |
| `Mapped` | Convertit l'événement d'une crate dans le type d'événement de l'application. |
| `Discard` | Jette tous les événements. |

Un événement émis après la disparition du récepteur est jeté sans bruit ; `ChannelEmitter::is_closed()` le signale au domaine.

## Du côté de l'interface

`sidekicks_ui::bridge::drain_events(receiver, apply)` lance une tâche sur le fil de l'interface, rattachée à la vue où elle est appelée, qui boucle sur `next_batch()` et donne chaque lot à `apply`, qui écrit les signaux d'un coup. Démonter la vue termine la tâche et libère le récepteur. L'interface accède au bus par `sidekicks_app::events` (une réexportation), jamais par `sidekicks-events` directement.

## Le catalogue

Les noms sont ceux de l'application Go.

| Nom | Contenu | Défini dans | Fusionne avec l'événement suivant quand |
| --- | --- | --- | --- |
| `config:changed` | chemin, valide, problèmes, agents, canaux, agents à redémarrer | `sidekicks-events` (`ConfigChanged`) | toujours : le dernier rechargement l'emporte, les agents à redémarrer des deux sont gardés |
| `agent:state` | agent, état (stopped, starting, ready, busy, error), erreur | `sidekicks-events` (`AgentState`) | même agent : le dernier état l'emporte |
| `agent:log` | agent, ligne | `sidekicks-events` (`AgentLog`) | jamais |
| `agent:progress` | agent, étape (checking, preparing, connecting), ligne, depuis | `sidekicks-events` (`AgentProgress`) | même agent : la dernière étape l'emporte |
| `workspace:changed` | agent | `sidekicks-events` (`WorkspaceChanged`) | même agent |
| `terminal:output` | terminal, données | `sidekicks-events` (`TerminalOutput`) | même terminal : données ajoutées à la suite |
| `terminal:exit` | terminal | `sidekicks-events` (`TerminalExit`) | jamais |
| `channels:changed` | la liste des canaux | `sidekicks-channels` (ticket #68) | — |
| `turn:changed` | canal, occupé ou non, l'agent qui répond, nombre de messages de la personne en attente | `sidekicks-channels` (`ChannelEvent::TurnChanged`, `TurnChanged`) | même canal : le dernier état l'emporte |
| `message:updated` | le message entier : identifiant, canal, agent, rôle (user, agent, system), parties, terminé, en attente, raison d'arrêt (sur un message de la personne, `Cancelled` = jamais envoyé), erreur | `sidekicks-channels` (`ChannelEvent::MessageUpdated`, `Message`) | même message : la dernière version l'emporte |
| `message:delta` | canal, identifiant du message, indice de la partie, genre de la partie (text, thought, tool, plan), changement : texte ajouté à la suite ou partie remplacée en entier | `sidekicks-channels` (`ChannelEvent::MessageDelta`, `MessageDelta`) | même partie du même message : le texte ajouté s'ajoute à la suite, une partie remplacée l'emporte (le texte ajouté ensuite s'y ajoute) |
| `usage:changed` | canal, agent, usage (jetons utilisés, taille de la fenêtre ; 0 quand elle est inconnue) | `sidekicks-channels` (`ChannelEvent::UsageChanged`, `UsageChanged`) | même agent dans le même canal : le dernier usage l'emporte ; la jauge du contexte de la conversation le suit ([la conversation](la-conversation.md)) |
| `permission:requested` | la demande : identifiant (`p-1`…), canal, agent, message sous lequel elle se place, appel d'outil (identifiant, titre, genre, entrée brute et l'entrée telle qu'une personne la lit, emplacements), options dans l'ordre où les montrer, refus déjà donnés pendant le tour | `sidekicks-channels` (`ChannelEvent::PermissionRequested`, `Permission`) | jamais |
| `permission:resolved` | identifiant, canal, agent, issue (l'option choisie et son genre, ou annulée), refus pendant le tour | `sidekicks-channels` (`ChannelEvent::PermissionResolved`, `PermissionResolved`) | jamais |
| `form:requested`, `form:resolved` | un formulaire ; son identifiant | ticket #43 | jamais (prévu) |
| `commands:changed` | les commandes `/` d'un agent | ticket #42 | — |

Seuls les événements voisins fusionnent : l'ordre de tout le reste est conservé. Un `message:delta` ne fusionne jamais avec un `message:updated` du même message : un message terminé ne passe donc jamais devant ses derniers fragments.

## Les messages et leurs deltas

Les événements de message sont construits à partir de ce qu'un agent diffuse. `sidekicks-acp` transmet chaque `session/update` sous la forme d'un `Update` (un fragment de message ou de réflexion, un appel d'outil et ses mises à jour avec leur genre, leur état, leur entrée, leur sortie, leurs emplacements et leurs diffs, le plan, l'usage, les commandes `/`) ; `Message::apply(&update)` l'ajoute au message en cours de réponse et renvoie le `MessageDelta` à émettre :

| Update | Effet sur le message | Changement dans le delta |
| --- | --- | --- |
| fragment de message ou de réflexion | ajouté à la dernière partie quand elle est du même genre, sinon une nouvelle partie | le fragment (`Append`) |
| appel d'outil | une nouvelle partie outil | la partie entière (`Replace`) |
| mise à jour d'un appel d'outil | la partie de cet appel change sur place, seulement dans les champs que donne la mise à jour ; un contenu donné remplace la sortie et les diffs (une nouvelle partie quand l'appel n'a jamais été annoncé) | la partie entière (`Replace`) |
| plan | remplace la partie plan (une nouvelle partie la première fois) | la partie entière (`Replace`) |
| usage, commandes | aucun : ce sont `usage:changed` et `commands:changed` | pas de delta |

L'interface tient sa copie du message à jour avec `Message::apply_delta` ; appliquer les deltas fusionnés donne le même message que les appliquer un par un.

## Les demandes de permission

`Permissions` (dans `sidekicks-channels`) garde les demandes de permission qui attendent la personne. Le gestionnaire de session d'un canal passe chaque `session/request_permission` de son agent à `Permissions::request`, qui émet `permission:requested` et rend le futur qu'attend la connexion.

| Appel | Effet | Événement |
| --- | --- | --- |
| `request(channel, agent, answer, request)` | enregistre la demande (`p-1`, `p-2`…), trie ses options, complète son titre et son genre à partir de la réponse en cours d'écriture quand l'agent n'a nommé que l'appel d'outil | `permission:requested` |
| `answer(id, option)` | transmet le choix de la personne à l'agent ; refusé quand la demande n'attend plus (`NotPending`) ou ne propose pas l'option (`UnknownOption`) ; un refus (`reject_once` ou `reject_always`) compte pour cet agent pendant ce tour | `permission:resolved` (l'option et son genre) |
| `cancel(channel, agent)` | Arrêter : répond « annulée » à chaque demande du canal (d'un seul agent quand il est donné) | `permission:resolved` (annulée), une fois par demande |
| `begin_turn(channel, agent)` | le compte de refus de l'agent repart de zéro | aucun |
| `pending(channel)` | les demandes qui attendent encore, pour une vue ouverte en retard | aucun |

Règles :

- **Les options sont choisies par genre, jamais par position.** Elles sont montrées dans cet ordre : autoriser une fois, toujours autoriser, puis « jamais » (`reject_always`) **avant** « refuser une fois » (`reject_once`) ; un simple « Refuser » choisit « jamais » quand l'agent le propose (`Permission::reject_option`).
- **Une demande reçoit une seule réponse.** Une deuxième réponse, ou une réponse après Arrêter, est refusée. Quand la connexion cesse d'attendre (le tour de l'agent a été annulé), la demande est résolue « annulée ».
- **Arrêter termine toujours le tour.** `Connection::cancel` (dans `sidekicks-acp`) envoie `session/cancel` et répond lui-même « annulée » aux demandes ouvertes de la session, comme ACP l'exige : un agent qui attend cette réponse termine son tour.
- **Après `PROPOSE_STOP_AFTER` (2) refus pendant un tour**, la demande suivante de cet agent a `propose_stop()` à vrai : la carte propose d'arrêter l'agent, car un petit modèle refusé une fois redemande encore et encore.
