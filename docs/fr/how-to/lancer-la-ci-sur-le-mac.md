# Comment lancer la CI sur le Mac

Les vérifications de Sidekicks tournent sur le Mac du propriétaire, pas sur un service hébergé (ADR 0012). Une pull request n'est fusionnée qu'une fois son commit marqué `ci/macos` = `success` ; ce guide montre comment lui donner ce statut.

Il suppose un Mac avec les outils de développement installés (`scripts/setup-dev-env.sh --check` ne signale rien) et le CLI GitHub connecté (`gh auth status`).

## Vérifier une pull request

Depuis le dossier du dépôt :

```bash
make ci PR=42
```

La commande :

1. trouve le dernier commit de la pull request 42 et le récupère ;
2. l'extrait dans le worktree de CI, `~/Library/Caches/sidekicks-ci/worktree` (ta copie de travail n'est pas touchée, quel que soit son état) ;
3. marque le commit `ci/macos` = *pending* sur GitHub ;
4. lance `make verify` (le contrôle, puis qlty) ;
5. marque le commit *success* ou *failure*, et se termine avec le même résultat.

La page de la pull request affiche le statut à côté de son dernier commit. Le premier lancement compile tout ; les suivants réutilisent le cache de compilation du worktree de CI.

## Vérifier une branche sans pull request

```bash
make ci BRANCH=59-code-blocks
```

## Quand ça échoue

Lis la sortie au-dessus de la dernière ligne : c'est celle de `make verify`. Corrige la branche (ou demande la correction), pousse-la, et relance `make ci PR=42` : un nouveau commit a besoin de son propre statut.

## Variantes

- Pour garder le worktree de CI ailleurs (autre disque, plus de place) : `SIDEKICKS_CI_DIR=/Volumes/Travail/sidekicks-ci make ci PR=42`.
- Pour repartir d'un cache de compilation vide : supprime le dossier du worktree de CI, puis lance `git worktree prune` dans le dépôt.

## Voir aussi

- [Les cibles du Makefile](../reference/cibles-make.md) : ce que lancent `ci` et `verify`.
- [Comment lancer les tests](lancer-les-tests.md) : les vérifications une par une.
