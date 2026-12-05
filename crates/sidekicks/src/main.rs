// Copyright (c) 2026 Philippe Charrière — MIT License, see LICENSE

//! Sidekicks: a desktop application to talk with AI agents in channels.
//!
//! The binary reads the flags, owns the tokio runtime (ADR 0006) and opens the zgui window
//! (ADR 0002). It holds no logic: everything it does is a call into `sidekicks-app` and
//! `sidekicks-ui`.

fn main() {}
