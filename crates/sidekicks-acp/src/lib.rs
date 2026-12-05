// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The Agent Client Protocol client over stdio.
//!
//! Wraps the `agent-client-protocol` crate (ADR 0003); its types never leave this crate. It is
//! runtime-agnostic: it needs no tokio (ADR 0006).
//!
//! Go reference: `internal/acp`. Depends on no other crate of the workspace.
