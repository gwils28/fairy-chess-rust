//! Board squares, with files `a..p` and ranks `1..16`.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Largest supported board side.
pub const MAX_SIDE: u8 = 16;

/// A square, 0-based: `file` 0 is `a`, `rank` 0 is `1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Square {
    pub file: u8,
    pub rank: u8,
}

impl Square {
    pub const fn new(file: u8, rank: u8) -> Self {
        Self { file, rank }
    }

    /// The square shifted by `(dx, dy)`, if it stays on a `width x height` board.
    pub fn offset(self, dx: i8, dy: i8, width: u8, height: u8) -> Option<Square> {
        let file = self.file as i16 + dx as i16;
        let rank = self.rank as i16 + dy as i16;
        ((0..width as i16).contains(&file) && (0..height as i16).contains(&rank))
            .then(|| Square::new(file as u8, rank as u8))
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", (b'a' + self.file) as char, self.rank + 1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid square: {0:?}")]
pub struct SquareError(pub String);

impl FromStr for Square {
    type Err = SquareError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || SquareError(s.to_string());
        let mut chars = s.chars();
        let file = chars.next().ok_or_else(err)?;
        if !file.is_ascii_lowercase() || file as u8 - b'a' >= MAX_SIDE {
            return Err(err());
        }
        let digits = chars.as_str();
        if digits.is_empty() || digits.len() > 2 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err(err());
        }
        let rank: u8 = digits.parse().map_err(|_| err())?;
        if rank == 0 || rank > MAX_SIDE || digits.starts_with('0') {
            return Err(err());
        }
        Ok(Square::new(file as u8 - b'a', rank - 1))
    }
}
