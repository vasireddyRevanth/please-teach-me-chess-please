use thiserror::Error;

/// Errors from parsing PGN and manipulating the game tree.
#[derive(Clone, Debug, Eq, Error, PartialEq)]
pub enum Error {
    #[error("could not read PGN: {0}")]
    PgnRead(String),

    #[error("no game found in PGN")]
    NoGame,

    #[error("invalid FEN: {0}")]
    InvalidFen(String),

    #[error("invalid position: {0}")]
    InvalidPosition(String),

    #[error("invalid or illegal SAN: {0}")]
    InvalidSan(String),

    #[error("illegal move: {0}")]
    IllegalMove(String),
}
