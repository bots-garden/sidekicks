# Comment préparer le sandbox de développement

Ce guide montre comment rendre un sandbox Docker prêt à compiler, tester et suivre Sidekicks : quels hôtes réseau autoriser, quel secret définir et comment installer les outils. Il suppose que vous avez la commande `sbx` sur votre ordinateur (l'hôte) et un sandbox créé à partir d'un des fichiers `sbxenv.*.yaml`.

Le pare-feu du sandbox bloque tout hôte qui n'est pas autorisé : une règle manquante se manifeste par une erreur HTTP 403 au milieu d'une compilation ou d'une installation. Suivez les étapes ci-dessous une fois par sandbox.

## Étapes

1. **Trouvez le nom du sandbox.** Dans le sandbox, lancez `echo $SANDBOX_NAME`. Utilisez ce nom partout où les commandes ci-dessous écrivent `<nom-du-sandbox>`.

2. **Autorisez les hôtes dont le projet a besoin.** Sur votre hôte, lancez :

   ```bash
   sbx policy allow network --sandbox <nom-du-sandbox> github.com,api.github.com,index.crates.io,static.crates.io,qlty.sh,qlty-releases.s3.amazonaws.com
   ```

   | Hôte | Ce qui en a besoin |
   | --- | --- |
   | `github.com` | `git` (clone, fetch, push) et les crates zgui, qui sont des dépendances Git (`zgui`, `zgui-editor`, `zgui-terminal`) |
   | `api.github.com` | la commande `gh` : tickets, jalons, le Project, pull requests |
   | `index.crates.io`, `static.crates.io` | `cargo`, qui télécharge les autres dépendances |
   | `qlty.sh`, `qlty-releases.s3.amazonaws.com` | l'installeur de qlty et son binaire (la barrière qualité) |

3. **Donnez un jeton GitHub au sandbox.** Le sandbox ne détient jamais vos identifiants : son proxy ajoute le jeton aux requêtes vers GitHub. Sur votre hôte, lancez :

   ```bash
   sbx secret set github --sandbox <nom-du-sandbox> -t "$(gh auth token)"
   ```

   Le tableau du Project demande la portée `project`. Si `gh project list --owner bots-garden` signale que la portée manque, lancez d'abord `gh auth refresh -s project` sur votre hôte, puis redéfinissez le secret.

4. **Installez les outils.** Dans le sandbox, lancez `scripts/setup-dev-env.sh`. Il installe la chaîne de compilation C, les bibliothèques système que zgui utilise, `cargo-deny`, `cargo-nextest` et qlty, et ignore ce qui est déjà en place.

5. **Vérifiez.** Dans le sandbox, lancez `scripts/setup-dev-env.sh --check`. Il n'affiche rien de manquant et se termine avec le code 0 quand le sandbox est prêt.

## Sur un Mac

Les étapes ci-dessus concernent le sandbox Docker. Sur un Mac, qui exécute l'application lui-même, lancez `scripts/setup-dev-env.sh` directement sur la machine :

1. **Outils en ligne de commande.** zgui n'a besoin que du compilateur et de l'éditeur de liens des outils en ligne de commande Xcode. Si le script dit qu'ils manquent, lancez `xcode-select --install`, attendez la fin de la boîte de dialogue, puis relancez le script. Aucune autre bibliothèque système n'est nécessaire, et aucune des règles de pare-feu ci-dessus ne s'applique.
2. **Rust.** `rustc --version` doit répondre ; sinon installez une chaîne stable avec `rustup`.
3. **Les outils.** `scripts/setup-dev-env.sh` installe `cargo-deny`, `cargo-nextest` et qlty ; `scripts/setup-dev-env.sh --check` signale seulement ce qui manque.
4. **Si `cargo install` ou `cargo build` n'atteint pas son registre.** Certaines machines d'entreprise envoient tous les téléchargements de crates.io vers un registre à elles (`[source.crates-io] replace-with = …` dans `~/.cargo/config.toml`). Un tel registre demande le réseau de l'entreprise ou le VPN : connectez-vous, puis lancez `cargo fetch` dans une sonde ou dans le workspace pour vérifier. Ne retirez pas le remplacement ; demandez à la personne qui l'a mis en place si le registre reste injoignable.

## Variantes

- **Avec le kit `sidekicks-dev`, rien à installer.** Une fois le kit publié (`scripts/publish-dev-kit.sh`, voir `sbx/kits/sidekicks-dev/README.md`), ajoutez-le après le kit Rust dans les `kits:` de votre `sbxenv.yaml` (`docker.io/k33g/sidekicks-dev-kit:0.1.0`) : il apporte make, pkg-config, les bibliothèques de zgui, cargo-deny, cargo-nextest et qlty, et `scripts/setup-dev-env.sh --check` réussit dans un nouveau sandbox sans lancer l'installation. Les hôtes de l'étape 1 restent nécessaires (cargo et qlty téléchargent pendant leur exécution).
- **Plusieurs sandboxes.** Retirez `--sandbox <nom-du-sandbox>` de la commande `allow` (ou de la commande `secret set`) pour appliquer la règle à tous.
- **Les deux dépôts de paquets Debian** (`deb.debian.org` et `dhi.io`) sont joignables par défaut. Si `apt-get update` échoue avec un 403, autorisez-les de la même façon.
- **Mettre à jour la chaîne Rust** demande `static.rust-lang.org` et `sh.rustup.rs`.
- **Lire la documentation des dépendances et de l'application Go d'origine** est facultatif et n'exige aucun des hôtes ci-dessus. Pour l'avoir dans le sandbox, autorisez `zgui.zortax.de` (zgui), `agentclientprotocol.com` et `docs.rs` (le protocole et les crates), puis `git.rickub.com` et `rickub.com` (la version Go 1.7.0).
- **Un autre hôte est bloqué.** Une dépendance ajoutée après la rédaction de cette page peut demander un hôte de plus. Une requête bloquée renvoie un 403 dont le corps explique pourquoi : lisez-le. `sbx policy log <nom-du-sandbox>` liste les connexions récentes avec l'hôte et la raison, et `sbx policy ls <nom-du-sandbox>` liste les règles actives. Si le message indique que le blocage vient d'une politique d'organisation, il ne vous appartient pas de le lever : demandez à la personne qui la gère.

## Voir aussi

- Les définitions de sandbox : `sbxenv.opus.yaml` et `sbxenv.sonnet.yaml`, à la racine du dépôt.
- Les règles du projet pour les sandboxes : [`CLAUDE.md`](../../../.claude/CLAUDE.md), règle 7 (en anglais).
