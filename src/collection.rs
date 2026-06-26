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

use std::env::current_dir;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::time::Instant;

use crate::db::SqliteStorage;
use crate::db::Storage;
use crate::error::ErrorReport;
use crate::error::Fallible;
use crate::error::fail;
use crate::media::validate::validate_media_files;
use crate::parser::parse_deck;
use crate::types::card::Card;

pub struct Collection {
    pub directory: PathBuf,
    pub db: Box<dyn Storage>,
    pub cards: Vec<Card>,
    pub macros: Vec<(String, String)>,
}

/// Resolve a collection directory: default to the current directory, require it
/// to exist, and canonicalize it.
pub(crate) fn resolve_directory(directory: Option<String>) -> Fallible<PathBuf> {
    let directory: PathBuf = match directory {
        Some(dir) => PathBuf::from(dir),
        None => current_dir()?,
    };
    if directory.exists() {
        Ok(directory.canonicalize()?)
    } else {
        fail("directory does not exist.")
    }
}

/// Open the default SQLite storage for a collection directory, at
/// `<directory>/hashcards.db`. This is the fork bin's default backend.
pub fn sqlite_storage_for(directory: Option<String>) -> Fallible<Box<dyn Storage>> {
    let directory = resolve_directory(directory)?;
    let db_path: PathBuf = directory.join("hashcards.db");
    let db_path: &str = db_path
        .to_str()
        .ok_or_else(|| ErrorReport::new("invalid path"))?;
    Ok(Box::new(SqliteStorage::new(db_path)?))
}

impl Collection {
    /// Build a collection using the default SQLite storage at
    /// `<directory>/hashcards.db`.
    pub fn new(directory: Option<String>) -> Fallible<Self> {
        let storage = sqlite_storage_for(directory.clone())?;
        Self::with_storage(directory, storage)
    }

    /// Build a collection using a caller-supplied storage backend. Performs the
    /// same directory resolution, macro loading, deck parsing, and media
    /// validation as [`Collection::new`], but does not construct any storage.
    pub fn with_storage(directory: Option<String>, db: Box<dyn Storage>) -> Fallible<Self> {
        let directory: PathBuf = resolve_directory(directory)?;

        let macros: Vec<(String, String)> = {
            let mut macros = Vec::new();
            let macros_path = directory.join("macros.tex");
            if macros_path.exists() {
                let content = read_to_string(macros_path)?;
                for line in content.lines() {
                    // Skip lines starting with '%'.
                    if !line.trim_start().starts_with('%') {
                        let split = line.split_once(' ');
                        match split {
                            Some((name, definition)) => {
                                macros.push((name.to_string(), definition.to_string()));
                            }
                            None => {}
                        }
                    }
                }
            }
            macros
        };

        let cards: Vec<Card> = {
            log::debug!("Loading deck...");
            let start = Instant::now();
            let cards = parse_deck(&directory)?;
            let end = Instant::now();
            let duration = end.duration_since(start).as_millis();
            log::debug!("Deck loaded in {duration}ms.");
            cards
        };

        // Validate media files
        validate_media_files(&cards, &directory)?;

        Ok(Self {
            directory,
            db,
            cards,
            macros,
        })
    }
}
