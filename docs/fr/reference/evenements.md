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
| `config:changed` | chemin, valide, problèmes | `sidekicks-events` (`ConfigChanged`) | toujours : le dernier rechargement l'emporte |
| `agent:state` | agent, état (stopped, starting, ready, busy, error), erreur | `sidekicks-events` (`AgentState`) | même agent : le dernier état l'emporte |
| `agent:log` | agent, ligne | `sidekicks-events` (`AgentLog`) | jamais |
| `agent:progress` | agent, étape (checking, preparing, connecting), ligne, depuis | `sidekicks-events` (`AgentProgress`) | même agent : la dernière étape l'emporte |
| `workspace:changed` | agent | `sidekicks-events` (`WorkspaceChanged`) | même agent |
| `terminal:output` | terminal, données | `sidekicks-events` (`TerminalOutput`) | même terminal : données ajoutées à la suite |
| `terminal:exit` | terminal | `sidekicks-events` (`TerminalExit`) | jamais |
| `channels:changed`, `turn:changed` | la liste des canaux ; le tour d'un canal | `sidekicks-channels` (ticket #68) | — |
| `message:updated` | le message entier : identifiant, canal, agent, rôle (user, agent, system), parties, terminé, raison d'arrêt, erreur | `sidekicks-channels` (`ChannelEvent::MessageUpdated`, `Message`) | même message : la dernière version l'emporte |
| `message:delta` | canal, identifiant du message, indice de la partie, genre de la partie (text, thought, tool, plan), changement : texte ajouté à la suite ou partie remplacée en entier | `sidekicks-channels` (`ChannelEvent::MessageDelta`, `MessageDelta`) | même partie du même message : le texte ajouté s'ajoute à la suite, une partie remplacée l'emporte (le texte ajouté ensuite s'y ajoute) |
| `usage:changed` | canal, agent, usage (jetons utilisés, taille de la fenêtre ; 0 quand elle est inconnue) | `sidekicks-channels` (`ChannelEvent::UsageChanged`, `UsageChanged`) | même agent dans le même canal : le dernier usage l'emporte |
| `permission:requested`, `permission:resolved` | une demande de permission ; son identifiant | ticket #41 | jamais (prévu) |
| `form:requested`, `form:resolved` | un formulaire ; son identifiant | ticket #43 | jamais (prévu) |
| `commands:changed` | les commandes `/` d'un agent | ticket #42 | — |

Seuls les événements voisins fusionnent : l'ordre de tout le reste est conservé. Un `message:delta` ne fusionne jamais avec un `message:updated` du même message : un message terminé ne passe donc jamais devant ses derniers fragments.

## Les messages et leurs deltas

Les événements de message sont construits à partir de ce qu'un agent diffuse. `sidekicks-acp` transmet chaque `session/update` sous la forme d'un `Update` (un fragment de message ou de réflexion, un appel d'outil et ses mises à jour avec leur genre et leur état, le plan, l'usage, les commandes `/`) ; `Message::apply(&update)` l'ajoute au message en cours de réponse et renvoie le `MessageDelta` à émettre :

| Update | Effet sur le message | Changement dans le delta |
| --- | --- | --- |
| fragment de message ou de réflexion | ajouté à la dernière partie quand elle est du même genre, sinon une nouvelle partie | le fragment (`Append`) |
| appel d'outil | une nouvelle partie outil | la partie entière (`Replace`) |
| mise à jour d'un appel d'outil | la partie de cet appel change (une nouvelle partie quand l'appel n'a jamais été annoncé) | la partie entière (`Replace`) |
| plan | remplace la partie plan (une nouvelle partie la première fois) | la partie entière (`Replace`) |
| usage, commandes | aucun : ce sont `usage:changed` et `commands:changed` | pas de delta |

L'interface tient sa copie du message à jour avec `Message::apply_delta` ; appliquer les deltas fusionnés donne le même message que les appliquer un par un.
