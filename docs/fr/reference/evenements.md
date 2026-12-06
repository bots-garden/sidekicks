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
| `message:updated`, `message:delta`, `usage:changed` | un message ; un changement d'un message en cours ; l'usage du contexte | ticket #40 | les deltas d'une même partie de message (prévu) |
| `permission:requested`, `permission:resolved` | une demande de permission ; son identifiant | ticket #41 | jamais (prévu) |
| `form:requested`, `form:resolved` | un formulaire ; son identifiant | ticket #43 | jamais (prévu) |
| `commands:changed` | les commandes `/` d'un agent | ticket #42 | — |

Seuls les événements voisins fusionnent : l'ordre de tout le reste est conservé.
