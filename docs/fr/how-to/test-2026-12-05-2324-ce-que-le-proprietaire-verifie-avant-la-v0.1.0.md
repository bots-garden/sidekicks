# Ce que le propriétaire vérifie avant la v0.1.0 (guide de test, 2026-12-05)

> **Remplacé en partie** (2026-12-06) : les commandes des vrais agents sont dans [le guide du 2026-12-06](./test-2026-12-06-0048-comment-reverifier-le-client-acp-avec-de-vrais-agents.md) — `mm` n'a pas d'option `-w`, et Claude ne demande jamais de permission.

Tout ce que le sandbox ne peut pas vérifier, en un seul endroit, dans l'ordre où le faire. Ce guide s'applique à `main` après la fusion de #116 ; il n'est pas modifié ensuite. Chaque partie dit quoi rapporter et où. Une fois les parties 1 à 3 rapportées, la version 0.1.0 (#109) peut être publiée.

## 0. Avant de commencer (sur le Mac)

```bash
git pull
scripts/setup-dev-env.sh --check      # puis scripts/setup-dev-env.sh s'il manque quelque chose
make check                            # doit se terminer sans erreur
```

Les sandboxes des agents de démonstration existent : `sbx env create --force agents/claude`, et de même pour `agents/mini-me` (pour mini-me, aussi `sbx policy allow network --sandbox developer-sbx localhost:9931`).

## 1. Le client ACP avec de vrais agents (#39)

```bash
cargo run -p sidekicks-acp --example acp_check -- agents/claude claude-agent-acp
cargo run -p sidekicks-acp --example acp_check -- agents/mini-me mm --acp -w "$PWD/agents/mini-me"
cargo run -p sidekicks-acp --example acp_check -- --cancel agents/claude claude-agent-acp
```

- Les deux premières : une ligne `agent:` avec le nom de l'agent, la réponse qui arrive au fil de l'eau, une ligne `[permission]` quand il demande à lancer `ls`, puis `[turn ended] Ok(EndTurn)` et `[closed] Ok(())`.
- Avec `--cancel`, dans cet ordre : `[permission] …`, `[cancel] sending session/cancel…`, `[turn ended] Ok(Cancelled)`, et seulement ensuite `[permission] answered late…`.
- Un agent qui lance `ls` sans demander : mettez dans `PROMPT` une demande qui exige une permission (par exemple écrire un fichier), ou signalez-le.

**À rapporter sur #39** : les lignes `agent:` et `[turn ended]` de chaque lancement, et tout texte d'erreur ou `[stderr]`.

## 2. La fenêtre (#48, #49)

```bash
cargo run -p sidekicks
```

1. Une fenêtre « Sidekicks » : barre du dock à gauche (`#`, `◎`, `⚙`, `≡`, `«` en bas), le panneau Channels, un texte d'accueil au centre, une barre d'état en bas.
2. Pas de barre de titre ; les trois boutons de la fenêtre, en haut à gauche, ne cachent rien.
3. macOS en mode clair → fenêtre claire ; mode sombre → fenêtre sombre (lu au lancement : changez et relancez). Texte lisible partout.
4. Tirez le séparateur : il s'arrête vers 12 % et 50 %. Cliquez dessus et essayez les flèches, Début, Fin, Entrée (replie).
5. Chaque bouton du dock affiche son panneau ; `«` replie le dock, `»` le déplie.
6. Choisissez Logs, élargissez le dock, quittez (⌘Q), relancez : Logs à la même largeur (`~/Library/Application Support/sidekicks/layout.json`).

**À rapporter sur #49** : une capture dans chaque apparence, et tout ce qui diffère.

## 3. Le kit de développement (#116)

```bash
docker login
scripts/publish-dev-kit.sh            # construit amd64 et arm64, pousse docker.io/k33g/sidekicks-dev-kit:0.1.0
```

Ajoutez ensuite `docker.io/k33g/sidekicks-dev-kit:0.1.0` après le kit Rust dans les `kits:` de `sbxenv.opus.yaml` et `sbxenv.sonnet.yaml` (ils sont en lecture seule dans le sandbox, vous seul pouvez le faire), créez un **nouveau** sandbox à partir de l'un d'eux, et dedans :

```bash
scripts/setup-dev-env.sh --check      # attendu : « everything is in place », sans rien installer
make check
```

**À rapporter sur #116** : la sortie de `--check`, et si `make check` est passé.

## Ensuite

Dites-moi que les trois rapports sont sur GitHub : j'écris les notes de version (EN + FR), je fixe la version 0.1.0, je pose le tag `v0.1.0`, je crée la release GitHub (sans paquets) et je ferme le jalon.
