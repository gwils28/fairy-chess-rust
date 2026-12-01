//! Piece definitions (what a piece type can do) and pieces on the board.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    White,
    Black,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

/// Role of a piece in castling.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CastlingRole {
    #[default]
    None,
    /// The royal piece that castles (the king).
    King,
    /// The piece it castles with (the rook).
    Partner,
}

/// Rule-changing behaviours that a notation cannot express.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Effect {
    /// When it captures, it explodes: the capturer and every non-royal piece
    /// on the 8 adjacent squares are removed.
    Explosive,
    /// Enemy pieces on the 8 adjacent squares cannot move nor give check.
    Freezer,
}

/// A piece type: identity, moves in Betza notation and special roles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PieceDef {
    /// Uppercase letter used in FEN and move strings (lowercase for Black).
    pub symbol: char,
    pub name: String,
    pub betza: String,
    /// Material value in centipawns, used by the computer opponent.
    #[serde(default)]
    pub value: i32,
    /// Losing all royal pieces' safety (checkmate) loses the game.
    #[serde(default)]
    pub royal: bool,
    #[serde(default)]
    pub castling: CastlingRole,
    /// Promotes on reaching the last rank (pawn-like).
    #[serde(default)]
    pub promotes: bool,
    #[serde(default)]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub description: String,
}

impl PieceDef {
    pub fn new(symbol: char, name: &str, betza: &str, value: i32) -> Self {
        Self {
            symbol,
            name: name.to_string(),
            betza: betza.to_string(),
            value,
            royal: false,
            castling: CastlingRole::None,
            promotes: false,
            effects: Vec::new(),
            description: String::new(),
        }
    }

    pub fn has_effect(&self, effect: Effect) -> bool {
        self.effects.contains(&effect)
    }
}

/// A piece on the board: an index into the variant's piece list, a colour
/// and whether it has moved (for initial moves and castling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Piece {
    pub kind: u8,
    pub color: Color,
    pub moved: bool,
}
