// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The layout the person left: the width of the dock, whether it is folded, which panel is
//! shown. Saved as JSON (`layout.json` next to the configuration's preferences) and read back
//! at the next launch.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The share of the window the dock takes at first, as a percentage.
pub const DEFAULT_DOCK: f64 = 24.0;

/// The narrowest and widest dock, as percentages of the window.
pub const DOCK_RANGE: (f64, f64) = (12.0, 50.0);

/// The layout of the window.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Layout {
    /// The dock's share of the window, as a percentage.
    pub dock: f64,
    /// Whether the dock is folded away.
    pub collapsed: bool,
    /// The id of the panel shown in the dock.
    pub panel: String,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            dock: DEFAULT_DOCK,
            collapsed: false,
            panel: "channels".to_owned(),
        }
    }
}

impl Layout {
    /// Reads the layout saved at `path`. A missing, unreadable or damaged file gives the
    /// default layout: a layout is never worth an error at launch.
    ///
    /// ```
    /// use sidekicks_ui::shell::Layout;
    ///
    /// let layout = Layout::load(std::path::Path::new("/nowhere/layout.json"));
    /// assert_eq!(layout, Layout::default());
    /// ```
    #[must_use]
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Layout>(&text).ok())
            .map(Layout::clamped)
            .unwrap_or_default()
    }

    /// Writes the layout to `path`, creating its folder.
    ///
    /// # Errors
    ///
    /// When the folder or the file cannot be written.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        std::fs::write(path, text + "\n")
    }

    /// The same layout with the dock's share kept inside [`DOCK_RANGE`].
    #[must_use]
    pub fn clamped(mut self) -> Self {
        self.dock = if self.dock.is_finite() {
            self.dock.clamp(DOCK_RANGE.0, DOCK_RANGE.1)
        } else {
            DEFAULT_DOCK
        };
        self
    }

    /// The layout to start with: the saved one, but never on the Settings panel, which opens
    /// only when asked for (the panel shown is then the default one).
    ///
    /// ```
    /// use sidekicks_ui::shell::Layout;
    ///
    /// let saved = Layout { panel: "settings".into(), ..Layout::default() };
    /// assert_eq!(saved.at_launch().panel, Layout::default().panel);
    /// let agents = Layout { panel: "agents".into(), ..Layout::default() };
    /// assert_eq!(agents.at_launch().panel, "agents");
    /// ```
    #[must_use]
    pub fn at_launch(mut self) -> Self {
        if self.panel == "settings" {
            self.panel = Self::default().panel;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("sidekicks-layout-{}-{name}", std::process::id()))
    }

    #[test]
    fn a_saved_layout_is_read_back() {
        let path = temporary("roundtrip").join("layout.json");
        let layout = Layout {
            dock: 30.0,
            collapsed: true,
            panel: "logs".into(),
        };
        layout.save(&path).unwrap();
        assert_eq!(Layout::load(&path), layout);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn a_damaged_file_gives_the_default_layout() {
        let path = temporary("damaged.json");
        std::fs::write(&path, "{ not json").unwrap();
        assert_eq!(Layout::load(&path), Layout::default());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn missing_keys_take_their_default() {
        let path = temporary("partial.json");
        std::fs::write(&path, r#"{"panel": "agents"}"#).unwrap();
        let layout = Layout::load(&path);
        assert_eq!(layout.panel, "agents");
        assert_eq!(layout.dock, DEFAULT_DOCK);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn an_out_of_range_dock_is_brought_back_into_range() {
        let wide = Layout {
            dock: 90.0,
            ..Layout::default()
        }
        .clamped();
        assert_eq!(wide.dock, DOCK_RANGE.1);
        let narrow = Layout {
            dock: 1.0,
            ..Layout::default()
        }
        .clamped();
        assert_eq!(narrow.dock, DOCK_RANGE.0);
        let broken = Layout {
            dock: f64::NAN,
            ..Layout::default()
        }
        .clamped();
        assert_eq!(broken.dock, DEFAULT_DOCK);
    }

    #[test]
    fn the_file_uses_camel_case_keys() {
        let text = serde_json::to_string(&Layout::default()).unwrap();
        assert!(
            text.contains("\"dock\"")
                && text.contains("\"collapsed\"")
                && text.contains("\"panel\""),
            "{text}"
        );
    }
}
