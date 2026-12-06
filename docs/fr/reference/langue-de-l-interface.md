# Référence : la langue de l'interface

L'interface parle anglais ou français, selon `ui.language` dans la configuration (`en` par défaut, `fr`). La décision est l'ADR 0011 ; le code est `sidekicks_ui::i18n` (`cargo doc -p sidekicks-ui --open`).

## Les éléments

| Élément | Rôle |
| --- | --- |
| `Text` | Une clé par texte de l'interface. Chaque clé est déclarée avec son texte anglais et son texte français dans une seule table (`crates/sidekicks-ui/src/i18n/texts.rs`) : une clé sans ses deux textes ne compile pas. |
| `Language` | `English` (par défaut) ou `French` ; `Language::from_code("fr")` lit `ui.language`. |
| `provide_language(signal)` | Appelé une fois par l'application : la langue que suivent toutes les vues en dessous. |
| `tr(Text::Key)`, `t!(Key)` | Un texte qui suit la langue, à mettre dans une vue : changer le signal le change à l'écran, sans rien remonter. |
| `tr_with(…)`, `t!(Key, nom = valeur)` | La même chose avec des `{variables}`. |
| `Text::render(langue, valeurs)` | Le texte en chaîne simple, pour une propriété qui n'est pas réactive. |
| `current_language()` | La langue en vigueur dans la portée courante. |
| `language()` | La langue en vigueur sous forme de fermeture, à appeler dans une fermeture réactive pour suivre un changement. |

## Règles

- Chaque texte qu'une personne lit, et chaque nom accessible, est une clé `Text`. Les titres et descriptions des agents et les noms des canaux sont les données de la personne : jamais traduits.
- Les deux textes d'une clé utilisent les mêmes `{variables}` : `cargo test -p sidekicks-ui` échoue sinon. Aucun texte n'est vide.
- Ajouter les textes d'une fonctionnalité, dans les deux langues, fait partie de la définition de « terminé » de cette fonctionnalité.
- Les problèmes de configuration ont leur propre catalogue dans `sidekicks-config`, dans les deux mêmes langues.
- Limite connue : les noms accessibles du dock redimensionnable (`Dock and centre`, `Dock`, `Centre`, `Resize the dock`) sont lus à la construction de la séparation ; ils suivent un changement de langue la prochaine fois que le dock est déplié.
