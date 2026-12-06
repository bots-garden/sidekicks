# Reference: the language of the interface

The interface speaks English or French, chosen by `ui.language` in the configuration (`en` by default, `fr`). The decision is ADR 0011; the code is `sidekicks_ui::i18n` (`cargo doc -p sidekicks-ui --open`).

## The pieces

| Piece | Role |
| --- | --- |
| `Text` | One key per text of the interface. Each key is declared with its English and its French text in one table (`crates/sidekicks-ui/src/i18n/texts.rs`): a key without both texts does not compile. |
| `Language` | `English` (default) or `French`; `Language::from_code("fr")` reads `ui.language`. |
| `provide_language(signal)` | Called once by the application: the language every view below follows. |
| `tr(Text::Key)`, `t!(Key)` | A text that follows the language, to put in a view: changing the signal changes it on screen, nothing remounted. |
| `tr_with(…)`, `t!(Key, name = value)` | The same with `{variables}`. |
| `Text::render(language, values)` | The text as a plain string, for a prop that is not reactive. |
| `current_language()` | The language in force in the current scope. |
| `language()` | The language in force as a closure, to call inside a reactive closure so that it follows a change. |

## Rules

- Every text a person reads, and every accessible name, is a `Text` key. Agent titles, descriptions and channel names are the person's data: never translated.
- Both texts of a key use the same `{variables}`: `cargo test -p sidekicks-ui` fails otherwise. No text is empty.
- Adding the texts of a feature, in both languages, is part of that feature's definition of done.
- Configuration problems have their own catalogue in `sidekicks-config`, in the same two languages.
- Known limit: the accessible names of the resizable dock (`Dock and centre`, `Dock`, `Centre`, `Resize the dock`) are read when the split is built; they follow a language change the next time the dock is unfolded.
