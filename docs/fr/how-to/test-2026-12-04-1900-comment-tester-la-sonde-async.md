# Comment tester la sonde async (ticket #21)

> **Guide de test — 2026-12-04 19:00 CET**, pour le dépôt sur la branche `21-async-runtime-spike` (sonde `spikes/async-probe`, ADR [0006](../../adr/0006-async-runtime.md), en anglais). Quand la sonde change, écrire un nouveau fichier `test-<date>-<heure>-…`.

La sonde vérifie comment le travail fait hors du fil de l'interface (agents, minuteurs) arrive dans l'interface zgui. Tout ce qui peut tourner sans fenêtre a été exécuté dans le bac de développement (Linux, sans affichage) et est consigné dans l'ADR. **Ce que vous seul pouvez vérifier se fait sur un Mac, avec une vraie fenêtre** : c'est la deuxième partie.

## 1. Les vérifications automatiques (toute machine avec Rust)

```bash
cd spikes/acp-probe && cargo build --bin fake_agent   # le faux agent ACP que les tests lancent
cd ../async-probe
cargo test --release -- --nocapture --test-threads=1
```

Attendu : 5 fichiers de tests passent (`acp_executors`, `cancel`, `domain_time`, `stream`, `tokio_install`). `stream` dure environ 18 s et affiche un tableau : pour 500 et 5 000 événements/s et trois ponts, `delivered` égale le total, `out of order` vaut 0, `view runs` vaut environ 180 (60 images/s pendant 3 s : un seul redessin par image, quel que soit le débit). La première compilation télécharge et compile zgui (quelques minutes).

Envoyez-moi le tableau si ses chiffres diffèrent beaucoup de ceux de l'ADR : les latences sur un Mac sont ce qui est intéressant.

## 2. La fenêtre (macOS)

```bash
cd spikes/async-probe
cargo run --release --bin window            # 500 événements par seconde
RATE=5000 cargo run --release --bin window  # dix fois plus
```

Ce que vous devez voir :

1. Une fenêtre « Sidekicks — async probe » avec une ligne de compteurs (**events received**, **view runs**, **latency p99 / max over the last second**) et un texte qui grandit (il garde ses 20 000 derniers caractères). **Sans toucher à la fenêtre**, le compteur doit monter et le texte défiler : c'est le but (une fenêtre inactive qui se redessine seule quand des événements arrivent). Si elle ne bouge que lorsque vous bougez la souris, dites-le : c'est le réveil de la plateforme.
2. La fenêtre doit rester réactive (redimensionner, déplacer) avec `RATE=5000`.
3. **Fermez la fenêtre** (bouton rouge). Elle ne doit **pas** se fermer tout de suite : une ligne « stopping agents… » apparaît, puis un journal de trois faux agents (`good`, `hung`, `slow-afterStop`) avec leurs temps, qui finit par « all stopped, quitting », puis l'application quitte seule, au bout d'environ 6 s (`hung` est tué à 3 s, le `afterStop` lent est coupé à 6 s, 5 s après son début). Refermer pendant ce temps ne doit rien faire.

Rapportez dans le ticket #21 ce que vous avez vu pour chacun des trois points, la latence p99 affichée à 500 et à 5 000 événements/s, et si la fenêtre était fluide.
