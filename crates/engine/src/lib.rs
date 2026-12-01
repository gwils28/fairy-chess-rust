//! Rules engine for chess and fairy chess: Betza moves, piece effects and
//! boards from 5x5 to 16x16.

pub mod betza;
pub mod catalogue;
pub mod diagram;
mod movegen;
mod piece;
mod position;
mod rules;
pub mod search;
mod square;
mod variant;

pub use piece::{CastlingRole, Color, Effect, Piece, PieceDef};
pub use position::{EnPassant, Move, Position};
pub use rules::{Rules, RulesError, Status, MIN_SIDE};
pub use square::{Square, SquareError, MAX_SIDE};
pub use variant::Variant;
