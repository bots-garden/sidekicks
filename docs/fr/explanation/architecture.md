# L'architecture du workspace — explication

## De quoi s'agit-il ?

Sidekicks est un workspace Cargo de quatorze crates. Cette page explique pourquoi le code est découpé ainsi, quelles sont les couches, et comment ce découpage reste respecté à mesure que le code grandit. Les raisons de chaque choix technique sont dans les [décisions d'architecture](../../adr/README.md) (en anglais ; l'ADR 0007 consigne cette architecture) ; cette page les relie.

![Les crates et leurs dépendances](../../diagrams/crates.svg)

La source du schéma est [`docs/diagrams/crates.drawio`](../../diagrams/crates.drawio) (à ouvrir avec diagrams.net ou l'extension Draw.io de VS Code ; il est généré par `.claude/skills/drawio-fancy-diagram/generator/examples/sidekicks_crates.py`).

## Les crates, couche par couche

Une crate ne peut dépendre que de crates d'une couche inférieure. Les numéros de couche sont ceux qu'utilise le test `layering`.

| Couche | Crate | À quoi elle sert | Paquet Go porté |
| --- | --- | --- | --- |
| 0 | `sidekicks-events` | Le bus d'événements entre le domaine et l'interface. | `internal/events` |
| 0 | `sidekicks-config` | Charger, valider, enregistrer et surveiller le fichier de configuration (format inchangé). | `internal/config` |
| 0 | `sidekicks-acp` | Le client Agent Client Protocol sur stdio. | `internal/acp` |
| 0 | `sidekicks-store` | L'historique : canaux, membres, messages. | `internal/store` |
| 1 | `sidekicks-workspace` | Le dossier d'un agent (monté par son sandbox sbx) et ses terminaux. | `internal/workspace` |
| 1 | `sidekicks-agents` | Les processus des agents : démarrage à la demande, limite, arrêt au repos, états, journaux. | `internal/agents` |
| 1 | `sidekicks-creator` | L'assistant qui crée un agent avec l'aide d'un autre agent. | `internal/creator` |
| 1 | `sidekicks-testkit` | Faux agent ACP, doublures en mémoire, jeux de données ; dépendance de test uniquement. | — |
| 2 | `sidekicks-channels` | Canaux, routage, sessions, contexte non vu, file d'attente. | `internal/channels` |
| 2 | `sidekicks-lifecycle` | `sbx env create` et `sbx env rm` du sandbox d'un agent. | `internal/lifecycle` |
| 3 | `sidekicks-sbxcreate` | L'assistant qui écrit un `sbxenv.yaml` pour un nouvel agent. | `internal/sbxcreate` |
| 4 | `sidekicks-app` | Les services qu'appelle l'interface ; les erreurs deviennent des messages lisibles ; l'application assemblée (`Application` : la configuration en service et le gestionnaire d'agents qui la suit). | `internal/app` |
| 5 | `sidekicks-ui` | Les vues zgui. | l'interface Svelte |
| 6 | `sidekicks` | Le binaire : runtime, fenêtre, disposition enregistrée (il lit l'emplacement du dossier de configuration dans `sidekicks-config`) ; il démarre l'`Application`, la relie aux vues par le bus d'événements, et l'arrête quand la fenêtre se ferme. Aucune logique. | `main.go` |

Les liens entre les crates du domaine reprennent les imports de l'application Go 1.7.0, relevés dans ses sources : le portage garde la forme qui marchait déjà et change ce qu'il y a dans chaque boîte.

## Pourquoi c'est conçu ainsi

**Le domaine se teste sans fenêtre.** Tout ce qui décide quelque chose (router un message, démarrer un agent, enregistrer la configuration) vit dans des crates qui ignorent tout de l'interface. Leurs tests tournent sans écran, dans le sandbox de développement où aucune fenêtre ne peut s'ouvrir. Seuls `sidekicks-ui` et le binaire peuvent dépendre de zgui ([ADR 0002](../../adr/0002-ui-stack.md)).

**Les dépendances ne vont que vers le bas.** Une crate basse ne connaît jamais une crate plus haute : il n'y a pas de cycle, et chaque crate se compile et se teste seule. Un changement de l'interface ne recompile jamais le stockage.

**Un seul endroit possède le runtime.** Le binaire crée le runtime tokio et le confie à zgui ; les crates du domaine peuvent utiliser les minuteries et les canaux de tokio, mais ne démarrent jamais de runtime ([ADR 0006](../../adr/0006-async-runtime.md)). Le client ACP et le stockage restent indépendants du runtime ([ADR 0003](../../adr/0003-acp-client-library.md), [ADR 0005](../../adr/0005-history-store.md)).

**Les types des bibliothèques restent dans leur crate.** Les types de la bibliothèque ACP ne sortent jamais de `sidekicks-acp` ; redb ne sort jamais de `sidekicks-store`. On peut alors remplacer une bibliothèque en ne touchant qu'une crate.

**L'interface passe par les services.** `sidekicks-ui` ne dépend que de `sidekicks-app`, pas des crates du domaine : une personne voit toujours un message d'erreur écrit pour elle, jamais l'erreur brute d'une bibliothèque.

## Comment les règles sont vérifiées

Les règles écrites dérivent ; un test, non. Le test `layering` de `sidekicks-testkit` lit le vrai graphe des dépendances avec `cargo metadata` et échoue quand :

- une crate du workspace n'a pas de couche (une nouvelle crate doit être placée) ;
- une crate dépend d'une crate de la même couche ou d'une couche supérieure ;
- `sidekicks-testkit` est utilisée ailleurs qu'en dépendance de test ;
- une crate autre que `sidekicks-ui` et `sidekicks` atteint zgui, directement ou par une autre crate ;
- une crate autre que le binaire active le runtime de tokio (`rt`, `rt-multi-thread`, `full`, `test-util`) ailleurs que dans ses dépendances de test. Cargo fusionne les fonctionnalités demandées par toutes les crates, donc le graphe résolu ne dit pas quelle crate a activé le runtime : cette règle lit plutôt les fonctionnalités que chaque crate *déclare*. Les tests peuvent construire un runtime (dépendances de test), tout comme `sidekicks-testkit`, qui n'est qu'une dépendance de test et dont le faux agent est un programme à part.

Il tourne à chaque `make check`.

## Alternatives écartées

- **Une seule crate avec des modules.** Plus simple au départ, mais rien n'empêcherait le stockage d'importer l'interface, et chaque changement recompilerait tout.
- **Moins de crates, plus grosses** (une crate « domaine »). Cela cacherait les frontières que l'application Go avait trouvées utiles, et cette crate deviendrait l'endroit où tout dépend de tout.
- **Une liste de liens autorisés au lieu de couches.** Plus précis, mais chaque nouvelle dépendance demanderait de modifier le test même quand elle va évidemment vers le bas. Les couches disent la seule chose qui compte : le sens.

## Les liens avec le reste

- Lancer les tests et le contrôle qualité : [Comment lancer les tests](../how-to/lancer-les-tests.md).
- Les commandes : [Référence : les cibles du Makefile](../reference/cibles-make.md).
- Comment le domaine prévient l'interface : [Référence : les événements](../reference/evenements.md).
