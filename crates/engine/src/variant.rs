//! A variant: board size, piece set, initial setup and promotion choices.

use crate::catalogue;
use crate::piece::PieceDef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variant {
    pub name: String,
    pub width: u8,
    pub height: u8,
    pub pieces: Vec<PieceDef>,
    /// Initial position in generalised FEN.
    pub setup: String,
    /// Symbols a promoting piece may become.
    pub promotion: Vec<char>,
}

fn pieces(names: &[&str]) -> Vec<PieceDef> {
    names
        .iter()
        .map(|n| catalogue::get(n).unwrap_or_else(|| panic!("{n} is missing from the catalogue")))
        .collect()
}

impl Variant {
    pub fn classic() -> Self {
        Self {
            name: "Classic".into(),
            width: 8,
            height: 8,
            pieces: pieces(&["King", "Queen", "Rook", "Bishop", "Knight", "Pawn"]),
            setup: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".into(),
            promotion: vec!['Q', 'R', 'B', 'N'],
        }
    }

    pub fn capablanca() -> Self {
        Self {
            name: "Capablanca".into(),
            width: 10,
            height: 8,
            pieces: pieces(&[
                "King",
                "Queen",
                "Rook",
                "Bishop",
                "Knight",
                "Pawn",
                "Archbishop",
                "Chancellor",
            ]),
            setup: "rnabqkbcnr/pppppppppp/10/10/10/10/PPPPPPPPPP/RNABQKBCNR w KQkq - 0 1".into(),
            promotion: vec!['Q', 'R', 'B', 'N', 'A', 'C'],
        }
    }

    /// Every built-in variant.
    pub fn builtins() -> Vec<Variant> {
        vec![Self::classic(), Self::capablanca()]
    }
}
