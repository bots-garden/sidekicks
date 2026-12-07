# Référence : états et transitions des agents

Sidekicks démarre un agent la première fois qu'on en a besoin, en garde un nombre limité en marche, et arrête ceux qui restent inutilisés. Cette page liste les états d'un agent, ce qui le fait passer de l'un à l'autre, et les événements que reçoit l'interface. Le code est dans la crate `sidekicks-agents` (`Manager`).

Seuls les agents dans des sandboxes Docker sont démarrés (`runtime: type: sbx` dans [le fichier de configuration](configuration.md)). L'agent est démarré avec sa `command` et ses `args` exactement comme le fichier les écrit, par exemple `sbx env exec -i -w <workspace> <dossier> -- claude-agent-acp`. Son `PATH` est celui du shell de connexion de la personne, suivi de celui de Sidekicks et des dossiers d'installation habituels de `sbx` (`/opt/homebrew/bin`, `/usr/local/bin`, `~/.local/bin`…), donc `sbx` est trouvé même quand Sidekicks est ouvert depuis le Finder ; un `env` qui fixe `PATH` garde le sien.

## États

| État | Signification |
| --- | --- |
| `stopped` | Aucun processus. L'état initial de tout agent pris en charge. |
| `starting` | Le processus est lancé et la poignée de main ACP (`initialize`) est en cours. |
| `ready` | En marche et inoccupé. |
| `busy` | En marche et utilisé par au moins une conversation. |
| `error` | Le démarrage a échoué, le processus s'est arrêté tout seul, ou le runtime de l'agent n'est pas pris en charge. L'état porte la raison. |

## Transitions

| De | Événement | Vers |
| --- | --- | --- |
| `stopped`, `error` | démarrage demandé (première utilisation, ou le bouton de démarrage) | `starting` |
| `starting` | la poignée de main réussit | `ready`, ou `busy` quand le démarrage était pour une conversation |
| `starting` | la poignée de main échoue, protocole autre qu'ACP version 1, pas de réponse en 30 secondes | `error` |
| `ready` | utilisé par une conversation | `busy` |
| `busy` | la dernière conversation qui l'utilise a fini | `ready` |
| `ready`, `busy` | arrêt demandé, Sidekicks quitte | `stopped` |
| `ready` | inutilisé pendant `limits.stopIdleAgentsAfter` (vérifié toutes les 30 secondes ; `0` ne l'arrête jamais) | `stopped` |
| `ready` | un autre agent doit démarrer, la limite est atteinte, et celui-ci est l'agent inoccupé utilisé le moins récemment | `stopped` |
| `ready`, `busy` | le processus s'arrête tout seul ou est tué de l'extérieur (remarqué aussitôt, sans parler à l'agent), ou une conversation trouve l'agent arrêté | `error`, avec le code de sortie et les dernières lignes de la sortie d'erreur ; `afterStop` s'exécute (jamais redémarré automatiquement) |
| `starting` | arrêt demandé | `stopped` une fois le démarrage terminé |
| tous | un autre fichier de configuration est ouvert (Ouvrir…, Fichiers récents) | `stopped` (même les occupés) ; puis les agents du nouveau fichier, tous `stopped` |
| tous | l'agent est retiré de la configuration | `stopped`, puis il n'est plus listé |

Un agent dans l'état `error` est redémarré la prochaine fois qu'on en a besoin, sauf un agent dont le runtime n'est pas pris en charge (ci-dessous).

## La limite d'agents en marche

Au plus `limits.maxRunningAgents` agents tournent en même temps (`starting`, `ready` et `busy` comptent). Quand un autre agent doit démarrer à la limite, l'agent `ready` utilisé le moins récemment est arrêté pour faire de la place. Quand tous les agents en marche sont `busy`, rien n'est arrêté et le démarrage est refusé avec :

```text
too many agents running: 2 agent(s) busy (claude, codex), the limit is 2
```

## Runtimes non pris en charge

Un agent dont le `runtime.type` est `local` (c'est aussi ce que reçoit un agent sans `runtime`) ou `container` est listé, est dans l'état `error` dès le départ, et n'est jamais démarré. Son message est dans la langue de l'interface (`ui.language`) :

| Langue | Message |
| --- | --- |
| Anglais | This agent uses the runtime "local", which Sidekicks does not run: only agents in Docker sandboxes are supported (runtime: type: sbx). Its entry is kept in the configuration as written. |
| Français | Cet agent utilise le runtime « local », que Sidekicks ne lance pas : seuls les agents dans des sandboxes Docker sont pris en charge (runtime: type: sbx). Son entrée est gardée telle quelle dans la configuration. |

## Arrêter un agent

Arrêter un agent ferme sa connexion : son entrée standard est fermée, puis son groupe de processus reçoit `SIGTERM`, puis `SIGKILL`. Un agent encore en marche 5 secondes après le début de l'arrêt est tué, et son journal le dit.

Chaque fois que le processus d'un agent se termine — arrêté, évincé, planté, ou parce que Sidekicks quitte — sa commande `afterStop`, s'il en a une, tourne dans le `workspace` de l'agent, avec l'`env` de l'agent ajouté à l'environnement de Sidekicks. Ce qu'elle affiche va dans le journal de l'agent, préfixé par `afterStop: `, suivi de son code de sortie quand il n'est pas 0. Elle est arrêtée au bout de 30 secondes.

## Quitter

Quand Sidekicks quitte :

1. plus aucun agent n'est confié à une conversation ;
2. chaque tour en cours est annulé (`session/cancel`), et les conversations ont 5 secondes pour les terminer ;
3. tous les agents sont arrêtés en même temps ; celui qui tourne encore après 5 secondes est tué ;
4. une fois son propre processus terminé, le `afterStop` de chaque agent tourne (30 secondes au plus), en même temps que ceux des autres.

Quitter prend donc au plus 5 + 5 + 30 secondes, quoi que fassent les agents. Sidekicks quitte ainsi quand sa fenêtre est fermée.

## Quand la configuration change

Quand le fichier est enregistré (dans Sidekicks ou un autre éditeur) et qu'il est valide, les agents le suivent aussitôt : un agent ajouté est listé `stopped`, un agent retiré est arrêté (son `afterStop` s'exécute) et n'est plus listé, et les nouvelles limites (`maxRunningAgents`, `stopIdleAgentsAfter`) s'appliquent. Un agent en marche garde la définition avec laquelle il a démarré ; sa nouvelle définition sert à son prochain démarrage. Un tel agent est nommé dans le `restartToApply` de `config:changed`, et le panneau des agents affiche « à redémarrer pour appliquer les changements » ([le panneau des agents](panneau-des-agents.md)).

## Journaux

Les lignes qu'un agent écrit sur sa sortie d'erreur, et les lignes de son `afterStop`, sont gardées par agent : les 200 dernières. Elles sont envoyées à l'interface sous forme d'événements `agent:log` **seulement tant qu'un panneau affiche le journal de cet agent** ; le panneau reçoit les lignes gardées à son ouverture.

## Événements

| Événement | Envoyé quand |
| --- | --- |
| `agent:state` | Un agent change d'état ; porte le message d'erreur dans l'état `error`. |
| `agent:progress` | Un agent qui démarre se connecte (étape `connecting`) ou écrit une ligne pendant son démarrage. |
| `agent:log` | Un agent (ou son `afterStop`) écrit une ligne, pendant que son journal est affiché. |

Les contenus et la façon dont ils fusionnent sont dans [la référence des événements](evenements.md).
