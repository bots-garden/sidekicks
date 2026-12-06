# Référence : la barre d'état et le panneau des journaux

La barre d'état, en bas de la fenêtre, dit combien d'agents sont en marche ; le panneau Journaux, dans le dock, montre ce qu'un agent écrit sur sa sortie d'erreur. Les deux suivent les agents en direct, par les événements `agent:state` et `agent:log` ([les événements](evenements.md), [états des agents](etats-des-agents.md)). Le code est dans `sidekicks-ui` (`sidekicks_ui::agents`) et `sidekicks-app` (`sidekicks_app::agents`).

## La barre d'état

La ligne d'état a jusqu'à trois parties, séparées par `·` :

| Partie | Affichée | Exemple (anglais) | Exemple (français) |
| --- | --- | --- | --- |
| Les agents en marche : `starting`, `ready` ou `busy` | toujours | `● 2 active agents`, `● 1 active agent` | `● 2 agents actifs`, `● 1 agent actif` |
| Les agents dans l'état `error` | quand il y en a au moins un | `1 in error` | `1 en erreur` |
| Le fichier de configuration | quand il y en a un de chargé | `Configuration: config.yaml` | `Configuration : config.yaml` |

Elle change dès qu'un agent change d'état, quand un autre fichier de configuration est ouvert (`config:changed`), et avec la langue de l'interface. Elle est annoncée comme un état aux lecteurs d'écran.

## Le panneau Journaux

| Partie | Ce qu'elle fait |
| --- | --- |
| Un bouton par agent (par titre) | Choisit le journal affiché. Le premier agent de la configuration est affiché d'abord ; le bouton choisi est marqué comme activé. |
| Le journal | Les 200 dernières lignes que l'agent a écrites sur sa sortie d'erreur, les plus anciennes en premier, avec les lignes de son `afterStop` (préfixées `afterStop: `). Tant qu'il est vide : « Rien pour l'instant : le journal se remplit quand l'agent démarre. » |

Le panneau montre les lignes que Sidekicks a gardées quand il s'ouvre, puis chaque nouvelle ligne au moment où l'agent l'écrit. Sidekicks envoie les nouvelles lignes à l'interface **seulement tant que le panneau est affiché** : choisir un autre panneau ou replier le dock les arrête, et les lignes écrites entre-temps sont gardées (les 200 dernières) et affichées à la prochaine ouverture. Choisir un autre agent déplace la surveillance sur le journal de cet agent.

Sans aucun agent, le panneau dit « Aucun agent pour le moment. »

## Pour les développeurs

| Élément | Où | Rôle |
| --- | --- | --- |
| `AgentService` | `sidekicks_app::agents` | Ce que l'interface demande : les agents (`agents()`) et un journal à surveiller (`watch_log()`, qui donne les lignes gardées et une surveillance qui arrête les nouvelles quand on la lâche). |
| `ManagerAgents` | `sidekicks_app::agents` | Le service de l'application, sur le gestionnaire d'agents et les titres et icônes de la configuration. |
| `Agents` | `sidekicks_ui::agents` | La liste des agents et le journal affiché, en signaux ; fourni une fois au-dessus du shell (`Agents::new(service).provide()`), alimenté par le bus (`drain_events(receiver, move \|batch\| agents.apply(&batch))`). |
| `status_line` | `sidekicks_ui::agents` | La ligne d'état, pour `Shell(status = Signal::derive(status_line(move \|\| settings.file())))` ; le nom du fichier est lu par une fermeture, donc il suit un signal. |
| `Settings::file()` | `sidekicks_ui::settings` | Le nom du fichier de configuration en service, un signal tenu à jour par `Settings::apply` (`config:changed`). |
| `LogsPanel` | `sidekicks_ui::agents` | Le panneau Journaux du dock. |
