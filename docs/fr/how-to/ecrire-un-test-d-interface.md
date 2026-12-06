# Comment écrire un test d'interface

Ce guide s'adresse aux personnes qui développent Sidekicks. Les tests d'interface tournent sans écran (dans le sandbox et en CI) avec le kit de test sans affichage de zgui ; une capture d'écran n'est jamais la seule vérification. Il suppose que vous connaissez la vue testée.

## Étapes

1. Créez `crates/sidekicks-ui/tests/<vue>.rs` et commencez-le par `mod support;` : il apporte `support::Harness` (`crates/sidekicks-ui/tests/support/mod.rs`).
2. Montez la vue dans `SidekicksTheme`, en gardant les signaux à vérifier :

   ```rust
   let harness = Harness::mount(|| view! { SidekicksTheme { MaVue(state = state) } });
   ```

3. Trouvez les éléments comme le ferait une personne ou un lecteur d'écran — par nom accessible (`harness.by_label("Logs")`), par rôle (`harness.by_role(Role::Status)`) — jamais par position. Si un élément n'a pas de nom, donnez-lui en un avec `a11y:label` : le test a trouvé un manque d'accessibilité.
4. Agissez : `harness.click_label("Logs")` (ou `harness.click(node)`), `harness.press(node, NamedKey::Enter)`. Chacun lance une image (frame) ensuite.
5. Vérifiez ce qui est affiché (`harness.text()`) et les signaux que la vue écrit.
6. Lancez-le : `cargo test -p sidekicks-ui --test <vue>`.

`tests/shell_interaction.rs` sert d'exemple : boutons du dock nommés d'après leur panneau, un clic qui affiche un panneau et enregistre le choix, le repli par clic et par Entrée, la ligne d'état annoncée comme un statut.

## Variantes

- **Le temps** (une infobulle, un délai) : `harness.window.advance(Duration::from_millis(…))` avance l'horloge du kit et lance une image.
- **Des événements du domaine** : créez un bus avec `sidekicks_app::events::channel()`, videz-le dans la vue avec `sidekicks_ui::bridge::drain_events`, émettez, puis `harness.frame()` (voir `tests/bridge.rs`).
- **Pas de mise en page dans le kit** : un élément n'a pas de taille tant que le test ne lui en donne pas ; `click` place d'abord l'élément à un endroit à lui. Ne vérifiez ici ni positions ni tailles ; il faut pour cela une vraie fenêtre (un guide de test pour le Mac du propriétaire).

## Voir aussi

- [Comment lancer les tests](lancer-les-tests.md)
- [La fenêtre](../reference/la-fenetre.md)
