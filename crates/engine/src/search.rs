//! A simple computer opponent: alpha-beta search on material.

use crate::position::{Move, Position};
use crate::rules::Rules;

const MATE: i32 = 1_000_000;

/// Material balance from the point of view of the side to move.
pub fn evaluate(rules: &Rules, pos: &Position) -> i32 {
    pos.pieces()
        .map(|(_, p)| {
            let v = rules.def(p).value;
            if p.color == pos.side {
                v
            } else {
                -v
            }
        })
        .sum()
}

fn negamax(rules: &Rules, pos: &Position, depth: u32, ply: i32, mut alpha: i32, beta: i32) -> i32 {
    let mut moves = rules.legal_moves(pos);
    if moves.is_empty() {
        return if rules.in_check(pos, pos.side) {
            -MATE + ply
        } else {
            0
        };
    }
    if depth == 0 {
        return evaluate(rules, pos);
    }
    moves.sort_by_key(|m| !m.capture);
    let mut best = -MATE - 1;
    for mv in &moves {
        let score = -negamax(rules, &rules.play(pos, mv), depth - 1, ply + 1, -beta, -alpha);
        best = best.max(score);
        alpha = alpha.max(score);
        if alpha >= beta {
            break;
        }
    }
    best
}

/// The best move at `depth` plies, or `None` if the game is over.
/// Deterministic: among equal moves the first generated one wins.
pub fn best_move(rules: &Rules, pos: &Position, depth: u32) -> Option<Move> {
    let mut moves = rules.legal_moves(pos);
    moves.sort_by_key(|m| !m.capture);
    let mut best: Option<(i32, Move)> = None;
    let mut alpha = -MATE - 1;
    for mv in moves {
        let score = -negamax(
            rules,
            &rules.play(pos, &mv),
            depth.saturating_sub(1),
            1,
            -MATE - 1,
            -alpha,
        );
        if best.as_ref().is_none_or(|(s, _)| score > *s) {
            alpha = alpha.max(score);
            best = Some((score, mv));
        }
    }
    best.map(|(_, m)| m)
}
