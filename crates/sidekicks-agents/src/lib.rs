// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Agent processes: lazy start, limit of running agents, idle stop, states and logs.
//!
//! An agent is started with `sbx env exec -i <folder> -- <program>` the first time it is needed,
//! and stopped when idle.
//!
//! Go reference: `internal/agents`.
