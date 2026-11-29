//! Studytech core: Schema, Ereignisse, Krypto, Speicher, Archiv, ODM.

pub mod archive;
pub mod backup;
pub mod canonical;
pub mod crypto;
pub mod event;
pub mod identity;
pub mod odm;
pub mod pseudonym;
pub mod schema;
pub mod sig;
pub mod store;

use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    Db(rusqlite::Error),
    Crypto(String),
    Validation(Vec<String>),
    NotFound(String),
    Conflict(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Json(e) => write!(f, "json: {e}"),
            Error::Db(e) => write!(f, "db: {e}"),
            Error::Crypto(e) => write!(f, "crypto: {e}"),
            Error::Validation(v) => write!(f, "validation: {}", v.join("; ")),
            Error::NotFound(e) => write!(f, "not found: {e}"),
            Error::Conflict(e) => write!(f, "conflict: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Json(e)
    }
}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
