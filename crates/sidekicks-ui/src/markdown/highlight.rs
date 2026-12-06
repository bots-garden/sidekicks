// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The colours of the code blocks (#59): tree-sitter, through `zgui-editor`'s one-shot
//! highlighter, chosen over `syntect` by measurement (ADR 0002, decision 3): a 300-line block is
//! highlighted in about 2 ms once its grammar is ready (6 to 44 ms the first time), against 40 to
//! 73 ms with `syntect`, and it adds 9 crates against 48.
//!
//! The languages are those of the Go version: Go, Bash, YAML, JSON, TypeScript, JavaScript,
//! Python, Rust and Markdown, plus TOML; all bundled, nothing downloaded. A capture of the
//! grammar becomes a class of the style sheet, whose colours come from the theme tokens.

use std::sync::OnceLock;

use zgui_editor::{LanguageConfig, LanguageRegistry, highlight};

/// A run of code with one colour: its text and its class (`None` for the plain colour).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    /// The text of the run.
    pub text: String,
    /// The class of its colour (`sk-syn-keyword`…), or `None`.
    pub class: Option<&'static str>,
}

/// The language a fence names (`rs`, `sh`, `yml`, `ts`…), when it is one that is coloured.
///
/// ```
/// use sidekicks_ui::markdown::language_name;
///
/// assert_eq!(language_name("sh"), Some("bash"));
/// assert_eq!(language_name("TypeScript"), Some("typescript"));
/// assert_eq!(language_name("cobol"), None);
/// ```
#[must_use]
pub fn language_name(fence: &str) -> Option<&'static str> {
    Some(match fence.to_ascii_lowercase().as_str() {
        "go" | "golang" => "go",
        "bash" | "sh" | "shell" | "zsh" | "console" => "bash",
        "yaml" | "yml" => "yaml",
        "json" | "jsonc" => "json",
        "typescript" | "ts" => "typescript",
        "javascript" | "js" | "mjs" | "cjs" => "javascript",
        "python" | "py" => "python",
        "rust" | "rs" => "rust",
        "markdown" | "md" => "markdown",
        "toml" => "toml",
        _ => return None,
    })
}

/// The class of a tree-sitter capture (`keyword.function`, `string.special.key`…), or `None`
/// for the plain colour.
///
/// ```
/// use sidekicks_ui::markdown::class_of;
///
/// assert_eq!(class_of("keyword.function"), Some("sk-syn-keyword"));
/// assert_eq!(class_of("string.special.key"), Some("sk-syn-property"));
/// assert_eq!(class_of("punctuation.bracket"), None);
/// ```
#[must_use]
pub fn class_of(capture: &str) -> Option<&'static str> {
    if capture.starts_with("string.special.key") {
        return Some("sk-syn-property");
    }
    // The Markdown grammar names its marks after what they are in a document.
    for (prefix, class) in [
        ("text.title", "sk-syn-keyword"),
        ("markup.heading", "sk-syn-keyword"),
        ("punctuation.special", "sk-syn-keyword"),
        ("text.literal", "sk-syn-string"),
        ("markup.raw", "sk-syn-string"),
        ("text.uri", "sk-syn-property"),
        ("text.reference", "sk-syn-property"),
        ("markup.link", "sk-syn-property"),
    ] {
        if capture.starts_with(prefix) {
            return Some(class);
        }
    }
    let family = capture.split('.').next().unwrap_or(capture);
    Some(match family {
        "keyword" | "tag" | "label" | "conditional" | "repeat" | "include" => "sk-syn-keyword",
        "string" | "escape" | "character" => "sk-syn-string",
        "comment" => "sk-syn-comment",
        "number" | "boolean" | "constant" | "float" => "sk-syn-constant",
        "function" | "constructor" | "method" => "sk-syn-function",
        "type" | "module" | "namespace" | "attribute" => "sk-syn-type",
        "property" | "field" => "sk-syn-property",
        _ => return None,
    })
}

/// The languages, registered once.
fn registry() -> &'static LanguageRegistry {
    static REGISTRY: OnceLock<LanguageRegistry> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let registry = LanguageRegistry::new().with_bundled();
        registry.register(LanguageConfig {
            name: "go".to_owned(),
            language: tree_sitter_go::LANGUAGE.into(),
            highlight_query: tree_sitter_go::HIGHLIGHTS_QUERY.to_owned(),
            injections_query: None,
            extensions: vec!["go".to_owned()],
        });
        registry.register(LanguageConfig {
            name: "javascript".to_owned(),
            language: tree_sitter_javascript::LANGUAGE.into(),
            highlight_query: tree_sitter_javascript::HIGHLIGHT_QUERY.to_owned(),
            injections_query: None,
            extensions: vec!["js".to_owned()],
        });
        // The TypeScript query only adds to JavaScript's.
        registry.register(LanguageConfig {
            name: "typescript".to_owned(),
            language: tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            highlight_query: format!(
                "{}\n{}",
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
                tree_sitter_javascript::HIGHLIGHT_QUERY
            ),
            injections_query: None,
            extensions: vec!["ts".to_owned()],
        });
        registry
    })
}

