# Comment tester les vrais agents avec la sonde ACP

> **Remplacé (2026-12-04 18:20)** par [Comment tester les vrais agents avec `sbx env`](test-2026-12-04-1820-comment-tester-les-vrais-agents-avec-sbx-env.md) : les commandes ci-dessous utilisent `sbx exec` et un nom de sandbox ; le projet part maintenant du `sbxenv.yaml` de chaque agent avec `sbx env`.

> **Guide de test — 2026-12-04 17:55 CET**, pour le dépôt au commit `074f724` (branche `20-store-spike`, qui porte `spikes/acp-probe` avec `ACP_CWD`). Il fait suite à [Comment tester les spikes](test-2026-12-04-1650-comment-tester-les-spikes.md), dont les commandes pour les vrais agents n'ont pas `ACP_CWD` et échouent avec `cwd does not exist on the machine running the agent` ; utilisez ce guide pour elles. Quand la sonde ou les agents changent, écrivez un nouveau fichier `test-<date>-<heure>-…`.

Ce guide montre comment lancer la sonde ACP (ticket #19, ADR 0003) contre chaque agent de démo de `agents/` : Claude, Antigravity, Codex et mini-me. Chaque agent tourne dans son propre sandbox Docker ; la sonde le démarre avec `sbx exec -i <sandbox> <programme>`, parle ACP (`initialize`, `session/new`, un prompt) et affiche ce qui est revenu. Il s'adresse aux personnes qui développent Sidekicks, sur une machine où `sbx` est installé (le sandbox de développement n'en a pas).

## Ce que vous vérifiez

| Agent | Dossier | Nom du sandbox | Programme | État |
| --- | --- | --- | --- | --- |
| Claude | `agents/claude` | `claude` | `claude-agent-acp` | **fonctionne** (2026-12-04, macOS : protocole 1, texte en flux, `EndTurn`) |
| Antigravity | `agents/antigravity` | `antigravity` | `agy acp` | à lancer |
| Codex | `agents/codex` | `codex` | `codex-acp` | à lancer (nom du programme repris du ticket #19, pas encore lancé) |
| mini-me | `agents/mini-me` | **`developer-sbx`** (le `name:` de son `sbxenv.yaml`, pas le nom du dossier) | `mm …` | à lancer ; les arguments exacts ne sont **pas vérifiés** (voir plus bas) |

## La règle qui fait réussir ou échouer un lancement

L'agent tourne **dans** le sandbox et vérifie que le dossier de travail donné dans `session/new` existe **là-bas**. La sonde a donc besoin de `ACP_CWD`, le dossier de travail de l'agent en **chemin absolu sans `..`**. Le sandbox monte ce dossier au même chemin que sur votre ordinateur. Un chemin relatif, le dossier de la sonde ou un chemin avec `..` est refusé avec `Invalid params: cwd does not exist on the machine running the agent`.

Pour `claude`, `codex` et `antigravity`, le dossier de travail est `<dépôt>/agents/<nom>/workspace` (`workspace: ./workspace` dans leur `sbxenv.yaml` ; `sbx env create` crée le dossier). Pour mini-me, c'est `<dépôt>/agents/mini-me` lui-même (`workspace: .`).

## Avant de commencer (une fois)

1. **Variables.** Depuis n'importe quel dossier du dépôt :

   ```bash
   REPO=$(git rev-parse --show-toplevel)
   echo "$REPO"        # un chemin absolu, sans `..`
   ```

2. **Compilez la sonde** (cela vérifie aussi que la chaîne de compilation fonctionne) :

   ```bash
   cd "$REPO/spikes/acp-probe" && cargo build -q
   ```

3. **Clés.** Chaque agent a besoin de la clé de son fournisseur, stockée avec `sbx secret set <service>` ; les domaines pour lesquels elle est injectée sont dans chaque `sbxenv.yaml` (`bindings:`) : Claude `anthropic`, Codex `openai`, Antigravity `google`. Quand un agent déclare aussi une connexion OAuth (`oauth:` dans les bindings), une clé peut ne pas suffire : si le premier prompt répond par une erreur d'authentification, connectez-vous comme la documentation du kit de l'agent l'indique et dites ce qu'il a fallu faire.

Chaque lancement ci-dessous suit les mêmes quatre étapes : **créer** le sandbox, **lancer** la sonde, **lire** le rapport, **supprimer** le sandbox.

## Claude (lancement de référence)

```bash
cd "$REPO/agents/claude" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx exec -i claude claude-agent-acp
```

Attendu : `agent_name: Some("@agentclientprotocol/claude-agent-acp")`, `protocol_version: 1`, quelques `chunks`, `stop_reason: Some("EndTurn")`, et la réponse sous `--- answer ---`.

## Antigravity (`agy acp`)

```bash
cd "$REPO/agents/antigravity" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/antigravity/workspace" cargo run -q -- sbx exec -i antigravity agy acp
```

Attendu : les quatre mêmes éléments que pour Claude, avec le nom propre de l'agent. Si `agy acp` n'est pas le bon programme, `sbx exec antigravity agy --help` liste ses commandes.

## Codex (`codex-acp`)

```bash
cd "$REPO/agents/codex" && sbx env create --force
cd "$REPO/spikes/acp-probe"
ACP_CWD="$REPO/agents/codex/workspace" cargo run -q -- sbx exec -i codex codex-acp
```

Attendu : comme ci-dessus. `codex-acp` est le nom donné dans le ticket #19 et n'est pas confirmé : si le sandbox répond que le programme n'existe pas, regardez ce que le kit fournit (`sbx exec codex ls /usr/local/bin`, ou `sbx exec codex sh -c 'command -v codex codex-acp'`) et rapportez le bon nom ; c'est la seule information qui manque aux notes du projet pour cet agent.

## mini-me

mini-me est traité à part (epic #118) ; ici c'est seulement un quatrième agent qui parle ACP. Son sandbox s'appelle **`developer-sbx`**, son dossier de travail est le dossier lui-même, et `.mm/` est monté en lecture seule par-dessus.

1. **Créez le sandbox** :

   ```bash
   cd "$REPO/agents/mini-me" && sbx env create --force
   ```

2. **Trouvez la commande qui le démarre en mode ACP** (non consignée dans ce dépôt). Demandez au programme :

   ```bash
   sbx exec developer-sbx mm --version
   sbx exec developer-sbx mm --help
   ```

   L'assistant de création de la version Go lance `mm --acp-create …` (mm 1.0.9 ou plus), et `agents/mini-me/.mm/agent.yaml` a une section `acp:` (`name`, `title`) : l'option ACP est donc très probablement `--acp`. Le commentaire de son `sbxenv.yaml` ajoute que `mm` lancé avec `sbx exec` trouve seul `.mm/agent.yaml` depuis le dossier de travail, ou qu'on le lui indique avec `-config`. Rapportez la commande qui marche.

3. **Lancez la sonde** (remplacez les arguments par ce que l'étape 2 a montré ; la ligne ci-dessous est la plus probable, **non vérifiée**) :

   ```bash
   cd "$REPO/spikes/acp-probe"
   ACP_CWD="$REPO/agents/mini-me" cargo run -q -- sbx exec -i developer-sbx mm --acp
   ```

4. **Le modèle.** `.mm/agent.yaml` utilise le fournisseur `llamacpp` avec un modèle local (`unsloth/Qwen3.5-4B-GGUF:Q4_K_M`) et essaie `http://host.docker.internal:9931/v1` quand rien ne répond dans le sandbox. Le premier prompt peut donc être lent (téléchargement du modèle) ou échouer avec une erreur de connexion si aucun serveur de modèle n'est joignable depuis le sandbox. C'est une propriété de l'agent, pas d'ACP : si `initialize` et `session/new` réussissent et que seul le prompt échoue, la partie protocole est vérifiée ; rapportez les deux résultats.

## Provoquer une demande de permission (n'importe quel agent)

Une simple salutation ne demande jamais de permission. Donnez à l'agent un prompt qui lui fait écrire un fichier, et lisez les listes `permissions` et `tool_calls` du rapport :

```bash
cd "$REPO/spikes/acp-probe"
PROMPT="Create a file hello.txt containing the word hi" \
ACP_CWD="$REPO/agents/claude/workspace" cargo run -q -- sbx exec -i claude claude-agent-acp
```

Utilisez le nom du sandbox, le programme et l'`ACP_CWD` de l'agent que vous testez. Attendu : une liste `permissions` non vide avec les options proposées par l'agent, ou un agent qui écrit sans demander (réglages de type `yolo`, comme dans le fichier de mini-me), et `hello.txt` dans le dossier de travail de l'agent ensuite (supprimez-le). La sonde répond elle-même aux demandes de permission ; elle n'a pas encore de mode pour annuler un tour (`session/cancel`) contre un vrai agent.

## Nettoyer

Supprimez chaque sandbox créé :

```bash
cd "$REPO/agents/<dossier>" && sbx env rm --force
```

Pour mini-me, le dossier est `agents/mini-me` et le sandbox `developer-sbx`.

## Quoi rapporter dans #19

Pour chaque agent, dans un commentaire ou à Claude :

- la commande qui a marché, avec le programme et ses arguments ;
- depuis le rapport : `agent_name`, `protocol_version`, le nombre de `chunks`, `stop_reason` ;
- le résultat du prompt de permission ;
- le texte exact de l'erreur si une étape a échoué, et où (création, `initialize`, `session/new`, prompt) ;
- la durée du premier démarrage (création du sandbox) et du prompt ;
- si des processus restent après la fin de la sonde (`ps aux | grep "sbx exec"` sur l'hôte).

Quand Claude, Antigravity et Codex sont rapportés, l'ADR 0003 peut passer de *proposed* à *accepted* ; mini-me n'est pas requis pour cela.

## En cas de problème

| Symptôme | Cause et correction |
| --- | --- |
| `Invalid params: cwd does not exist on the machine running the agent` | `ACP_CWD` manque, est relatif ou contient `..`. Utilisez le chemin absolu indiqué plus haut, et vérifiez que le sandbox le voit : `sbx exec <sandbox> ls "$ACP_CWD"` |
| `sbx: command not found` ou le sandbox n'existe pas | `sbx` n'est pas installé ici, ou `sbx env create --force` n'a pas été lancé depuis le dossier de l'agent. `sbx ls` liste les sandboxes |
| Le programme est introuvable dans le sandbox | mauvais nom de programme : voir la section Codex pour chercher |
| Une erreur d'authentification ou de quota du modèle | la clé manque ou est invalide (`sbx secret set <service>`), ou l'agent demande sa connexion OAuth |
| `unsupported ACP protocol version …` | l'agent répond une autre version que 1 : rapportez la version du message |
| Rien ne se passe pendant longtemps | un sandbox est en cours de création ou un modèle en téléchargement : attendez ; `Ctrl-C` arrête la sonde, et `ps` montre si un `sbx exec` enfant reste |
| `cargo run` n'arrive pas à récupérer les crates | le registre de votre entreprise demande son réseau : voir « Sur un Mac » dans [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md) |
