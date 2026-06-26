// Copyright 2025–2026 Fernando Borretti
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! hashcards library surface.
//!
//! This crate exposes the pieces a downstream binary needs to run the drill
//! server against a custom storage backend: the [`Storage`] trait, the
//! [`Collection`] loader, the domain types the trait uses, and the composable
//! [`run_drill`] entrypoint. The default backend is [`SqliteStorage`]; the fork
//! binary uses it with an identity router customizer.

mod cli;
mod cmd;
mod collection;
mod db;
mod error;
mod fsrs;
#[cfg(test)]
mod helper;
mod markdown;
mod media;
mod parser;
mod rng;
mod types;
mod utils;

// Storage trait + default SQLite backend and its row types.
pub use db::{ReviewRecord, ReviewRow, SessionRow, SqliteStorage, Storage};

// Collection loader (default + caller-supplied storage) and the SQLite helper.
pub use collection::{Collection, sqlite_storage_for};

// Domain types used across the public surface.
pub use types::card_hash::CardHash;
pub use types::date::Date;
pub use types::performance::{Performance, ReviewedPerformance};
pub use types::timestamp::Timestamp;

// FSRS grade + numeric aliases.
pub use fsrs::{Difficulty, Grade, Interval, Stability};

// Error handling, reused by downstream crates.
pub use error::{ErrorReport, Fallible, fail};

// Composable drill entrypoint.
pub use cmd::drill::server::{AnswerControls, DrillConfig, run_drill};

// Thin re-export so the binary can stay a single `main` that defers to the lib.
pub use cli::entrypoint;