/// `code` in `language` (a name of [`language_name`]), cut into coloured runs; `None` when the
/// language is not known or its grammar does not load, and the code stays plain.
///
/// It parses the whole text and compiles the language's query: run it off the interface thread.
///
/// ```
/// use sidekicks_ui::markdown::paint;
///
/// let runs = paint("rust", "fn main() {}").unwrap();
/// assert_eq!(runs[0].text, "fn");
/// assert_eq!(runs[0].class, Some("sk-syn-keyword"));
/// assert_eq!(runs.iter().map(|run| run.text.as_str()).collect::<String>(), "fn main() {}");
/// ```
#[must_use]
pub fn paint(language: &str, code: &str) -> Option<Vec<Segment>> {
    let config = registry().by_name(language)?;
    let highlighted = highlight(&config, code)?;
    let classes: Vec<Option<&'static str>> = highlighted
        .captures
        .iter()
        .map(|capture| class_of(capture))
        .collect();
    let mut runs: Vec<Segment> = Vec::new();
    for (number, line) in code.split('\n').enumerate() {
        if number > 0 {
            push(&mut runs, "\n", None);
        }
        let spans = highlighted
            .lines
            .get(number)
            .map_or(&[][..], |spans| &spans[..]);
        for (text, class) in line_runs(line, spans, &classes) {
            push(&mut runs, text, class);
        }
    }
    Some(runs)
}

/// The runs of one line: each byte takes the class of the narrowest span over it.
fn line_runs<'line>(
    line: &'line str,
    spans: &[(u32, u32, u16)],
    classes: &[Option<&'static str>],
) -> Vec<(&'line str, Option<&'static str>)> {
    let mut best: Vec<Option<(usize, Option<&'static str>)>> = vec![None; line.len()];
    for &(start, end, capture) in spans {
        let start = usize::try_from(start).unwrap_or(usize::MAX).min(line.len());
        let end = usize::try_from(end).unwrap_or(usize::MAX).min(line.len());
        let class = classes.get(usize::from(capture)).copied().flatten();
        for slot in &mut best[start..end.max(start)] {
            if slot.is_none_or(|(width, _)| end - start < width) {
                *slot = Some((end - start, class));
            }
        }
    }
    let mut runs = Vec::new();
    let mut from = 0;
    for index in 1..=line.len() {
        let class_at = |at: usize| best[at].and_then(|(_, class)| class);
        let changes = index == line.len() || class_at(index) != class_at(from);
        if changes && line.is_char_boundary(index) {
            runs.push((&line[from..index], class_at(from)));
            from = index;
        }
    }
    runs
}

/// Adds `text` to the runs, joined to the last one when it has the same class.
fn push(runs: &mut Vec<Segment>, text: &str, class: Option<&'static str>) {
    match runs.last_mut() {
        Some(last) if last.class == class => last.text.push_str(text),
        _ => runs.push(Segment {
            text: text.to_owned(),
            class,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classes_of(language: &str, code: &str) -> Vec<&'static str> {
        paint(language, code)
            .unwrap_or_else(|| panic!("{language} is coloured"))
            .into_iter()
            .filter_map(|run| run.class)
            .collect()
    }

    #[test]
    fn every_language_of_the_go_version_is_coloured() {
        for (language, code) in [
            ("go", "package main\nfunc main() { fmt.Println(\"hi\") }"),
            ("bash", "if true; then echo \"hi\"; fi"),
            ("yaml", "kind: Pod # a pod"),
            ("json", "{\"kind\": 1}"),
            ("typescript", "const n: number = 1;"),
            ("javascript", "const n = \"one\";"),
            ("python", "def f():\n    return 'x'"),
            ("rust", "let x = 1; // one"),
            ("markdown", "# Title"),
            ("toml", "name = \"x\""),
        ] {
            assert!(!classes_of(language, code).is_empty(), "{language}");
        }
    }

    #[test]
    fn the_text_is_kept_whole_across_lines() {
        let code = "def f():\n    \"\"\"Doc.\"\"\"\n    return 'é'\n";
        let runs = paint("python", code).unwrap();
        assert_eq!(
            runs.iter().map(|run| run.text.as_str()).collect::<String>(),
            code
        );
        let classes = classes_of("python", code);
        assert!(classes.contains(&"sk-syn-keyword") && classes.contains(&"sk-syn-string"));
    }

    #[test]
    fn an_unknown_language_stays_plain() {
        assert_eq!(paint("cobol", "DISPLAY 'HI'."), None);
    }
}
