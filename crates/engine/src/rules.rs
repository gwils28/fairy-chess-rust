//! `Rules`: a validated variant, and everything that needs it (FEN, moves, status).

use crate::betza::{self, BetzaError, MoveRule};
use crate::piece::{CastlingRole, Color, Piece, PieceDef};
use crate::position::{EnPassant, Move, Position};
use crate::square::{Square, MAX_SIDE};
use crate::variant::Variant;
use serde::{Deserialize, Serialize};

/// Smallest supported board side.
pub const MIN_SIDE: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RulesError {
    #[error("board size {0}x{1} is out of range ({MIN_SIDE} to {MAX_SIDE})")]
    BoardSize(u8, u8),
    #[error("invalid piece symbol {0:?}: expected an uppercase ASCII letter")]
    BadSymbol(char),
    #[error("piece symbol {0:?} is used twice")]
    DuplicateSymbol(char),
    #[error("piece {0}: {1}")]
    Betza(String, BetzaError),
    #[error("promotion choice {0:?} is not a piece of the variant")]
    UnknownPromotion(char),
    #[error("invalid FEN: {0}")]
    Fen(String),
    #[error("illegal or unknown move: {0}")]
    IllegalMove(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Status {
    Ongoing,
    Checkmate { winner: Color },
    Stalemate,
}

/// A validated variant with its parsed move rules.
#[derive(Debug, Clone)]
pub struct Rules {
    pub(crate) width: u8,
    pub(crate) height: u8,
    pub(crate) defs: Vec<PieceDef>,
    pub(crate) moves: Vec<Vec<MoveRule>>,
    pub(crate) promotion: Vec<u8>,
    setup: String,
}

impl Rules {
    pub fn new(variant: &Variant) -> Result<Self, RulesError> {
        let (w, h) = (variant.width, variant.height);
        if !(MIN_SIDE..=MAX_SIDE).contains(&w) || !(MIN_SIDE..=MAX_SIDE).contains(&h) {
            return Err(RulesError::BoardSize(w, h));
        }
        let mut moves = Vec::with_capacity(variant.pieces.len());
        for (i, def) in variant.pieces.iter().enumerate() {
            if !def.symbol.is_ascii_uppercase() {
                return Err(RulesError::BadSymbol(def.symbol));
            }
            if variant.pieces[..i].iter().any(|d| d.symbol == def.symbol) {
                return Err(RulesError::DuplicateSymbol(def.symbol));
            }
            moves.push(betza::parse(&def.betza).map_err(|e| RulesError::Betza(def.name.clone(), e))?);
        }
        let promotion = variant
            .promotion
            .iter()
            .map(|c| {
                variant
                    .pieces
                    .iter()
                    .position(|d| d.symbol == c.to_ascii_uppercase())
                    .map(|i| i as u8)
                    .ok_or(RulesError::UnknownPromotion(*c))
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            width: w,
            height: h,
            defs: variant.pieces.clone(),
            moves,
            promotion,
            setup: variant.setup.clone(),
        })
    }

    pub fn width(&self) -> u8 {
        self.width
    }

    pub fn height(&self) -> u8 {
        self.height
    }

    pub fn piece_defs(&self) -> &[PieceDef] {
        &self.defs
    }

    pub fn def(&self, piece: Piece) -> &PieceDef {
        &self.defs[piece.kind as usize]
    }

    pub fn initial_position(&self) -> Result<Position, RulesError> {
        self.parse_fen(&self.setup)
    }

    pub fn symbol(&self, piece: Piece) -> char {
        let s = self.def(piece).symbol;
        match piece.color {
            Color::White => s,
            Color::Black => s.to_ascii_lowercase(),
        }
    }

    // ---------------------------------------------------------------- FEN

    pub fn parse_fen(&self, fen: &str) -> Result<Position, RulesError> {
        let bad = |why: &str| RulesError::Fen(format!("{why} in {fen:?}"));
        let fields: Vec<&str> = fen.split_whitespace().collect();
        if fields.len() < 2 {
            return Err(bad("missing fields"));
        }
        let mut pos = Position::empty(self.width, self.height);
        let rows: Vec<&str> = fields[0].split('/').collect();
        if rows.len() != self.height as usize {
            return Err(bad("wrong number of ranks"));
        }
        for (r, row) in rows.iter().enumerate() {
            let rank = self.height - 1 - r as u8;
            let mut file: u32 = 0;
            let mut digits = String::new();
            let mut chars = row.chars().peekable();
            while let Some(c) = chars.next() {
                if c.is_ascii_digit() {
                    digits.push(c);
                    if chars.peek().is_some_and(|n| n.is_ascii_digit()) {
                        continue;
                    }
                    file += digits.parse::<u32>().map_err(|_| bad("bad number"))?;
                    digits.clear();
                    continue;
                }
                let kind = self
                    .defs
                    .iter()
                    .position(|d| d.symbol == c.to_ascii_uppercase())
                    .ok_or_else(|| bad(&format!("unknown piece {c:?}")))?;
                if file >= self.width as u32 {
                    return Err(bad("rank too long"));
                }
                let color = if c.is_ascii_uppercase() {
                    Color::White
                } else {
                    Color::Black
                };
                pos.set(
                    Square::new(file as u8, rank),
                    Some(Piece {
                        kind: kind as u8,
                        color,
                        moved: false,
                    }),
                );
                file += 1;
            }
            if file != self.width as u32 {
                return Err(bad("rank of the wrong length"));
            }
        }
        pos.side = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err(bad("side to move must be w or b")),
        };
        self.apply_castling_rights(&mut pos, fields.get(2).copied().unwrap_or("-"));
        self.apply_pawn_rights(&mut pos);
        let ep = fields.get(3).copied().unwrap_or("-");
        if ep != "-" {
            let target: Square = ep.parse().map_err(|_| bad("bad en passant square"))?;
            let dy = if pos.side == Color::White { -1 } else { 1 };
            let victim = pos
                .offset(target, 0, dy)
                .ok_or_else(|| bad("bad en passant square"))?;
            pos.en_passant = Some(EnPassant {
                targets: vec![target],
                victim,
            });
        }
        pos.halfmove = fields
            .get(4)
            .map_or(Ok(0), |s| s.parse())
            .map_err(|_| bad("bad halfmove"))?;
        pos.fullmove = fields
            .get(5)
            .map_or(Ok(1), |s| s.parse())
            .map_err(|_| bad("bad fullmove"))?;
        Ok(pos)
    }

    /// Castling rights `KQkq` mark the royal piece and the outermost partner
    /// of each side as unmoved; every other castling piece counts as moved.
    fn apply_castling_rights(&self, pos: &mut Position, rights: &str) {
        let all: Vec<(Square, Piece)> = pos.pieces().collect();
        for color in [Color::White, Color::Black] {
            let (k, q) = match color {
                Color::White => ('K', 'Q'),
                Color::Black => ('k', 'q'),
            };
            let (king_side, queen_side) = (rights.contains(k), rights.contains(q));
            let royal = all
                .iter()
                .find(|(_, p)| p.color == color && self.def(*p).castling == CastlingRole::King)
                .map(|(s, _)| *s);
            let partners: Vec<Square> = all
                .iter()
                .filter(|(s, p)| {
                    p.color == color
                        && self.def(*p).castling == CastlingRole::Partner
                        && royal.is_some_and(|r| r.rank == s.rank)
                })
                .map(|(s, _)| *s)
                .collect();
            let royal_file = royal.map_or(0, |r| r.file);
            let outer_right = partners
                .iter()
                .filter(|s| s.file > royal_file)
                .max_by_key(|s| s.file)
                .copied();
            let outer_left = partners
                .iter()
                .filter(|s| s.file < royal_file)
                .min_by_key(|s| s.file)
                .copied();
            for (sq, piece) in &all {
                if piece.color != color {
                    continue;
                }
                let unmoved = match self.def(*piece).castling {
                    CastlingRole::None => continue,
                    CastlingRole::King => king_side || queen_side,
                    CastlingRole::Partner => {
                        (king_side && Some(*sq) == outer_right) || (queen_side && Some(*sq) == outer_left)
                    }
                };
                pos.set(
                    *sq,
                    Some(Piece {
                        moved: !unmoved,
                        ..*piece
                    }),
                );
            }
        }
    }

    /// A promoting piece is unmoved only on its second rank.
    fn apply_pawn_rights(&self, pos: &mut Position) {
        let all: Vec<(Square, Piece)> = pos.pieces().collect();
        for (sq, piece) in all {
            if self.def(piece).promotes {
                let start = match piece.color {
                    Color::White => 1,
                    Color::Black => self.height - 2,
                };
                pos.set(
                    sq,
                    Some(Piece {
                        moved: sq.rank != start,
                        ..piece
                    }),
                );
            }
        }
    }

    pub fn to_fen(&self, pos: &Position) -> String {
        let mut rows = Vec::with_capacity(self.height as usize);
        for rank in (0..self.height).rev() {
            let mut row = String::new();
            let mut empty = 0;
            for file in 0..self.width {
                match pos.piece_at(Square::new(file, rank)) {
                    None => empty += 1,
                    Some(p) => {
                        if empty > 0 {
                            row.push_str(&empty.to_string());
                            empty = 0;
                        }
                        row.push(self.symbol(p));
                    }
                }
            }
            if empty > 0 {
                row.push_str(&empty.to_string());
            }
            rows.push(row);
        }
        let side = if pos.side == Color::White { "w" } else { "b" };
        let mut rights = String::new();
        for color in [Color::White, Color::Black] {
            let (k, q) = self.castling_rights(pos, color);
            let case = |c: char| {
                if color == Color::White {
                    c
                } else {
                    c.to_ascii_lowercase()
                }
            };
            if k {
                rights.push(case('K'));
            }
            if q {
                rights.push(case('Q'));
            }
        }
        if rights.is_empty() {
            rights.push('-');
        }
        let ep = pos
            .en_passant
            .as_ref()
            .map_or("-".to_string(), |e| e.targets[0].to_string());
        format!(
            "{} {side} {rights} {ep} {} {}",
            rows.join("/"),
            pos.halfmove,
            pos.fullmove
        )
    }

    fn castling_rights(&self, pos: &Position, color: Color) -> (bool, bool) {
        let Some((royal, king)) = pos
            .pieces()
            .find(|(_, p)| p.color == color && self.def(*p).castling == CastlingRole::King)
        else {
            return (false, false);
        };
        if king.moved {
            return (false, false);
        }
        let partners: Vec<(Square, Piece)> = pos
            .pieces()
            .filter(|(s, p)| {
                p.color == color && s.rank == royal.rank && self.def(*p).castling == CastlingRole::Partner
            })
            .collect();
        let right = partners
            .iter()
            .filter(|(s, _)| s.file > royal.file)
            .max_by_key(|(s, _)| s.file);
        let left = partners
            .iter()
            .filter(|(s, _)| s.file < royal.file)
            .min_by_key(|(s, _)| s.file);
        (
            right.is_some_and(|(_, p)| !p.moved),
            left.is_some_and(|(_, p)| !p.moved),
        )
    }

    // ---------------------------------------------------------------- moves API

    pub fn move_to_string(&self, mv: &Move) -> String {
        let promo = mv.promotion.map_or(String::new(), |k| {
            self.defs[k as usize].symbol.to_ascii_lowercase().to_string()
        });
        format!("{}{}{promo}", mv.from, mv.to)
    }

    pub fn parse_move(&self, pos: &Position, text: &str) -> Result<Move, RulesError> {
        self.legal_moves(pos)
            .into_iter()
            .find(|m| self.move_to_string(m) == text)
            .ok_or_else(|| RulesError::IllegalMove(text.to_string()))
    }

    pub fn status(&self, pos: &Position) -> Status {
        if !self.legal_moves(pos).is_empty() {
            Status::Ongoing
        } else if self.in_check(pos, pos.side) {
            Status::Checkmate {
                winner: pos.side.opposite(),
            }
        } else {
            Status::Stalemate
        }
    }

    pub fn perft(&self, pos: &Position, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves(pos);
        if depth == 1 {
            return moves.len() as u64;
        }
        moves
            .iter()
            .map(|m| self.perft(&self.play(pos, m), depth - 1))
            .sum()
    }
}
