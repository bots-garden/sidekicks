// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The history store: channels, members and messages.
//!
//! One `Store` trait backed by redb (ADR 0005). Runtime-agnostic.
//!
//! Go reference: `internal/store`. Depends on no other crate of the workspace.
