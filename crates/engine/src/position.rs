//! A game position and the moves between positions.

use crate::piece::{Color, Piece};
use crate::square::Square;

/// Squares a double step passed over, capturable en passant for one turn.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnPassant {
    pub targets: Vec<Square>,
    pub victim: Square,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Position {
    pub width: u8,
    pub height: u8,
    pub(crate) board: Vec<Option<Piece>>,
    pub side: Color,
    pub en_passant: Option<EnPassant>,
    pub halfmove: u32,
    pub fullmove: u32,
}

impl Position {
    pub(crate) fn empty(width: u8, height: u8) -> Self {
        Self {
            width,
            height,
            board: vec![None; width as usize * height as usize],
            side: Color::White,
            en_passant: None,
            halfmove: 0,
            fullmove: 1,
        }
    }

    fn index(&self, sq: Square) -> usize {
        sq.rank as usize * self.width as usize + sq.file as usize
    }

    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        self.board[self.index(sq)]
    }

    pub(crate) fn set(&mut self, sq: Square, piece: Option<Piece>) {
        let i = self.index(sq);
        self.board[i] = piece;
    }

    /// All occupied squares with their piece.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        let w = self.width as usize;
        self.board
            .iter()
            .enumerate()
            .filter_map(move |(i, p)| p.map(|p| (Square::new((i % w) as u8, (i / w) as u8), p)))
    }

    pub fn offset(&self, sq: Square, dx: i8, dy: i8) -> Option<Square> {
        sq.offset(dx, dy, self.width, self.height)
    }
}

/// A move. Its string form is `from` + `to` (+ lowercase promotion symbol).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    /// Piece kind to promote to.
    pub promotion: Option<u8>,
    /// Partner move `(from, to)` when castling.
    pub castling: Option<(Square, Square)>,
    /// Square of the piece captured en passant.
    pub en_passant: Option<Square>,
    pub capture: bool,
    /// An initial multi-step move that leaves en passant targets.
    pub double_step: bool,
}

impl Move {
    pub(crate) fn new(from: Square, to: Square, capture: bool) -> Self {
        Self {
            from,
            to,
            promotion: None,
            castling: None,
            en_passant: None,
            capture,
            double_step: false,
        }
    }
}
