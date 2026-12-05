// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Where a key or a value is in the file: line and column from the byte range of the node of the
//! `yaml-edit` tree (ADR 0004; Go: `position`, `keyPosition`, `displayPath`).

use std::str::FromStr;

use yaml_edit::{Document, YamlNode};

/// Finds the place of a path (`["agents", "0", "name"]`) in one configuration text.
pub(crate) struct Locator<'a> {
    text: &'a str,
    root: Option<YamlNode>,
}

impl<'a> Locator<'a> {
    /// A locator for `text`; without a tree (a text `yaml-edit` cannot read), every place is
    /// unknown (0, 0).
    pub(crate) fn new(text: &'a str) -> Self {
        let root = Document::from_str(text)
            .ok()
            .and_then(|document| document.as_mapping())
            .map(YamlNode::Mapping);
        Self { text, root }
    }

    /// Line and column (1-based) of the value at `path`, or of its closest existing parent when
    /// it does not exist (a missing key is reported on its mapping).
    pub(crate) fn value(&self, path: &[String]) -> (usize, usize) {
        self.deepest(path)
            .map_or((0, 0), |node| self.place(node.byte_range().start))
    }

    /// Line and column of the key at the end of `path` (an unknown key, a key not allowed here),
    /// or of the value of its parent when the key cannot be found.
    pub(crate) fn key(&self, path: &[String]) -> (usize, usize) {
        let Some((key, parent)) = path.split_last() else {
            return self.value(path);
        };
        let offset = self
            .node(parent)
            .as_ref()
            .and_then(YamlNode::as_mapping)
            .and_then(|mapping| mapping.find_entry_by_key(key.as_str()))
            .and_then(|entry| entry.key_node())
            .map(|key| key.byte_range().start);
        offset.map_or_else(|| self.value(parent), |offset| self.place(offset))
    }

    /// The text of the scalar at `path`, when there is one.
    pub(crate) fn scalar(&self, path: &[String]) -> Option<String> {
        match self.node(path)? {
            YamlNode::Scalar(scalar) => Some(scalar.as_string()),
            _ => None,
        }
    }

    /// The node at `path`, when the whole path exists.
    fn node(&self, path: &[String]) -> Option<YamlNode> {
        path.iter()
            .try_fold(self.root.clone()?, |node, segment| child(&node, segment))
    }

    /// The node at `path`, or the deepest node of the path that exists.
    fn deepest(&self, path: &[String]) -> Option<YamlNode> {
        let mut node = self.root.clone()?;
        for segment in path {
            match child(&node, segment) {
                Some(next) => node = next,
                None => break,
            }
        }
        Some(node)
    }

    /// The 1-based line and column (in characters) of a byte offset.
    fn place(&self, offset: u32) -> (usize, usize) {
        let offset = usize::try_from(offset).map_or(self.text.len(), |o| o.min(self.text.len()));
        let before = self.text.get(..offset).unwrap_or(self.text);
        let line = before.matches('\n').count() + 1;
        let column = before
            .rsplit('\n')
            .next()
            .map_or(0, |last| last.chars().count())
            + 1;
        (line, column)
    }
}

/// The value of key `segment` of a mapping, or item `segment` of a sequence.
fn child(node: &YamlNode, segment: &str) -> Option<YamlNode> {
    if let Some(mapping) = node.as_mapping() {
        mapping.get(segment)
    } else if let Some(sequence) = node.as_sequence() {
        sequence.get(segment.parse().ok()?)
    } else {
        None
    }
}

/// `["agents", "0", "name"]` as people read it: `agents[0].name`.
pub(crate) fn display_path(path: &[String]) -> String {
    let mut text = String::new();
    for segment in path {
        if segment.parse::<usize>().is_ok() {
            text.push('[');
            text.push_str(segment);
            text.push(']');
        } else {
            if !text.is_empty() {
                text.push('.');
            }
            text.push_str(segment);
        }
    }
    text
}

/// A path from its segments.
pub(crate) fn path(segments: &[&str]) -> Vec<String> {
    segments.iter().map(|&segment| segment.to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "version: 1\nagents:\n  - name: alice # me\n    comand: mm\n    runtime:\n      type: local\nchannels:\n  - name: général\n    agents: [alice, bob]\n";

    #[test]
    fn values_keys_and_missing_keys_have_a_place() {
        let locator = Locator::new(TEXT);
        assert_eq!(locator.value(&path(&["agents", "0", "name"])), (3, 11));
        assert_eq!(locator.key(&path(&["agents", "0", "comand"])), (4, 5));
        // A missing key is reported on its mapping.
        assert_eq!(locator.value(&path(&["agents", "0", "command"])), (3, 5));
        assert_eq!(locator.value(&path(&["agents", "0", "runtime"])), (6, 7));
        assert_eq!(
            locator.value(&path(&["channels", "0", "agents", "1"])),
            (9, 21)
        );
    }

    #[test]
    fn columns_count_characters_not_bytes() {
        let locator = Locator::new("é: [x]\nb: 1\n");
        assert_eq!(locator.value(&path(&["b"])), (2, 4));
        let locator = Locator::new(TEXT);
        assert_eq!(locator.value(&path(&["channels", "0", "agents"])), (9, 13));
    }

    #[test]
    fn a_text_without_a_mapping_has_no_places() {
        assert_eq!(Locator::new("- a\n").value(&path(&["a"])), (0, 0));
    }

    #[test]
    fn scalars_are_read_as_written() {
        let locator = Locator::new(TEXT);
        assert_eq!(
            locator.scalar(&path(&["agents", "0", "runtime", "type"])),
            Some("local".into())
        );
        assert_eq!(locator.scalar(&path(&["agents"])), None);
    }

    #[test]
    fn paths_are_shown_as_in_the_go_version() {
        assert_eq!(
            display_path(&path(&["agents", "0", "name"])),
            "agents[0].name"
        );
        assert_eq!(
            display_path(&path(&["channels", "1", "agents", "0"])),
            "channels[1].agents[0]"
        );
        assert_eq!(display_path(&[]), "");
    }
}
