// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Channels: routing, sessions, unseen context and the prompt queue.
//!
//! A message goes to the agent named by `/agent:cmd`, else to the agents it mentions, else to the
//! last agent that spoke.
//!
//! Go reference: `internal/channels`.
