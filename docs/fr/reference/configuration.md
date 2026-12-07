# Référence : le fichier de configuration

- **Version du format** : 1, inchangée depuis la version Go de Sidekicks : une configuration écrite pour elle se charge telle quelle.
- **Schéma** : [`crates/sidekicks-config/schema/config.schema.json`](../../../crates/sidekicks-config/schema/config.schema.json) (JSON Schema 2020-12), le contrat partagé avec la version Go.
- **Code** : la crate `sidekicks-config` (`cargo doc -p sidekicks-config --open` pour l'API).

Un fichier YAML décrit les agents avec lesquels Sidekicks peut converser, les channels créés au démarrage et quelques préférences. Les conversations, les messages et les sessions ACP n'y figurent pas.

## Emplacement

Le fichier est cherché dans cet ordre ; la première source applicable l'emporte (une valeur vide compte comme absente) :

| # | Source | Exemple |
| --- | --- | --- |
| 1 | l'option de ligne de commande `--config <chemin>` | `sidekicks --config ~/agents/equipe.yaml` |
| 2 | la variable d'environnement `SIDEKICKS_CONFIG` | `SIDEKICKS_CONFIG=~/agents/equipe.yaml` |
| 3 | le dernier fichier ouvert depuis l'application, conservé dans les préférences ([plus bas](#préférences)) | — |
| 4 | l'emplacement par défaut : `<dossier de config utilisateur>/sidekicks/config.yaml` | macOS : `~/Library/Application Support/sidekicks/config.yaml` ; Linux : `$XDG_CONFIG_HOME/sidekicks/config.yaml`, ou `~/.config/sidekicks/config.yaml` ; Windows : `%AppData%\sidekicks\config.yaml` |

Pour les trois premières, `~` est votre dossier personnel et un chemin relatif part du dossier où la commande a été tapée.

Si le fichier par défaut n'existe pas, Sidekicks le crée, avec des commentaires en anglais qui expliquent chaque clé, aucun agent et un channel `general`. Un fichier existant n'est jamais modifié.

### Préférences

Sidekicks garde ses propres préférences, à part de la configuration, dans `<dossier de config utilisateur>/sidekicks/preferences.json`, à côté du fichier par défaut : le dernier fichier de configuration ouvert depuis l'application et les fichiers récents (8 au plus, le plus récent en premier, sans répétition). Le fichier est celui de la version Go, si bien que les deux versions le partagent. Un fichier absent ou abîmé équivaut à des préférences vides.

```json
{
  "lastOpened": "/Users/moi/equipe/config.yaml",
  "recent": [
    "/Users/moi/equipe/config.yaml",
    "/Users/moi/Library/Application Support/sidekicks/config.yaml"
  ]
}
```

## Clés

Les clés inconnues sont des **erreurs**, à tous les niveaux : une faute de frappe comme `comand:` est signalée, jamais ignorée en silence.

### Racine

| Clé | Type | Obligatoire | Défaut | Signification |
| --- | --- | --- | --- | --- |
| `version` | entier | oui | — | Version du format ; seule `1` existe. |
| `ui` | objet | non | | Préférences d'interface. |
| `limits` | objet | non | | Limites de ressources. |
| `agentTools` | objet | non | | Les outils que Sidekicks propose aux agents capables de les découvrir ([plus bas](#agenttools)). |
| `agentsFolder` | chemin | non | `~/Documents/Sidekicks-Agents` | Où les assistants qui créent des agents font un dossier par agent : absolu, `~/…`, ou relatif à ce fichier. |
| `agents` | liste d'agents | oui | | Les agents disponibles avec `@nom`. Peut être vide (`agents: []`). |
| `channels` | liste de channels | non | `[]` | Channels créés au démarrage s'ils n'existent pas encore. |

### `ui`

| Clé | Valeurs | Défaut | Signification |
| --- | --- | --- | --- |
| `theme` | `system`, `light`, `dark` | `system` | Thème de couleurs ; `system` suit le système d'exploitation. |
| `language` | `en`, `fr` | `en` | Langue de l'interface : ses libellés et les messages sur ce fichier. |

### `limits`

| Clé | Type | Défaut | Signification |
| --- | --- | --- | --- |
| `maxRunningAgents` | entier ≥ 1 | `2` | Combien d'agents peuvent tourner en même temps. |
| `stopIdleAgentsAfter` | durée ([plus bas](#durées)) | `10m` | Arrête un agent inutilisé depuis ce délai. `0` ne l'arrête jamais. |
| `maxAgentHandoffs` | entier, de 0 à 10 | `3` | Dans un channel, combien de fois un même message peut passer d'agent en agent : un agent dont la réponse mentionne un autre membre avec `@nom` lui passe la parole. `0` désactive. |

### `agentTools`

Les outils que Sidekicks propose aux agents capables de les découvrir (aujourd'hui, les agents mini-me). Sidekicks lit ces clés pour qu'un fichier écrit pour la version Go se charge ; les outils eux-mêmes arrivent dans une version ultérieure, et d'ici là ces clés sont sans effet.

| Clé | Type | Défaut | Signification |
| --- | --- | --- | --- |
| `enabled` | booléen | `true` | `false` : aucun outil n'est proposé. |
| `offer` | liste de noms d'outils | tous | Seulement ces outils sont proposés ; une liste vide n'en propose aucun. Les noms : `memory_pressure`, `about_sidekicks`, `current_channel`, `list_channels`, `list_agents`, `search_messages`. |

### Un agent

| Clé | Type | Obligatoire | Défaut | Signification |
| --- | --- | --- | --- | --- |
| `name` | identifiant | oui | | Minuscules, chiffres, `-`, `_` ; commence par une lettre ; 32 caractères au plus. Sert dans `@nom` et `/nom:commande`. **Unique.** |
| `title` | texte | non | `name` | Nom affiché dans l'interface. |
| `icon` | texte, 16 caractères au plus | non | | Un emoji, une lettre, ou `logo:<nom>` pour un logo fourni par Sidekicks (`claude`, `gemini`, `antigravity`, `openai`, `mistral`, `copilot`). Sans lui, la première lettre de `title` est affichée dans un rond. |
| `description` | texte | non | | Une phrase affichée dans la liste `@`. |
| `command` | texte | oui | | Le programme qui sert ACP sur stdio : un nom seul est cherché dans le `PATH`, un chemin est relatif à ce fichier. Pour un agent dans une sandbox sbx, `sbx`. |
| `args` | liste de textes | non | `[]` | Ses arguments, transmis tels quels. |
| `env` | dictionnaire texte → texte | non | | Variables d'environnement supplémentaires. |
| `afterStop` | liste de textes, au moins un | non | | Commande lancée à chaque fin du processus de l'agent : le programme (résolu comme `command`), puis ses arguments. |
| `workspace` | chemin | non | le dossier de ce fichier | Le dossier de l'agent sur cet ordinateur, celui que sa sandbox monte. |
| `protect` | liste de textes | non | | Fichiers du dossier de l'agent que l'interface ne peut ni modifier ni supprimer : chemins relatifs au dossier, ou motifs (`*` et `?` dans un nom, `**` pour un nombre quelconque de dossiers). |
| `runtime` | objet | non | `{type: local}` | Où tourne l'agent ([plus bas](#runtime)). |

### `runtime`

| `type` | Clés supplémentaires | Pris en charge |
| --- | --- | --- |
| `sbx` | `sandbox` (obligatoire), `workspacePath`, `lifecycle` | **oui** : l'agent tourne dans une sandbox Docker (`sbx`). |
| `local` | aucune | **non** |
| `container` | `container` (obligatoire), `workspacePath`, `lifecycle` | **non** |

`workspacePath` est le chemin absolu du workspace dans la sandbox ; par défaut, celui de `workspace` (sbx monte le dossier au même chemin).

**Seuls les agents dans une sandbox sbx sont pris en charge.** Un agent dont le `type` est `local` — c'est aussi ce que reçoit un agent sans `runtime` — ou `container` se charge quand même : il est listé, affiché en état d'erreur avec un message qui explique pourquoi, et jamais démarré. Son entrée n'est **jamais supprimée ni réécrite** quand Sidekicks enregistre le fichier, si bien qu'une configuration partagée avec la version Go continue d'y fonctionner.

### `runtime.lifecycle`

Commandes facultatives qui gèrent la sandbox de l'agent. Chaque commande est une liste : le programme (un nom seul est cherché dans le `PATH`, un chemin est relatif à ce fichier), puis ses arguments.

| Clé | Type | Défaut | Signification |
| --- | --- | --- | --- |
| `folder` | chemin | `workspace` | Dossier où les commandes sont lancées. |
| `create` | liste de textes, au moins un | | Crée la sandbox quand elle n'existe pas. |
| `stop` | liste de textes, au moins un | | L'arrête. |
| `remove` | liste de textes, au moins un | | La supprime. |

```yaml
runtime:
  type: sbx
  sandbox: milo-sbx
  lifecycle:
    folder: /Users/moi/agents/milo   # où se trouve sbxenv.yaml
    create: [sbx, env, create, --force]
    stop: [sbx, stop, milo-sbx]
    remove: [sbx, env, rm, --force]
```

### Un channel

| Clé | Type | Obligatoire | Signification |
| --- | --- | --- | --- |
| `name` | texte, 1 à 64 caractères | oui | Affiché `#nom`. **Unique.** Peut contenir des accents et des espaces. |
| `description` | texte | non | Affichée au survol du nom du channel. |
| `agents` | liste de noms d'agents | non | Membres invités à la création du channel. Chacun doit être le `name` d'un agent. Pas de doublon. |

## Durées

`stopIdleAgentsAfter` prend une durée écrite comme dans la version Go : un nombre suivi d'une unité, `ms`, `s`, `m` ou `h`, éventuellement plusieurs à la suite, et le nombre peut avoir une partie décimale. `0`, nombre ou texte, veut dire « jamais ».

| Écrit | Signifie |
| --- | --- |
| `30s` | 30 secondes |
| `10m` | 10 minutes |
| `1h30m` | 1 heure 30 minutes |
| `1.5h` | 1 heure 30 minutes |
| `250ms` | un quart de seconde |
| `0` ou `"0"` | jamais |

Un espace, une unité en toutes lettres (`10 minutes`), un nombre sans unité autre que `0` ou un nombre négatif est une erreur.

## Chemins

- Un chemin relatif est résolu **par rapport au dossier du fichier de configuration**, jamais par rapport au dossier courant : un dossier qui contient une configuration et ses agents peut être déplacé d'un seul tenant.
- `~` en début de chemin (`~` seul ou `~/…`) est votre dossier personnel.
- `command` et le premier mot d'`afterStop` et des commandes de `lifecycle` : un nom seul (`sbx`, `mm`) est cherché dans le `PATH` au démarrage de l'agent ; tout ce qui contient `/` ou commence par `~` est un chemin, résolu comme ci-dessus.
- `args` est transmis tel quel, sans réécriture.

## Validation

Sidekicks vérifie le fichier dans cet ordre, et signale tous les problèmes de la première vérification qui échoue :

1. **La syntaxe YAML** : le fichier doit être du YAML dont le premier niveau est un dictionnaire.
2. **Le schéma** : les clés, types, valeurs et clés obligatoires ci-dessus (`config.schema.json`, le même que celui de la version Go).
3. **Les règles que le schéma ne peut pas exprimer** : les noms d'agents sont uniques ; les noms de channels sont uniques ; chaque nom de la liste `agents` d'un channel est le nom d'un agent.

Un fichier qui a des erreurs n'est pas utilisé : la configuration précédente reste en service, et Sidekicks n'écrit jamais le fichier dans cet état.

Les **avertissements** n'empêchent pas d'utiliser le fichier ; le reste fonctionne :

| Avertissement | Quand |
| --- | --- |
| Runtime non pris en charge | Un agent dont le `runtime.type` est `local` ou `container`, ou qui n'a pas de `runtime`. Il est affiché en état d'erreur et jamais démarré ; son entrée est gardée telle quelle. Les autres agents continuent de fonctionner. |
| Commande introuvable | La `command` (ou le premier mot d'`afterStop`) d'un agent pris en charge n'est ni un fichier (pour un chemin) ni un exécutable du `PATH` (pour un nom seul). Elle peut être installée plus tard. |
| Outil inconnu | Un nom d'`agentTools.offer` n'est pas un des outils ; les autres noms fonctionnent. |
| Logo inconnu | Un `icon: logo:<nom>` désigne un logo que Sidekicks ne fournit pas ; l'agent affiche une lettre. |

### Messages

Chaque problème donne sa ligne et sa clé, dans la langue de `ui.language` (l'anglais par défaut), et dit comment le corriger. Une clé inconnue est signalée sur la clé elle-même, avec la clé connue la plus proche quand elle est à deux lettres au plus.

| Problème | Message (anglais) | Message (français) |
| --- | --- | --- |
| `name: Alice Smith` | line 3 — agents[0].name: "Alice Smith" is not a valid name: lowercase letters, digits, "-" or "_", no space, starting with a letter (e.g. "alice") | ligne 3 — agents[0].name : « Alice Smith » n'est pas un nom valide : minuscules, chiffres, « - » ou « _ », sans espace, en commençant par une lettre (ex. « alice ») |
| `comand: mm` | line 4 — agents[0].comand: unknown key "comand"; did you mean "command"? | ligne 4 — agents[0].comand : clé inconnue « comand » ; vouliez-vous dire « command » ? |
| `command` manquante | line 3 — agents[0]: the key "command" is missing | ligne 3 — agents[0] : il manque la clé « command » |
| `stopIdleAgentsAfter: 5` | line 3 — limits.stopIdleAgentsAfter: "5" is not a valid duration (e.g. 30s, 10m, 1h30m, or 0) | ligne 3 — limits.stopIdleAgentsAfter : « 5 » n'est pas une durée valide (ex. 30s, 10m, 1h30m, ou 0) |
| `sandbox:` avec `type: local` | line 7 — agents[0].runtime.sandbox: the key "sandbox" makes no sense with this runtime type | ligne 7 — agents[0].runtime.sandbox : la clé « sandbox » n'a pas de sens avec ce type de runtime |
| deux agents nommés `a` | line 5 — agents[1].name: there is already an agent called "a"; names must be unique | ligne 5 — agents[1].name : il y a déjà un agent nommé « a » ; les noms doivent être uniques |
| `agents: [bob]` dans un channel, sans agent `bob` | line 5 — channels[0].agents[0]: no agent is called "bob" | ligne 5 — channels[0].agents[0] : aucun agent ne s'appelle « bob » |
| `type: container` (avertissement) | line 8 — agents[1].runtime.type: the agent "box" runs with the runtime "container", which Sidekicks does not support: only agents in an sbx sandbox can start (runtime: type: sbx). Its entry is kept as written. | ligne 8 — agents[1].runtime.type : l'agent « box » utilise le runtime « container », que Sidekicks ne prend pas en charge : seuls les agents dans une sandbox sbx peuvent démarrer (runtime: type: sbx). Son entrée est gardée telle quelle. |

Une erreur de syntaxe YAML est signalée en anglais quand le fichier ne peut pas être lu assez loin pour trouver son `ui.language`.

## Enregistrement

Sidekicks enregistre le texte du fichier tel quel, après l'avoir vérifié avec toutes les règles ci-dessus : un fichier qui a des erreurs n'est jamais écrit, et le précédent est conservé. Le fichier est remplacé d'un seul coup, si bien qu'un programme qui le lit n'en voit jamais la moitié. Les commentaires, les guillemets, l'ordre des clés et les entrées des agents non pris en charge restent exactement comme ils ont été écrits.

## Ajouter et retirer un agent

Les assistants qui créent un agent ajoutent son entrée à la fin de `agents`, et retirer un agent enlève son entrée, ainsi que son nom dans les `agents` de chaque canal. Les deux modifient le texte sur place : toutes les autres lignes du fichier restent exactement comme elles ont été écrites, commentaires, guillemets, emoji et entrées des agents non pris en charge compris. Un `agents: []` vide devient une liste d'entrées ; un fichier sans `agents` en reçoit un. Le résultat est vérifié comme un enregistrement : un agent dont le nom est déjà pris est refusé et rien n'est écrit.

Une différence avec la version Go : le commentaire écrit juste au-dessus d'une entrée retirée reste dans le fichier.

## Rechargement

Sidekicks surveille le fichier et le recharge environ 0,2 seconde après chaque enregistrement, par Sidekicks ou par un autre éditeur (un enregistrement en plusieurs étapes compte une fois). Un fichier valide est pris en compte aussitôt ; un fichier qui a des erreurs laisse la configuration précédente en service, et ses problèmes sont affichés. Un agent en marche garde la définition avec laquelle il a démarré : quand un enregistrement la change, ou change les outils offerts aux agents (`agentTools`), l'agent est marqué « à redémarrer pour appliquer les changements » dans le panneau des agents jusqu'à ce qu'il soit redémarré. Les agents ajoutés ou retirés, et les nouvelles limites, sont pris en compte aussitôt ([états des agents](etats-des-agents.md)).

## Exemple complet

```yaml
version: 1

ui:
  theme: system
  language: fr

limits:
  maxRunningAgents: 2
  stopIdleAgentsAfter: 10m

agents:
  - name: claude
    title: Claude
    icon: logo:claude
    description: Écrit des textes et du code
    command: sbx
    args: [env, exec, -i, /Users/moi/agents/claude, --, claude-agent-acp]
    workspace: /Users/moi/agents/claude
    runtime:
      type: sbx
      sandbox: claude
      lifecycle:
        create: [sbx, env, create, --force]
        remove: [sbx, env, rm, --force]

  # Écrit pour la version Go : se charge, affiché en état d'erreur, gardé tel quel.
  - name: alice
    command: mm
    args: ["-acp", "-config", "agent.yaml"]
    workspace: ./agents/alice

channels:
  - name: général
    agents: [claude]
```

## Où les programmes sont cherchés

Une application ouverte depuis le Finder ou un lanceur n'hérite pas du PATH de votre shell. Au démarrage, Sidekicks demande son PATH à votre shell de connexion (`$SHELL -i -l`, ou `/bin/zsh` sur macOS et `/bin/sh` ailleurs quand `SHELL` n'est pas défini), en attendant au plus 3 secondes, et cherche les programmes (`sbx`, la `command` d'un agent, `afterStop`) dans, dans cet ordre : ce PATH, le PATH dont Sidekicks a hérité, puis `/opt/homebrew/bin`, `/usr/local/bin`, `~/.local/bin`, `~/.docker/bin`, `~/bin`. Un shell plus lent, ou qui n'affiche rien, est ignoré. Sous Windows, le PATH hérité est utilisé tel quel.
