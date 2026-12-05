# ADR 0011 — Interface language

- **Status**: accepted (2026-12-05) — port of the Go version's [ADR 0005](https://git.rickub.com/bots-garden/sidekicks/src/branch/main/docs/adr/0005-interface-language.md); the catalogue moves from TypeScript to Rust
- **Issue**: [#24](https://github.com/bots-garden/sidekicks/issues/24)

## Decisions

- English is the default: `ui.language` defaults to `en`, and the default configuration file is written in English.
- French stays available with `ui: language: fr`; a change applies live, like any configuration change.
- Every text of the interface lives in one catalogue in Rust, keyed by an enum or constants: the English text is the reference, and a unit test checks that every key has a French text with the same `{variables}`. Configuration errors have their own catalogue in `sidekicks-config` (#33), in the same two languages.
- Agent titles, descriptions and channel names come from the person's file and are never translated.
- The domain crates produce codes, not sentences; the interface and `sidekicks-app` turn them into text in the chosen language.

## Rejected alternatives

- **An i18n library** (Fluent, gettext): a dependency and a file format for two languages and a few hundred keys; a typed table does the same, checked by the compiler and one test.
- **English only**: simpler, but loses the French interface the first users want.
- **Following the operating system's language**: unpredictable for screenshots and test guides; an explicit key in the file is visible and versioned.
