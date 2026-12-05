# Comment lancer les tests

Ce guide s'adresse aux personnes qui développent Sidekicks. Il suppose une machine préparée avec `scripts/setup-dev-env.sh` (voir [Comment préparer le sandbox de développement](preparer-le-sandbox-de-developpement.md)) ; sur un Mac, le même script vérifie ce qu'il faut.

## Tout lancer avant de pousser

```bash
make check
```

La commande enchaîne, et s'arrête au premier échec : `cargo fmt --check`, clippy sur toutes les crates avec les avertissements refusés, la vérification des en-têtes de licence, `cargo deny check`, puis tous les tests (tests Rust et tests des scripts shell). Aucun test n'a besoin d'un vrai agent ni du réseau.

Avant de fusionner, lancez `make verify` : c'est `make check`, puis la mesure qlty (`make quality`), qui écrit un rapport dans `.quality/` et échoue quand un seuil de `.quality/gate.json` n'est pas respecté (zéro erreur, avertissement et défaut de conception ; aucun fichier au-dessus d'une complexité de 60).

## Les tests qui ont besoin d'un agent

Ils n'utilisent jamais de vrai agent : `sidekicks-testkit` fournit `fake_agent()` (un faux agent ACP piloté par le texte du prompt, compilé avec `cargo build --offline` la première fois qu'un test le demande), `odd_agent(version)` (un petit agent Python qui répond n'importe quelle version du protocole, donc `python3` doit être installé) et `FakeCommands` (des scripts shell qui jouent `sbx` sur un `PATH` temporaire). Les prompts que comprend le faux agent sont listés dans `sidekicks_testkit::prompts` (`cargo doc -p sidekicks-testkit --open`).

## Ne lancer que ce sur quoi vous travaillez

| Vous voulez… | Lancez |
| --- | --- |
| tester une crate | `cargo test -p sidekicks-config` |
| lancer un test par son nom | `cargo test -p sidekicks-config nom_du_test` |
| vérifier les règles d'architecture | `cargo test -p sidekicks-testkit --test layering` |
| vérifier les en-têtes de licence | `make lint-headers` |
| formater le code | `make fmt` |
| voir toutes les cibles | `make help` |

## Quand une vérification échoue

- **`fmt-check` échoue** : lancez `make fmt`, puis relisez la différence.
- **`layering` échoue** : le message nomme la crate et la dépendance (par exemple `sidekicks-config (layer 0) depends on sidekicks-store (layer 0)`). Retirez la dépendance ou, si l'architecture change vraiment, mettez à jour ensemble `LAYERS` dans `crates/sidekicks-testkit/tests/layering.rs`, la [page d'architecture](../explanation/architecture.md) et le schéma.
- **`lint-headers` échoue** : ajoutez l'en-tête aux fichiers listés (voir [les cibles du Makefile](../reference/cibles-make.md#len-tête-de-licence)).
- **`quality` échoue** : lisez `.quality/report-latest.md` ; sa section *Gate violations* dit quoi corriger. Corrigez le code : ajouter une exclusion dans `.qlty/qlty.toml` ou assouplir `.quality/gate.json` demande l'accord du propriétaire.
- **`deny` échoue** sur une licence ou une source : la nouvelle dépendance n'est pas autorisée par `deny.toml`. Dites-le dans la pull request avant d'élargir la liste.

## Variantes

- Sur un Mac dont l'accès à crates.io passe par un registre d'entreprise, connectez-vous d'abord au réseau qu'il demande ; sinon cargo ne peut pas télécharger les crates.
- `cargo nextest run --workspace` est installé par le script de préparation et lance les tests Rust plus vite ; les doc-tests demandent toujours `cargo test --doc`.

## Voir aussi

- [Référence : les cibles du Makefile](../reference/cibles-make.md)
- [L'architecture du workspace](../explanation/architecture.md)
