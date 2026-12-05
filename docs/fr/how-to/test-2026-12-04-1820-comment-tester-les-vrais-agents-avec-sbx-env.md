# Comment tester les vrais agents avec `sbx env` et la sonde ACP

> **Guide de test — 2026-12-04 18:20 CET**, pour le dépôt au commit `92ded80` (branche `20-store-spike`, qui porte `spikes/acp-probe` avec `ACP_CWD`). Il remplace [le guide de 17:55](test-2026-12-04-1755-comment-tester-les-vrais-agents.md), qui utilisait `sbx exec` et un nom de sandbox ; ici tout part du `sbxenv.yaml` de chaque agent. Quand la sonde ou les agents changent, écrivez un nouveau fichier `test-<date>-<heure>-…`.

Ce guide montre comment lancer la sonde ACP (ticket #19, ADR 0003) contre chaque agent de démo de `agents/` : Claude, Antigravity, Codex et mini-me. Le sandbox d'un agent est décrit par le `sbxenv.yaml` de son dossier ; les commandes nomment donc ce **dossier**, pas le sandbox : `sbx env create` le construit, `sbx env exec` y lance un programme, `sbx env rm` le supprime. La sonde démarre l'agent avec `sbx env exec -i <dossier> -- <programme>`, parle ACP (`initialize`, `session/new`, un prompt) et affiche ce qui est revenu. Il s'adresse aux personnes qui développent Sidekicks, sur une machine où `sbx` est installé (le sandbox de développement n'en a pas).

## Ce que vous vérifiez

| Agent | Dossier | Programme | État |
| --- | --- | --- | --- |
| Claude | `agents/claude` | `claude-agent-acp` | **fonctionne** (2026-12-04, macOS ; d'abord avec `sbx exec -i`, puis avec `sbx env exec` d'après le propriétaire) |
| Antigravity | `agents/antigravity` | `agy acp` | **fonctionne** (rapporté par le propriétaire, 2026-12-04) |
| Codex | `agents/codex` | `codex-acp` | **fonctionne** (rapporté par le propriétaire, 2026-12-04) |
| mini-me | `agents/mini-me` | `mm --acp` | **fonctionne** avec `-w <dossier>` et la règle de pare-feu de la section mini-me (rapport collé, 2026-12-04) |

Le sandbox visé par une commande est décidé par le dossier (un chemin de dossier désigne `<dossier>/sbxenv.yaml`), donc les noms de sandbox (`claude`, `developer-sbx`…) n'apparaissent jamais. Sans dossier, `sbx env` lit le `sbxenv.yaml` du dossier courant ; `--name` remplace le nom.

## Deux règles qui font réussir ou échouer un lancement

1. **`ACP_CWD`.** L'agent tourne dans le sandbox et vérifie que le dossier de travail donné dans `session/new` existe **là-bas**. La sonde envoie `ACP_CWD` : le dossier de travail de l'agent en **chemin absolu sans `..`**. Le sandbox monte ce dossier au même chemin que sur votre ordinateur. Un chemin relatif, le dossier de la sonde ou un chemin avec `..` est refusé avec `Invalid params: cwd does not exist on the machine running the agent`. Pour `claude`, `codex` et `antigravity`, le dossier de travail est `<dépôt>/agents/<nom>/workspace` (`workspace: ./workspace` ; `sbx env create` le crée) ; pour mini-me, c'est `<dépôt>/agents/mini-me` lui-même (`workspace: .`).
2. **`-i`.** `sbx env exec` a besoin de `-i` (garder stdin ouvert) pour que la sonde écrive à l'agent, et pas de `-t` : un terminal mélangerait les lignes JSON-RPC avec la gestion du terminal. Tout ce qui précède `--` est lu par `sbx`, tout ce qui suit s'exécute dans le sandbox.

`sbx env` est documenté comme **expérimental** et Docker l'a vérifié avec sbx 0.47.0 (`sbx --version` montre la vôtre). La page de Docker ne dit pas que `sbx env exec` transmet stdout sans l'altérer, ce dont la sonde a besoin : ce guide sert à le vérifier.

## Avant de commencer (une fois)

1. **Variables.** Depuis n'importe quel dossier du dépôt :

   ```bash
   REPO=$(git rev-parse --show-toplevel)
   echo "$REPO"        # un chemin absolu, sans `..`
   ```

2. **Compilez la sonde** (cela vérifie aussi la chaîne de compilation) : `cd "$REPO/spikes/acp-probe" && cargo build -q`.
3. **Clés.** Chaque agent a besoin de la clé de son fournisseur, stockée avec `sbx secret set <service>` ; les domaines pour lesquels elle est injectée sont dans chaque `sbxenv.yaml` (`bindings:`) : Claude `anthropic`, Codex `openai`, Antigravity `google`. Quand un agent déclare aussi une connexion OAuth (`oauth:`), une clé peut ne pas suffire : si le premier prompt répond par une erreur d'authentification, connectez-vous comme la documentation du kit de l'agent l'indique et dites ce qu'il a fallu faire.
4. **Voir ce qu'une commande ferait** sans le faire : `sbx env plan "$REPO/agents/claude"`.

Chaque lancement suit les mêmes quatre étapes : **créer**, **lancer la sonde**, **lire le rapport**, **supprimer**.

## Claude (lancement de référence)

```bash
sbx env create --force "$REPO/agents/claude"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/claude" -- claude-agent-acp
```

Attendu : `agent_name: Some("@agentclientprotocol/claude-agent-acp")`, `protocol_version: 1`, quelques `chunks`, `stop_reason: Some("EndTurn")`, et la réponse sous `--- answer ---`. Pareil qu'avec `sbx exec -i` ; si cela diffère, rapportez la différence.

## Antigravity (`agy acp`)

```bash
sbx env create --force "$REPO/agents/antigravity"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/antigravity/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/antigravity" -- agy acp
```

Attendu : les quatre mêmes éléments, avec le nom propre de l'agent. Si `agy acp` n'est pas le bon programme : `sbx env exec "$REPO/agents/antigravity" -- agy --help`.

## Codex (`codex-acp`)

```bash
sbx env create --force "$REPO/agents/codex"
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/codex/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/codex" -- codex-acp
```

`codex-acp` est le nom du ticket #19 et n'est pas confirmé. Si le programme manque (`sbx` sort avec 127), regardez ce que le kit fournit et rapportez le bon nom — c'est ce qui manque aux notes du projet pour cet agent :

```bash
sbx env exec "$REPO/agents/codex" -- sh -c 'command -v codex-acp codex; ls /usr/local/bin'
```

## mini-me

mini-me est traité à part (epic #118) ; ici c'est un quatrième agent qui parle ACP. Son dossier de travail est son propre dossier, et `.mm/` est monté en lecture seule par-dessus.

1. **Créez le sandbox** : `sbx env create --force "$REPO/agents/mini-me"`.
2. **La commande qui le démarre en mode ACP est `mm --acp`** (confirmée par le propriétaire, 18h35). Pour voir la version de `mm` du sandbox : `sbx env exec "$REPO/agents/mini-me" -- mm --version`. Sa configuration est `agents/mini-me/.mm/agent.yaml` (monté en lecture seule dans le sandbox). Le commentaire de son `sbxenv.yaml` dit que le `mm` du kit la trouve seul quand il démarre **dans le dossier de travail**, et qu'un programme lancé avec `exec` reçoit `-config`. Docker ne documente pas le dossier dans lequel `sbx env exec` démarre : essayez donc les deux variantes dans cet ordre et rapportez laquelle marche.
3. **Lancez la sonde**, variante A : démarrer `mm` dans le dossier de travail avec `-w`, pour qu'il trouve seul `.mm/agent.yaml` :

   ```bash
   cd "$REPO/spikes/acp-probe"
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx env exec -i -w "$REPO/agents/mini-me" "$REPO/agents/mini-me" -- mm --acp
   ```

   Variante B, si `mm` répond qu'il ne trouve aucune configuration : désigner le fichier, en chemin absolu :

   ```bash
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx env exec -i "$REPO/agents/mini-me" -- mm --acp -config "$REPO/agents/mini-me/.mm/agent.yaml"
   ```

   Aucune des deux lignes n'a encore été lancée.
4. **Le serveur de modèle et le pare-feu.** `.mm/agent.yaml` utilise le fournisseur `llamacpp` avec un modèle local, et l'agent joint le `llama-server` de votre ordinateur à `http://host.docker.internal:9931/v1`. Démarrez `llama-server` sur votre ordinateur (`curl -si http://localhost:9931/v1/models` doit répondre `200`), et **autorisez ce port pour ce sandbox**, une fois :

   ```bash
   sbx policy allow network --sandbox developer-sbx localhost:9931
   ```

   Sans cela, le pare-feu du sandbox refuse la connexion (`sbx policy log developer-sbx` montre `localhost:9931 … No matching allow rule (default deny)`), et `mm` la signale par `llamacpp: authentication failed at http://host.docker.internal:9931/v1 — is $LLAMA_API_KEY set and valid?`. Aucune clé n'est nécessaire : ce message est trompeur ici. Si `initialize` et `session/new` réussissent et que seul le prompt échoue, la partie protocole est vérifiée ; rapportez les deux.

## Provoquer une demande de permission (n'importe quel agent)

Une simple salutation ne demande jamais de permission. Faites écrire un fichier à l'agent et lisez les listes `permissions` et `tool_calls` du rapport (remplacez le dossier, le programme et le dossier de travail par ceux de l'agent testé) :

```bash
cd "$REPO/spikes/acp-probe"
PROMPT="Create a file hello.txt containing the word hi" \
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx env exec -i "$REPO/agents/claude" -- claude-agent-acp
```

Attendu : une liste `permissions` non vide avec les options proposées par l'agent, ou un agent qui écrit sans demander (réglages de type `yolo`, comme dans le fichier de mini-me), et `hello.txt` dans le dossier de travail ensuite (supprimez-le). La sonde répond elle-même aux demandes de permission ; elle n'a pas encore de mode pour annuler un tour (`session/cancel`) contre un vrai agent.

## Nettoyer

```bash
sbx env rm --force "$REPO/agents/<dossier>"
```

`--force` évite la confirmation et supprime un sandbox qui tourne ou qui est utilisé. Les liaisons d'identifiants globales restent, sauf avec `--prune-bindings`.

## Quoi rapporter dans #19

Pour chaque agent, dans un commentaire ou à Claude :

- la commande qui a marché, avec le programme et ses arguments ;
- depuis le rapport : `agent_name`, `protocol_version`, le nombre de `chunks`, `stop_reason` ;
- le résultat du prompt de permission ;
- le texte exact de l'erreur si une étape a échoué, et où (création, `initialize`, `session/new`, prompt), avec le code de sortie de `sbx` s'il en affiche un ;
- la durée du premier démarrage (création du sandbox) et du prompt ;
- si des processus restent après la fin de la sonde (`ps aux | grep "sbx env exec"`) ;
- **si la sortie de la sonde est la même avec `sbx env exec` qu'avec `sbx exec -i`** (Claude).

Quand Claude, Antigravity et Codex sont rapportés, l'ADR 0003 peut passer de *proposed* à *accepted* ; mini-me n'est pas requis.

## En cas de problème

| Symptôme | Cause et correction |
| --- | --- |
| `Invalid params: cwd does not exist on the machine running the agent` | `ACP_CWD` manque, est relatif ou contient `..`. Utilisez le chemin absolu indiqué plus haut et vérifiez que le sandbox le voit : `sbx env exec "$REPO/agents/<dossier>" -- ls "$ACP_CWD"` |
| `sbx` sort avec 125 | `sbx` n'a pas pu lancer la commande, par exemple parce que le sandbox n'existe pas : lancez `sbx env create --force "$REPO/agents/<dossier>"` |
| `sbx` sort avec 127 | le programme n'est pas dans le sandbox : mauvais nom, voir la section Codex |
| `sbx: command not found`, ou `unknown command "env"` | `sbx` n'est pas installé ici, ou sa version est plus ancienne que les commandes `sbx env` : `sbx --version` |
| La sonde reste bloquée ou affiche du bruit au lieu d'un rapport | la sortie de `sbx env exec` n'est pas propre (un terminal a été alloué, un message ou une progression se mélange) : ajoutez `--no-input` et `--no-progress` après `exec` et rapportez |
| Une erreur d'authentification ou de quota du modèle | la clé manque ou est invalide (`sbx secret set <service>`), ou l'agent demande sa connexion OAuth |
| `unsupported ACP protocol version …` | l'agent répond une autre version que 1 : rapportez la version du message |
| `cargo run` n'arrive pas à récupérer les crates | le registre de votre entreprise demande son réseau : voir « Sur un Mac » dans [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md) |

## Voir aussi

- Docker : [Define and share your sandbox environment](https://docs.docker.com/learn/content/define-and-share-your-sandbox-environment/), et les pages de référence de [`sbx env exec`](https://docs.docker.com/reference/cli/sbx/env/exec/), [`create`](https://docs.docker.com/reference/cli/sbx/env/create/), [`run`](https://docs.docker.com/reference/cli/sbx/env/run/) et [`rm`](https://docs.docker.com/reference/cli/sbx/env/rm/) (en anglais).
- [ADR 0003 — client ACP](../../adr/0003-acp-client-library.md) (en anglais).
