//! Movement diagrams for the piece inventory: where a piece standing in the
//! middle of an empty board could go, seen from White.

use crate::betza::{self, BetzaError, Hop};
use crate::piece::PieceDef;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CellKind {
    /// Move or capture.
    Both,
    /// Move only.
    Move,
    /// Capture only.
    Capture,
    /// First move only.
    Initial,
    /// Reached by hopping over another piece.
    Hop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    pub dx: i8,
    pub dy: i8,
    pub kind: CellKind,
}

fn merge(old: CellKind, new: CellKind) -> CellKind {
    use CellKind::*;
    match (old, new) {
        (a, b) if a == b => a,
        (Both, _) | (_, Both) | (Move, Capture) | (Capture, Move) => Both,
        (Initial | Hop, other) => other,
        (other, Initial | Hop) => other,
        _ => old,
    }
}

/// Offsets within `radius` that the piece reaches, with how it reaches them.
pub fn movement(def: &PieceDef, radius: u8) -> Result<Vec<Cell>, BetzaError> {
    let radius = radius as i16;
    let mut cells: Vec<Cell> = Vec::new();
    for rule in betza::parse(&def.betza)? {
        let kind = if rule.hop != Hop::None {
            CellKind::Hop
        } else if rule.initial {
            CellKind::Initial
        } else {
            match (rule.can_move, rule.can_capture || rule.en_passant) {
                (true, true) => CellKind::Both,
                (true, false) => CellKind::Move,
                _ => CellKind::Capture,
            }
        };
        let max_steps = if rule.range == 0 {
            radius
        } else {
            rule.range as i16
        };
        for &(vx, vy) in &rule.vectors {
            for k in 1..=max_steps {
                let (dx, dy) = (vx as i16 * k, vy as i16 * k);
                if dx.abs() > radius || dy.abs() > radius {
                    break;
                }
                let (dx, dy) = (dx as i8, dy as i8);
                match cells.iter_mut().find(|c| (c.dx, c.dy) == (dx, dy)) {
                    Some(c) => c.kind = merge(c.kind, kind),
                    None => cells.push(Cell { dx, dy, kind }),
                }
            }
        }
    }
    Ok(cells)
}
