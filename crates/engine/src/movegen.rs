//! Move generation, making moves and check detection.

use crate::betza::{Hop, MoveRule};
use crate::piece::{CastlingRole, Color, Effect, Piece};
use crate::position::{EnPassant, Move, Position};
use crate::rules::Rules;
use crate::square::Square;

const NEIGHBOURS: [(i8, i8); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

/// Squares strictly between `from` and `from + v` that block a lame leap.
fn lame_path(v: (i8, i8)) -> Vec<(i8, i8)> {
    let (dx, dy) = v;
    if dx == 0 || dy == 0 || dx.abs() == dy.abs() {
        let n = dx.abs().max(dy.abs());
        (1..n).map(|i| (dx.signum() * i, dy.signum() * i)).collect()
    } else if dy.abs() > dx.abs() {
        vec![(0, dy.signum())]
    } else {
        vec![(dx.signum(), 0)]
    }
}

impl Rules {
    /// All legal moves for the side to move.
    pub fn legal_moves(&self, pos: &Position) -> Vec<Move> {
        let mut moves = self.pseudo_moves(pos, pos.side);
        self.castling_moves(pos, &mut moves);
        moves.retain(|m| !self.in_check(&self.play(pos, m), pos.side));
        moves
    }

    /// Is a piece of `color` on `sq` next to an enemy freezer?
    pub fn is_frozen(&self, pos: &Position, sq: Square, color: Color) -> bool {
        NEIGHBOURS.iter().any(|&(dx, dy)| {
            pos.offset(sq, dx, dy)
                .and_then(|n| pos.piece_at(n))
                .is_some_and(|p| p.color != color && self.def(p).has_effect(Effect::Freezer))
        })
    }

    fn pseudo_moves(&self, pos: &Position, color: Color) -> Vec<Move> {
        let mut out = Vec::new();
        for (sq, piece) in pos.pieces() {
            if piece.color == color && !self.is_frozen(pos, sq, color) {
                self.piece_moves(pos, sq, piece, &mut out);
            }
        }
        out
    }

    fn piece_moves(&self, pos: &Position, from: Square, piece: Piece, out: &mut Vec<Move>) {
        for rule in &self.moves[piece.kind as usize] {
            if rule.initial && piece.moved {
                continue;
            }
            for &(vx, vy) in &rule.vectors {
                let v = match piece.color {
                    Color::White => (vx, vy),
                    Color::Black => (-vx, -vy),
                };
                match rule.hop {
                    Hop::None => self.slide(pos, from, piece, rule, v, out),
                    Hop::Cannon => self.cannon(pos, from, piece, rule, v, out),
                    Hop::Grasshopper => self.grasshopper(pos, from, piece, rule, v, out),
                }
            }
        }
    }

    fn slide(
        &self,
        pos: &Position,
        from: Square,
        piece: Piece,
        rule: &MoveRule,
        v: (i8, i8),
        out: &mut Vec<Move>,
    ) {
        let mut cur = from;
        let mut steps: u8 = 0;
        while let Some(to) = pos.offset(cur, v.0, v.1) {
            if rule.lame
                && lame_path(v)
                    .iter()
                    .any(|&(dx, dy)| pos.offset(cur, dx, dy).and_then(|s| pos.piece_at(s)).is_some())
            {
                return;
            }
            steps += 1;
            match pos.piece_at(to) {
                None => {
                    if rule.can_move {
                        let mut mv = Move::new(from, to, false);
                        mv.double_step =
                            rule.initial && !rule.can_capture && lame_path(v).len() + steps as usize > 1;
                        self.push_with_promotion(piece, mv, out);
                    } else if rule.en_passant {
                        if let Some(ep) = &pos.en_passant {
                            let victim_is_enemy =
                                pos.piece_at(ep.victim).is_some_and(|p| p.color != piece.color);
                            if ep.targets.contains(&to) && victim_is_enemy {
                                let mut mv = Move::new(from, to, true);
                                mv.en_passant = Some(ep.victim);
                                self.push_with_promotion(piece, mv, out);
                            }
                        }
                    }
                }
                Some(other) => {
                    if other.color != piece.color && rule.can_capture {
                        self.push_with_promotion(piece, Move::new(from, to, true), out);
                    }
                    return;
                }
            }
            if rule.range != 0 && steps >= rule.range {
                return;
            }
            cur = to;
        }
    }

    fn cannon(
        &self,
        pos: &Position,
        from: Square,
        piece: Piece,
        rule: &MoveRule,
        v: (i8, i8),
        out: &mut Vec<Move>,
    ) {
        let mut cur = from;
        let mut steps: u8 = 0;
        let mut screen = false;
        while let Some(to) = pos.offset(cur, v.0, v.1) {
            steps += 1;
            match (screen, pos.piece_at(to)) {
                (false, Some(_)) => screen = true,
                (false, None) => {}
                (true, None) => {
                    if rule.can_move {
                        self.push_with_promotion(piece, Move::new(from, to, false), out);
                    }
                }
                (true, Some(other)) => {
                    if other.color != piece.color && rule.can_capture {
                        self.push_with_promotion(piece, Move::new(from, to, true), out);
                    }
                    return;
                }
            }
            if rule.range != 0 && steps >= rule.range {
                return;
            }
            cur = to;
        }
    }

    fn grasshopper(
        &self,
        pos: &Position,
        from: Square,
        piece: Piece,
        rule: &MoveRule,
        v: (i8, i8),
        out: &mut Vec<Move>,
    ) {
        let mut cur = from;
        let mut steps: u8 = 0;
        while let Some(next) = pos.offset(cur, v.0, v.1) {
            steps += 1;
            if pos.piece_at(next).is_some() {
                let Some(to) = pos.offset(next, v.0, v.1) else {
                    return;
                };
                match pos.piece_at(to) {
                    None if rule.can_move => self.push_with_promotion(piece, Move::new(from, to, false), out),
                    Some(o) if o.color != piece.color && rule.can_capture => {
                        self.push_with_promotion(piece, Move::new(from, to, true), out)
                    }
                    _ => {}
                }
                return;
            }
            if rule.range != 0 && steps >= rule.range {
                return;
            }
            cur = next;
        }
    }

    fn push_with_promotion(&self, piece: Piece, mv: Move, out: &mut Vec<Move>) {
        let last_rank = match piece.color {
            Color::White => self.height - 1,
            Color::Black => 0,
        };
        if self.def(piece).promotes && mv.to.rank == last_rank && !self.promotion.is_empty() {
            for &kind in &self.promotion {
                out.push(Move {
                    promotion: Some(kind),
                    ..mv.clone()
                });
            }
        } else {
            out.push(mv);
        }
    }

    /// Castling: the royal piece goes to file `c` or to the second-to-last
    /// file, the partner lands on the adjacent inner square.
    fn castling_moves(&self, pos: &Position, out: &mut Vec<Move>) {
        let color = pos.side;
        let Some((king_sq, king)) = pos
            .pieces()
            .find(|(_, p)| p.color == color && self.def(*p).castling == CastlingRole::King)
        else {
            return;
        };
        if king.moved || self.is_frozen(pos, king_sq, color) || self.in_check(pos, color) {
            return;
        }
        let partners: Vec<Square> = pos
            .pieces()
            .filter(|(s, p)| {
                p.color == color
                    && !p.moved
                    && s.rank == king_sq.rank
                    && self.def(*p).castling == CastlingRole::Partner
            })
            .map(|(s, _)| s)
            .collect();
        for partner in partners {
            let (king_file, partner_file) = if partner.file > king_sq.file {
                (self.width - 2, self.width - 3)
            } else {
                (2, 3)
            };
            let king_to = Square::new(king_file, king_sq.rank);
            let partner_to = Square::new(partner_file, king_sq.rank);
            let files = [king_sq.file, partner.file, king_file, partner_file];
            let (lo, hi) = (*files.iter().min().unwrap(), *files.iter().max().unwrap());
            let clear = (lo..=hi).all(|f| {
                let s = Square::new(f, king_sq.rank);
                s == king_sq || s == partner || pos.piece_at(s).is_none()
            });
            if !clear {
                continue;
            }
            let (a, b) = (king_sq.file.min(king_file), king_sq.file.max(king_file));
            let path_safe = (a..=b).filter(|&f| f != king_sq.file).all(|f| {
                let mut probe = pos.clone();
                probe.set(king_sq, None);
                probe.set(Square::new(f, king_sq.rank), Some(king));
                !self.in_check(&probe, color)
            });
            if path_safe {
                let mut mv = Move::new(king_sq, king_to, false);
                mv.castling = Some((partner, partner_to));
                out.push(mv);
            }
        }
    }

    /// The position after `mv`, which must come from `legal_moves`.
    pub fn play(&self, pos: &Position, mv: &Move) -> Position {
        let mut next = pos.clone();
        let mover = pos
            .piece_at(mv.from)
            .expect("no piece on the move's origin square");
        let def = self.def(mover);
        next.en_passant = None;
        next.set(mv.from, None);
        if let Some(victim) = mv.en_passant {
            next.set(victim, None);
        }
        let mut landed = Piece { moved: true, ..mover };
        if let Some(kind) = mv.promotion {
            landed.kind = kind;
        }
        if let Some((partner_from, partner_to)) = mv.castling {
            let partner = pos.piece_at(partner_from).expect("castling partner missing");
            next.set(partner_from, None);
            next.set(
                partner_to,
                Some(Piece {
                    moved: true,
                    ..partner
                }),
            );
        }
        next.set(mv.to, Some(landed));

        if mv.capture && def.has_effect(Effect::Explosive) {
            next.set(mv.to, None);
            for (dx, dy) in NEIGHBOURS {
                if let Some(s) = next.offset(mv.to, dx, dy) {
                    if next.piece_at(s).is_some_and(|p| !self.def(p).royal) {
                        next.set(s, None);
                    }
                }
            }
        }

        if mv.double_step {
            let (dx, dy) = (
                (mv.to.file as i8 - mv.from.file as i8),
                (mv.to.rank as i8 - mv.from.rank as i8),
            );
            let targets: Vec<Square> = lame_path((dx, dy))
                .into_iter()
                .filter_map(|(x, y)| next.offset(mv.from, x, y))
                .collect();
            if !targets.is_empty() {
                next.en_passant = Some(EnPassant {
                    targets,
                    victim: mv.to,
                });
            }
        }

        next.halfmove = if mv.capture || def.promotes {
            0
        } else {
            pos.halfmove + 1
        };
        if pos.side == Color::Black {
            next.fullmove += 1;
        }
        next.side = pos.side.opposite();
        next
    }

    /// Is a royal piece of `color` attacked?
    pub fn in_check(&self, pos: &Position, color: Color) -> bool {
        let royals: Vec<Square> = pos
            .pieces()
            .filter(|(_, p)| p.color == color && self.def(*p).royal)
            .map(|(s, _)| s)
            .collect();
        if royals.is_empty() {
            return false;
        }
        self.pseudo_moves(pos, color.opposite())
            .iter()
            .any(|m| m.capture && m.en_passant.is_none() && royals.contains(&m.to))
    }
}
