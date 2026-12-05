# Référence : les cibles du Makefile

Le `Makefile` à la racine est le point d'entrée unique des commandes du projet. `make help` affiche cette liste.

## Cibles

| Cible | Lance | Dépend de |
| --- | --- | --- |
| `help` | Liste les cibles et leur description. | — |
| `build` | `cargo build --workspace` | — |
| `run` | `cargo run -p sidekicks` (le binaire ne fait encore rien). | — |
| `check` | Le contrôle qualité : tous les linters, puis tous les tests. | `lint`, `test` |
| `verify` | Avant de fusionner. Aujourd'hui identique à `check`. | `check` |
| `test` | Tous les tests. | `test-rust`, `test-scripts` |
| `test-rust` | `cargo test --workspace` (tests unitaires, d'intégration et doc-tests). | — |
| `test-scripts` | `scripts/check-license-headers_test.sh` | — |
| `lint` | Tous les linters. | `fmt-check`, `clippy`, `lint-headers`, `deny` |
| `fmt` | `cargo fmt --all` | — |
| `fmt-check` | `cargo fmt --all --check` | — |
| `clippy` | `cargo clippy --workspace --all-targets -- -D warnings` | — |
| `lint-headers` | `scripts/check-license-headers.sh` | — |
| `deny` | `cargo deny check` (vulnérabilités, licences, versions en double, sources ; configuré par `deny.toml`). | — |

La variable `CARGO` (par défaut `cargo`) choisit le binaire cargo. Les scripts sont lancés par `bash` : un bit exécutable perdu ne casse pas une cible.

## Fichiers de configuration

| Fichier | Rôle |
| --- | --- |
| `Cargo.toml` | Le workspace : membres (`crates/*`), champs de paquet communs, dépendances partagées, lints (`[workspace.lints]`). `spikes/` est exclu. |
| `rust-toolchain.toml` | Rust 1.99.0 avec `rustfmt` et `clippy` (lu par rustup). |
| `rustfmt.toml` | Formatage : édition 2024, largeur 100. |
| `deny.toml` | cargo-deny : licences autorisées (`MIT`, `Apache-2.0`, `Unicode-3.0`), sources autorisées (crates.io seulement aujourd'hui). |
| `.editorconfig` | UTF-8, LF, saut de ligne final ; 4 espaces en Rust et TOML, 2 en shell, YAML et JSON, tabulations dans le Makefile. |

## Lints

Définis une fois dans `[workspace.lints]` du `Cargo.toml` racine et hérités par chaque crate (`[lints] workspace = true`). Comme clippy tourne avec `-D warnings`, chaque `warn` fait échouer le contrôle.

| Groupe | Lints |
| --- | --- |
| rustc | `unsafe_code` = forbid ; `missing_docs`, `unreachable_pub` = warn |
| clippy | `all`, `pedantic` = warn (`module_name_repetitions` autorisé) ; `dbg_macro`, `todo`, `unimplemented`, `print_stdout`, `print_stderr` = warn |

## L'en-tête de licence

Chaque fichier source écrit à la main porte cette ligne dans ses trois premières lignes, avec la syntaxe de commentaire du fichier :

```text
// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
# Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE
```

| Vérifié | Non vérifié |
| --- | --- |
| Les fichiers connus de git (suivis, ou nouveaux et non ignorés) en `.rs`, `.sh`, `.py`, `.toml`, `.yml`, `.yaml`, plus `Makefile` et `.editorconfig` | `Cargo.lock`, `spikes/`, `agents/`, `*/fixtures/*`, `*/testdata/*`, `sbxenv.*.yaml`, `git.sh`, `.claude/`, `.memory/`, `.quality/`, `.qlty/` |

`scripts/check-license-headers.sh [racine]` sort avec 0 et affiche `licence headers: ok`, ou sort avec 1 et affiche `missing licence header: <fichier>` pour chaque fichier.
