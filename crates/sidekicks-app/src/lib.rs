// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The services between the interface and the domain.
//!
//! The interface calls these services and never a domain crate directly; they turn domain errors
//! into messages for people. No zgui here: the services are tested without a window.
//!
//! Go reference: `internal/app`.
