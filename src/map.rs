//! The one mapping from the zone words of `ckg` and of `cot` to a [`Zone`].
//!
//! The two vocabularies share words with different meanings (`personal`), so there is one
//! function per source. Anything but `Ok` means: no job starts.

use std::fmt;

use crate::zone::Zone;

/// Why a word of `ckg` or `cot` yields no zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZoneRefusal {
    /// A known word whose content no job may carry.
    Never(String),
    /// A word that is empty or not in the table. It is never guessed.
    Unknown(String),
}

impl fmt::Display for ZoneRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZoneRefusal::Never(word) => write!(f, "no job may carry the zone {word:?}"),
            ZoneRefusal::Unknown(word) => write!(f, "unknown zone word: {word:?}"),
        }
    }
}

impl std::error::Error for ZoneRefusal {}

/// The zone for a zone word of `ckg`. `public` stands for public repository content;
/// `restricted` is `ckg`'s other spelling of `private-owner`.
pub fn zone_of_ckg(word: &str) -> Result<Zone, ZoneRefusal> {
    match word {
        "public" => Ok(Zone::Public),
        "agents-trusted" => Ok(Zone::Private),
        "private-owner" | "restricted" => Ok(Zone::Confidential),
        "never-index" | "personal" => Err(ZoneRefusal::Never(word.to_owned())),
        _ => Err(ZoneRefusal::Unknown(word.to_owned())),
    }
}

/// The zone for a sensitivity word of `cot`'s journal.
pub fn zone_of_cot(word: &str) -> Result<Zone, ZoneRefusal> {
    match word {
        "public" => Ok(Zone::Public),
        "internal" => Ok(Zone::Private),
        "personal" => Ok(Zone::Confidential),
        "secret" => Err(ZoneRefusal::Never(word.to_owned())),
        _ => Err(ZoneRefusal::Unknown(word.to_owned())),
    }
}
