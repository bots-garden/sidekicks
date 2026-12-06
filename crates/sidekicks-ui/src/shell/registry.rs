// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The panels of the dock, registered once: adding a panel is one call.

use std::fmt;

use zgui::prelude::*;

use crate::i18n::Text;

/// A panel of the dock: an id (kept in the saved layout), a title, an icon and its view.
#[derive(Clone, Copy)]
pub struct Panel {
    /// The id kept in the saved layout; never shown.
    pub id: &'static str,
    /// The name shown in the dock and read by screen readers, in the language of the interface.
    pub title: Text,
    /// A one-character icon shown in the dock.
    pub icon: &'static str,
    /// Builds the panel's content.
    pub view: fn() -> AnyView,
}

impl fmt::Debug for Panel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Panel")
            .field("id", &self.id)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

/// Why a panel could not be registered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RegistryError {
    /// Another panel already has this id.
    DuplicateId(&'static str),
    /// The id is empty.
    EmptyId,
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RegistryError::DuplicateId(id) => {
                write!(formatter, "a panel `{id}` is already registered")
            }
            RegistryError::EmptyId => formatter.write_str("a panel needs an id"),
        }
    }
}

impl std::error::Error for RegistryError {}

/// The panels of the dock, in the order they were registered.
///
/// ```
/// use sidekicks_ui::shell::{Panel, PanelRegistry};
/// use sidekicks_ui::i18n::Text;
/// use zgui::prelude::*;
///
/// fn logs() -> AnyView { AnyView::new(view! { text {"Logs"} }) }
///
/// let mut registry = PanelRegistry::new();
/// registry.register(Panel { id: "logs", title: Text::PanelLogs, icon: "≡", view: logs }).unwrap();
/// assert_eq!(registry.get("logs").map(|panel| panel.title), Some(Text::PanelLogs));
/// assert!(registry.register(Panel { id: "logs", title: Text::PanelAgents, icon: "≡", view: logs }).is_err());
/// ```
#[derive(Clone, Debug, Default)]
pub struct PanelRegistry {
    panels: Vec<Panel>,
}

impl PanelRegistry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `panel` after the others.
    ///
    /// # Errors
    ///
    /// [`RegistryError::DuplicateId`] when its id is taken, [`RegistryError::EmptyId`] when it
    /// has none.
    pub fn register(&mut self, panel: Panel) -> Result<(), RegistryError> {
        if panel.id.is_empty() {
            return Err(RegistryError::EmptyId);
        }
        if self.get(panel.id).is_some() {
            return Err(RegistryError::DuplicateId(panel.id));
        }
        self.panels.push(panel);
        Ok(())
    }

    /// The panel with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Panel> {
        self.panels.iter().find(|panel| panel.id == id)
    }

    /// The panels, in the order they were registered.
    pub fn iter(&self) -> impl Iterator<Item = &Panel> {
        self.panels.iter()
    }

    /// The panels, in the order they were registered, taken out of the registry.
    #[must_use]
    pub fn into_panels(self) -> Vec<Panel> {
        self.panels
    }

    /// How many panels are registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.panels.len()
    }

    /// Whether no panel is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.panels.is_empty()
    }

    /// The id to show: `wanted` when it is registered, else the first panel's.
    #[must_use]
    pub fn resolve(&self, wanted: &str) -> Option<&'static str> {
        self.get(wanted)
            .or_else(|| self.panels.first())
            .map(|panel| panel.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty() -> AnyView {
        AnyView::new(view! { text {""} })
    }

    fn panel(id: &'static str) -> Panel {
        Panel {
            id,
            title: Text::PanelLogs,
            icon: "•",
            view: empty,
        }
    }

    #[test]
    fn panels_keep_the_order_they_were_registered_in() {
        let mut registry = PanelRegistry::new();
        for id in ["channels", "agents", "settings", "logs"] {
            registry.register(panel(id)).unwrap();
        }
        let ids: Vec<_> = registry.iter().map(|panel| panel.id).collect();
        assert_eq!(ids, ["channels", "agents", "settings", "logs"]);
        assert_eq!(registry.len(), 4);
    }

    #[test]
    fn a_duplicate_id_is_refused_and_the_first_panel_stays() {
        let mut registry = PanelRegistry::new();
        registry.register(panel("logs")).unwrap();
        let again = Panel {
            title: Text::PanelAgents,
            ..panel("logs")
        };
        assert_eq!(
            registry.register(again),
            Err(RegistryError::DuplicateId("logs"))
        );
        assert_eq!(registry.get("logs").unwrap().title, Text::PanelLogs);
        assert_eq!(registry.len(), 1);
    }

    #[test]
    fn an_empty_id_is_refused() {
        assert_eq!(
            PanelRegistry::new().register(panel("")),
            Err(RegistryError::EmptyId)
        );
    }

    #[test]
    fn an_unknown_saved_panel_falls_back_to_the_first() {
        let mut registry = PanelRegistry::new();
        assert_eq!(registry.resolve("logs"), None);
        registry.register(panel("channels")).unwrap();
        registry.register(panel("logs")).unwrap();
        assert_eq!(registry.resolve("logs"), Some("logs"));
        assert_eq!(registry.resolve("removed-panel"), Some("channels"));
    }

    #[test]
    fn errors_are_sentences() {
        assert_eq!(
            RegistryError::DuplicateId("logs").to_string(),
            "a panel `logs` is already registered"
        );
    }
}
