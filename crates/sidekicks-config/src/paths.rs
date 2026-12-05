// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! How the paths of a configuration are resolved: against the folder of the file, never the
//! current directory, with `~` for the home folder (Go: `resolvePath`, `resolveCommand`).

use std::path::{Component, Path, PathBuf};

/// Resolves the paths written in one configuration file.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Resolver<'a> {
    /// The folder of the configuration file.
    base: &'a Path,
    home: Option<&'a Path>,
}

impl<'a> Resolver<'a> {
    pub(crate) fn new(base: &'a Path, home: Option<&'a Path>) -> Self {
        Self { base, home }
    }

    /// An absolute, lexically clean path: `~` and `~/…` start at the home folder, a relative path
    /// starts at the folder of the file.
    pub(crate) fn path(&self, written: &str) -> PathBuf {
        let expanded = expand_home(written, self.home);
        if expanded.is_absolute() {
            clean(&expanded)
        } else {
            clean(&self.base.join(expanded))
        }
    }

    /// A program: a bare name stays as it is (it is looked up in `PATH` when the agent starts),
    /// anything with a `/` or starting with `~` is a path.
    pub(crate) fn program(&self, written: &str) -> PathBuf {
        if written.contains('/') || written.starts_with('~') {
            self.path(written)
        } else {
            PathBuf::from(written)
        }
    }
}

/// `~` and `~/rest` with the home folder; anything else (and everything without a home) as is.
pub(crate) fn expand_home(written: &str, home: Option<&Path>) -> PathBuf {
    match (home, written.strip_prefix('~')) {
        (Some(home), Some("")) => home.to_path_buf(),
        (Some(home), Some(rest)) if rest.starts_with('/') => home.join(&rest[1..]),
        _ => PathBuf::from(written),
    }
}

/// Removes `.`, and `..` with the name before it, without touching the disk (Go's
/// `filepath.Clean`). A `..` above the root is dropped; one at the start of a relative path stays.
pub(crate) fn clean(path: &Path) -> PathBuf {
    let mut parts: Vec<Component<'_>> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => match parts.last() {
                Some(Component::Normal(_)) => {
                    parts.pop();
                }
                Some(Component::RootDir | Component::Prefix(_)) => {}
                _ => parts.push(component),
            },
            _ => parts.push(component),
        }
    }
    if parts.is_empty() {
        return PathBuf::from(".");
    }
    parts.iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolver() -> Resolver<'static> {
        Resolver::new(Path::new("/home/me/team"), Some(Path::new("/home/me")))
    }

    #[test]
    fn relative_paths_start_at_the_folder_of_the_file() {
        let resolver = resolver();
        assert_eq!(
            resolver.path("../agents/alice"),
            Path::new("/home/me/agents/alice")
        );
        assert_eq!(resolver.path("."), Path::new("/home/me/team"));
        assert_eq!(
            resolver.path("./a/./b/../c"),
            Path::new("/home/me/team/a/c")
        );
    }

    #[test]
    fn absolute_paths_are_cleaned_only() {
        assert_eq!(resolver().path("/srv//agent/."), Path::new("/srv/agent"));
        assert_eq!(resolver().path("/../srv"), Path::new("/srv"));
    }

    #[test]
    fn the_tilde_is_the_home_folder() {
        let resolver = resolver();
        assert_eq!(resolver.path("~"), Path::new("/home/me"));
        assert_eq!(
            resolver.path("~/agents/bob"),
            Path::new("/home/me/agents/bob")
        );
        // `~bob` is not a home folder: it is a relative name.
        assert_eq!(resolver.path("~bob"), Path::new("/home/me/team/~bob"));
    }

    #[test]
    fn without_a_home_the_tilde_stays_a_name() {
        let resolver = Resolver::new(Path::new("/team"), None);
        assert_eq!(resolver.path("~/x"), Path::new("/team/~/x"));
    }

    #[test]
    fn a_bare_program_is_left_for_the_path_lookup() {
        let resolver = resolver();
        assert_eq!(resolver.program("mm"), Path::new("mm"));
        assert_eq!(
            resolver.program("../scripts/agents.sh"),
            Path::new("/home/me/scripts/agents.sh")
        );
        assert_eq!(resolver.program("~/bin/mm"), Path::new("/home/me/bin/mm"));
        assert_eq!(resolver.program("/usr/bin/env"), Path::new("/usr/bin/env"));
    }

    #[test]
    fn cleaning_keeps_leading_parents_of_a_relative_path() {
        assert_eq!(clean(Path::new("../../a")), Path::new("../../a"));
        assert_eq!(clean(Path::new("a/..")), Path::new("."));
    }
}
