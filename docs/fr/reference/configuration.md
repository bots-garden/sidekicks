# Référence : le fichier de configuration

- **Version du format** : 1, inchangée depuis la version Go de Sidekicks : une configuration écrite pour elle se charge telle quelle.
- **Schéma** : [`crates/sidekicks-config/schema/config.schema.json`](../../../crates/sidekicks-config/schema/config.schema.json) (JSON Schema 2020-12), le contrat partagé avec la version Go.
- **Code** : la crate `sidekicks-config` (`cargo doc -p sidekicks-config --open` pour l'API).

Un fichier YAML décrit les agents avec lesquels Sidekicks peut converser, les channels créés au démarrage et quelques préférences. Les conversations, les messages et les sessions ACP n'y figurent pas.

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

## Enregistrement

Sidekicks enregistre le texte du fichier tel quel, après l'avoir vérifié : un fichier invalide n'est jamais écrit, et le précédent est conservé. Le fichier est remplacé d'un seul coup, si bien qu'un programme qui le lit n'en voit jamais la moitié. Les commentaires, les guillemets, l'ordre des clés et les entrées des agents non pris en charge restent exactement comme ils ont été écrits.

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
