// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The event bus between the domain and the interface.
//!
//! Domain crates publish what happened (an agent changed state, a message chunk arrived, the
//! configuration was reloaded) and the interface subscribes. Events travel on an unbounded
//! channel drained by one UI task per wake (ADR 0006).
//!
//! Go reference: `internal/events`. Depends on no other crate of the workspace.
