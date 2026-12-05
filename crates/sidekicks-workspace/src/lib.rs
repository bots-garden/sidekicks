// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! An agent's folder and its terminals.
//!
//! The folder is the host folder the agent's sbx sandbox mounts; a terminal runs
//! `sbx env exec -it <folder> -- <shell>` in it.
//!
//! Go reference: `internal/workspace`.
