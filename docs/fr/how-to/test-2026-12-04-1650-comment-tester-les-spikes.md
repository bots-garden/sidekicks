# Comment tester les spikes

> **Guide de test — 2026-12-04 16:50 CET.** Il décrit le dépôt au commit `7f9f086` (branche `22-yaml-spike`, qui porte les trois spikes : #18 zgui, #19 ACP, #22 YAML). Quand les spikes changent, écrivez un nouveau fichier `test-<date>-<heure>-…` plutôt que de modifier celui-ci : ainsi chaque guide reste lié à l'état contre lequel il a été vérifié.

Ce guide montre comment lancer et vérifier les trois sondes de `spikes/` : quoi lancer, ce que vous devez voir, et ce que seule une personne sur une vraie machine peut contrôler. Il s'adresse aux personnes qui développent Sidekicks. Les spikes sont des programmes jetables qui appuient les ADR 0002, 0003 et 0004 ; ce n'est pas l'application.

> **Remplacé en partie (2026-12-04 17:55).** Les commandes de la section « #19 — lancer la sonde ACP sur les vrais agents de démo » n'ont pas `ACP_CWD` et échouent ; utilisez [Comment tester les vrais agents](test-2026-12-04-1755-comment-tester-les-vrais-agents.md), qui donne aussi la commande de chaque agent. Le reste de ce guide est inchangé.

## Ce qui se vérifie où

| Sonde | ADR | Dans le sandbox (automatique) | Demande une personne, sur une vraie machine |
| --- | --- | --- | --- |
| `spikes/zgui-probe` (#18) | 0002, *proposed* | 3 tests sans écran | Ouvrir la fenêtre sur macOS, Windows et Linux |
| `spikes/acp-probe` (#19) | 0003, *proposed* | 3 tests (agent factice, agent écrit à la main) | La lancer sur les agents de démo avec `sbx exec -i` |
| `spikes/yaml-probe` (#22) | 0004, *accepted* | 22 tests | Rien d'obligatoire ; macOS et Windows sont facultatifs |

Chaque sonde est **son propre workspace Cargo** (il n'y a pas encore de workspace racine, ticket #23) : lancez toujours `cargo` depuis le dossier de la sonde, ou passez `--manifest-path`.

## Avant de commencer

1. **Vérifier le sandbox.** Depuis la racine du dépôt :

   ```bash
   scripts/setup-dev-env.sh --check
   ```

   Il affiche `everything is in place` et sort avec le code 0. S'il liste un manque, lancez `scripts/setup-dev-env.sh` (il demande `sudo apt-get` et `cargo install`) ; les hôtes à autoriser dans le pare-feu sont dans [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md).

2. **Connaître le coût du premier build.** Le premier `cargo test` de `zgui-probe` télécharge les crates zgui depuis GitHub (`github.com` doit être autorisé) et compile environ deux minutes. Les deux autres sondes se construisent en quelques secondes. Les lancements suivants sont rapides.

## Lancer tous les tests automatiques

Depuis la racine du dépôt :

```bash
for d in zgui-probe acp-probe yaml-probe; do
  echo "=== $d"
  (cd spikes/$d && cargo test 2>&1 | grep -E '^test |test result: .* [1-9][0-9]* passed|error|FAILED')
done
```

Attendu, tel que mesuré le 2026-12-04 (Linux aarch64, Rust stable) :

| Sonde | Résultat | Durée (à chaud) |
| --- | --- | --- |
| `zgui-probe` | `ecosystem` : 2 réussis ; `themed_card` : 1 réussi | moins d'1 s |
| `acp-probe` | `scenario` : 3 réussis | environ 0,3 s |
| `yaml-probe` | `probe` : 22 réussis | environ 0,05 s |

Toute ligne `FAILED` ou `error` est une régression : lisez la sortie complète de cette sonde (`cargo test` sans `grep`) avant toute autre chose.

### `zgui-probe` : ce que prouvent les 3 tests

Ils tournent sans écran ni GPU, sur les kits de test sans tête de zgui.

| Test | Ce qu'il prouve |
| --- | --- |
| `a_themed_card_with_a_button_builds_and_can_be_inspected` | une vue `ThemeProvider` + `Card` + `Button` se monte et son arbre se lit (texte, classes) |
| `the_editor_mounts_with_a_language` | `zgui-editor` se monte avec un langage tree-sitter (YAML) |
| `the_terminal_mounts_over_a_local_pty` | `zgui-terminal` se monte sur un vrai PTY |

### `acp-probe` : ce que prouvent les 3 tests

Ils pilotent le client ACP de la crate `agent-client-protocol` contre `src/bin/fake_agent.rs` et `tests/odd_agent.py`.

| Test | Ce qu'il prouve |
| --- | --- |
| `drives_the_whole_v1_lifecycle` | `initialize`, `session/new`, un prompt en flux, un type de mise à jour inconnu (ignoré, pas fatal), une élicitation, une demande de permission, un appel d'extension côté client, une méthode non gérée (`Method not found`), `session/cancel` pendant qu'une permission est ouverte, et un prompt qui se termine par une erreur JSON-RPC |
| `a_v1_client_refuses_an_agent_answering_another_version` | un agent qui répond la version de protocole 0, 2 ou 3 est refusé avec une erreur qui nomme la version (demande `python3`) |
| `we_can_start_the_process_ourselves_with_a_working_directory` | la porte de secours : `ByteStreams` sur un processus que Sidekicks lance lui-même, dans un dossier choisi |

### `yaml-probe` : ce que prouvent les 22 tests

Groupés par objet (les noms sont ceux de `tests/probe.rs`) :

| Groupe | Tests |
| --- | --- |
| Les fichiers de la version Go | `every_valid_file_of_the_go_version_passes`, `every_invalid_file_of_the_go_version_is_reported_with_a_position`, `the_model_reads_every_valid_file` |
| Les erreurs nomment la ligne, la clé et un conseil | `problems_name_the_line_the_key_and_a_hint`, `a_syntax_error_has_a_position_too`, `the_model_rejects_an_unknown_key_with_a_position_and_the_allowed_keys`, `the_schema_does_not_catch_duplicate_agent_names` |
| L'édition garde ce que la personne a écrit | `appending_changes_nothing_but_the_new_entry`, `appending_twice_gives_two_entries`, `the_new_entry_follows_the_indentation_of_the_file`, `crlf_files_stay_crlf`, `a_file_without_a_final_newline_is_handled`, `exotic_yaml_is_left_alone`, `tricky_values_survive_a_round_trip` |
| Listes vides ou absentes | `an_empty_flow_list_becomes_a_block_list`, `a_missing_agents_key_is_created` |
| Suppression | `removing_an_agent_takes_its_name_out_of_the_channels`, `removing_the_last_agent_leaves_a_valid_file`, `the_comment_above_a_removed_entry_stays` (différence connue et acceptée avec Go) |
| Agents non pris en charge (CLAUDE.md, règle 9) | `unsupported_runtimes_load_and_are_flagged`, `unsupported_agents_of_a_go_era_file_are_left_byte_for_byte` |
| Durées | `humantime_reads_the_go_durations_of_the_schema` |

Pour lancer un test ou un groupe : `cargo test <partie du nom>` dans le dossier de la sonde, par exemple `cd spikes/yaml-probe && cargo test crlf`. Ajoutez `-- --nocapture` pour voir ce qu'un test affiche.

## Voir ce que fait la sonde YAML, à la main

Les tests sont la preuve ; ces trois commandes permettent de la *voir*. Lancez-les dans `spikes/yaml-probe`.

1. **Valider un fichier, avec positions et conseils.**

   ```bash
   cargo run -q --example check fixtures/invalid/unknown-key.yaml fixtures/invalid/bad-duration.yaml fixtures/valid/minimal.yaml
   ```

   Attendu :

   ```text
   fixtures/invalid/unknown-key.yaml:5:5  [/agents/0/comand] unknown key `comand` did you mean `command`?
   fixtures/invalid/bad-duration.yaml:3:24  [/limits/stopIdleAgentsAfter] "ten minutes" does not match "^(0|([0-9]+(\.[0-9]+)?(ms|s|m|h))+)$"
   fixtures/valid/minimal.yaml: ok
   ```

   Le format est `fichier:ligne:colonne  [chemin] message conseil`. Pointez-la sur votre propre configuration pour la vérifier. Les messages sont en anglais : le catalogue EN/FR est le travail du ticket #33.

2. **Ajouter un agent et comparer avec l'original.**

   ```bash
   cargo run -q --example append fixtures/edit/rich.yaml | diff fixtures/edit/rich.yaml -
   ```

   Le diff ne doit montrer **que des lignes ajoutées** (`32a33,40` : huit lignes `>` pour `antigravity`) et aucune ligne modifiée ou supprimée : commentaires, guillemets et emoji de l'original sont intacts.

3. **Supprimer un agent.**

   ```bash
   cargo run -q --example remove fixtures/edit/rich.yaml codex | diff fixtures/edit/rich.yaml -
   ```

   Seuls l'entrée `codex` (`25,32d24`) et son nom dans la liste `agents` du canal (`[claude, codex]` devient `[claude]`, commentaire de fin conservé) changent. Choisissez un nom qui existe dans le fichier ; un nom inconnu affiche `ERROR: …`.

## Lancer la sonde ACP contre un agent factice

Dans `spikes/acp-probe` :

```bash
cargo build -q --bin fake_agent
cargo run -q -- target/debug/fake_agent
```

Attendu : un `Report` suivi de `--- answer ---` et d'une ligne qui commence par `Hello world` et mentionne `[tools: …]`, `[elicitation: Accept(…)]`, `[unknown method: Method not found: "_example/unknown"]` et `[permission: Selected(…)]`. La raison d'arrêt est `EndTurn`. C'est le même agent que celui des tests : cela prouve la ligne de commande de la sonde, pas un vrai agent.

## Vérifications pour le propriétaire, sur une vraie machine

Ce sont les points ouverts des ADR 0002 et 0003. Rien dans le sandbox ne peut les faire (ni écran, ni GPU, ni `sbx`). Rapportez chaque résultat dans le ticket nommé dans le titre.

### #18 — ouvrir la fenêtre zgui sur macOS, Windows et Linux

```bash
cd spikes/zgui-probe
cargo run
```

Sur un bureau Linux en X11 sans compositeur, définissez d'abord `ZGUI_PLATFORM=winit`. Il faut une chaîne Rust stable et, sous Linux, les bibliothèques listées dans `scripts/setup-dev-env.sh`.

Ce que vous devez voir : une fenêtre avec une carte thémée et un bouton dont le compteur monte à chaque clic, un éditeur YAML avec coloration, et un terminal dans lequel on peut taper (`/bin/sh`, `cmd.exe` sous Windows). À vérifier sur chaque système : la fenêtre s'ouvre, le thème suit le réglage clair/sombre du système, la saisie dans l'éditeur et dans le terminal fonctionne, fermer la fenêtre termine le processus.

Rapportez dans #18 : le système et sa version, `rustc --version`, ce qui a marché, et l'erreur exacte si la fenêtre ne s'est pas ouverte (une erreur `GpuUnavailable` signale un pilote GPU manquant, pas un défaut de zgui). Quand les trois systèmes sont rapportés, l'ADR 0002 peut passer de *proposed* à *accepted*.

### #19 — lancer la sonde ACP sur les vrais agents de démo

La sonde parle ACP à n'importe quelle commande. Avec les agents de démo de `agents/`, cette commande est `sbx exec -i <sandbox> <programme>`.

1. **Autoriser le réseau de l'agent et définir sa clé** (une fois par agent ; les hôtes sont dans chaque `sbxenv.yaml`, la clé se définit avec `sbx secret set <service>`, par exemple `anthropic`, `openai`, `google`).
2. **Créer le sandbox** depuis le dossier de l'agent :

   ```bash
   cd agents/claude
   sbx env create --force
   ```

3. **Lancer la sonde** (adaptez le chemin du dépôt) :

   ```bash
   cd <repo>/spikes/acp-probe
   cargo run -q -- sbx exec -i claude claude-agent-acp
   PROMPT="Name three colours." cargo run -q -- sbx exec -i claude claude-agent-acp
   ```

4. **Supprimer le sandbox** à la fin : `cd agents/claude && sbx env rm --force`.

Le programme à lancer est celui que fournit le kit de l'agent : `claude-agent-acp` pour `claude` et `agy acp` pour `antigravity` sont ceux déjà utilisés dans ce projet ; pour `codex` et `mini-me` le programme **n'est pas encore consigné** — prenez-le dans la documentation du kit (mini-me : son propre how-to ; il est traité à part, epic #118, et ne sert ici que de second agent commode).

Ce que vous devez voir : le nom de l'agent, la version de protocole qu'il a répondue (**1**), le texte en flux et la raison d'arrêt `EndTurn`. À rapporter dans #19 :

- si `sbx exec -i` a transporté le stdio ACP sans le modifier (la principale inconnue de l'ADR 0003) ;
- un agent qui répond une autre version de protocole (la sonde échoue avec `unsupported ACP protocol version …`) ;
- le temps du premier démarrage (la création du sandbox est la partie lente) ;
- si le processus `sbx exec` et le programme à l'intérieur se terminent à la fin de la sonde (`ps` sur l'hôte, `sbx exec <sandbox> ps` à l'intérieur).

Quand claude, codex et antigravity sont rapportés, l'ADR 0003 peut être *accepted*.

## En cas de problème

| Symptôme | Cause et correction |
| --- | --- |
| `linker 'cc' not found` ou un `*.so` manquant pendant la compilation | la chaîne C ou une bibliothèque système manque : lancez `scripts/setup-dev-env.sh` |
| `HTTP 403` quand `cargo` récupère `github.com/zortax/zgui` | l'hôte est bloqué : voir la section pare-feu de [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md) |
| `cargo test` de `zgui-probe` semble bloqué | il compile (environ deux minutes la première fois) : laissez-le finir, ne lancez pas une seconde copie |
| `a_v1_client_refuses…` échoue avec `python3: not found` | installez Python 3 : le test lance `tests/odd_agent.py` |
| `cargo run` dans `acp-probe` affiche la ligne d'usage | vous n'avez donné aucune commande : ajoutez-en une après `--` |
| `GpuUnavailable` à l'ouverture d'une fenêtre dans le sandbox | attendu : le sandbox n'a ni GPU ni écran ; ouvrez la fenêtre sur une vraie machine (#18) |
| `sbx: command not found` dans le sandbox de développement | attendu : `sbx` tourne sur l'hôte, pas dans le sandbox |

## Voir aussi

- [ADR 0002 — pile d'interface](../../adr/0002-ui-stack.md), [ADR 0003 — client ACP](../../adr/0003-acp-client-library.md), [ADR 0004 — configuration YAML](../../adr/0004-configuration-yaml.md) : ce que chaque sonde décide et ce qu'elle laisse non vérifié (en anglais).
- [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md).
