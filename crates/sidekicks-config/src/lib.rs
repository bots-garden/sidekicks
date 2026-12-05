// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! The configuration: load, validate, save and watch the YAML file.
//!
//! The file format is the one of the Go application, unchanged: a Go-era configuration loads as
//! is, and an agent this port does not run (`runtime.type` `local` or `container`) is kept byte
//! for byte when the file is saved (ADR 0004).
//!
//! Go reference: `internal/config`. Depends on no other crate of the workspace.
