// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The links of the answers: where they lead, and opening a site in the system browser.
//!
//! Go reference: `answerLink` in `frontend/src/lib/preview.ts`, `Browser.OpenURL`.

use std::io;
use std::process::{Command, Stdio};

/// Where a link of an answer leads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// A site (`https:`, `http:`) or an address (`mailto:`): opened in the system browser.
    Site(String),
    /// A file of the agent: a path, relative or absolute, or a `file:` URL. Shown beside the
    /// conversation (#81).
    File(String),
    /// A heading of the same text (`#…`), or a scheme Sidekicks does not open: nothing to do.
    Ignored,
}

impl LinkTarget {
    /// Where `href` leads.
    ///
    /// ```
    /// use sidekicks_app::links::LinkTarget;
    ///
    /// assert_eq!(LinkTarget::of("https://example.com"), LinkTarget::Site("https://example.com".into()));
    /// assert_eq!(LinkTarget::of("notes/plan.md"), LinkTarget::File("notes/plan.md".into()));
    /// assert_eq!(LinkTarget::of("#usage"), LinkTarget::Ignored);
    /// assert_eq!(LinkTarget::of("javascript:alert(1)"), LinkTarget::Ignored);
    /// ```
    #[must_use]
    pub fn of(href: &str) -> Self {
        let target = href.trim();
        let lower = target.to_ascii_lowercase();
        if target.is_empty() || target.starts_with('#') {
            return LinkTarget::Ignored;
        }
        if lower.starts_with("file:") || is_windows_path(target) {
            return LinkTarget::File(target.to_owned());
        }
        if ["https:", "http:", "mailto:"]
            .iter()
            .any(|scheme| lower.starts_with(scheme))
        {
            return LinkTarget::Site(target.to_owned());
        }
        if target.starts_with("//") || has_scheme(target) {
            return LinkTarget::Ignored;
        }
        LinkTarget::File(target.to_owned())
    }
}

/// Whether `target` starts with a URL scheme (`name:`).
fn has_scheme(target: &str) -> bool {
    target.split_once(':').is_some_and(|(scheme, _)| {
        scheme.len() > 1
            && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    })
}

/// Whether `target` is a Windows path (`C:\…`, `C:/…`).
fn is_windows_path(target: &str) -> bool {
    let bytes = target.as_bytes();
    bytes.len() > 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
}

/// Opens `url` in the system browser (`open` on macOS, `xdg-open` elsewhere), without waiting.
///
/// # Errors
///
/// When the opener cannot be started.
pub fn open_in_browser(url: &str) -> io::Result<()> {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    Command::new(opener)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_and_sites_are_told_apart() {
        for file in [
            "file:///tmp/a.md",
            "C:\\notes\\a.md",
            "/abs/a.md",
            "./a.md",
            "a.md",
        ] {
            assert_eq!(
                LinkTarget::of(file),
                LinkTarget::File(file.into()),
                "{file}"
            );
        }
        for site in ["http://a.org", "HTTPS://a.org", "mailto:a@b.org"] {
            assert_eq!(
                LinkTarget::of(site),
                LinkTarget::Site(site.into()),
                "{site}"
            );
        }
        for ignored in [
            "",
            "  ",
            "#top",
            "//a.org/x",
            "ftp://a.org",
            "data:text/html,x",
        ] {
            assert_eq!(LinkTarget::of(ignored), LinkTarget::Ignored, "{ignored}");
        }
    }
}
