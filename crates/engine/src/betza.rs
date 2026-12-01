//! Parser for the Betza notation of fairy piece moves.
//!
//! Supported: atoms `W F D N A H C Z G`, shortcuts `K R B Q`, riders (doubled
//! atom or a range digit), and the modifiers `m c e i n p g` plus the
//! directions `f b l r v s`. See `docs/SPEC.md` for the direction semantics.

use serde::{Deserialize, Serialize};

/// How a move interacts with the pieces on its line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Hop {
    /// A normal leap or slide.
    None,
    /// Must jump over exactly one piece (the screen), Xiangqi cannon style.
    Cannon,
    /// Slides to the first piece and lands just beyond it.
    Grasshopper,
}

/// One atom of a piece's move, with its modifiers applied.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveRule {
    /// The atom letter this rule comes from (`W`, `F`, `N`...).
    pub atom: char,
    /// Unit vectors from White's point of view (`dy > 0` is forward).
    pub vectors: Vec<(i8, i8)>,
    /// Maximum number of steps; `0` means unlimited.
    pub range: u8,
    pub can_move: bool,
    pub can_capture: bool,
    pub en_passant: bool,
    /// Only allowed if the piece has not moved yet.
    pub initial: bool,
    /// Blocked by a piece on the intermediate squares.
    pub lame: bool,
    pub hop: Hop,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BetzaError {
    #[error("empty Betza string")]
    Empty,
    #[error("unknown character {0:?} in Betza string")]
    UnknownChar(char),
    #[error("modifiers without an atom at the end of the Betza string")]
    DanglingModifiers,
    #[error("the lame modifier 'n' is not supported for atom {0}")]
    UnsupportedLame(char),
    #[error("range {0} is too large (max 15)")]
    RangeTooLarge(u32),
}

fn base_vector(atom: char) -> Option<(i8, i8)> {
    Some(match atom {
        'W' => (0, 1),
        'F' => (1, 1),
        'D' => (0, 2),
        'N' => (1, 2),
        'A' => (2, 2),
        'H' => (0, 3),
        'C' => (1, 3),
        'Z' => (2, 3),
        'G' => (3, 3),
        _ => return None,
    })
}

/// The (up to 8) symmetric images of a base vector.
fn symmetries((a, b): (i8, i8)) -> Vec<(i8, i8)> {
    let mut out = Vec::with_capacity(8);
    for (x, y) in [(a, b), (b, a)] {
        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let v = (x * sx, y * sy);
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

fn single(dir: char, (dx, dy): (i8, i8)) -> bool {
    match dir {
        'f' => dy > 0,
        'b' => dy < 0,
        'l' => dx < 0,
        'r' => dx > 0,
        'v' => dy.abs() > dx.abs(),
        's' => dx.abs() > dy.abs(),
        _ => false,
    }
}

/// A direction token: one letter, or a pair read as an intersection.
fn token_matches(token: &[char], v: (i8, i8)) -> bool {
    match token {
        [d] => single(*d, v),
        [a, b] if a == b => single(*a, v) && single(if "fb".contains(*a) { 'v' } else { 's' }, v),
        [a, b] => single(*a, v) && single(*b, v),
        _ => false,
    }
}

fn is_pair(a: char, b: char) -> bool {
    match a {
        'f' | 'b' => b == a || "lrs".contains(b),
        'l' | 'r' => b == a || "vfb".contains(b),
        _ => false,
    }
}

fn direction_tokens(dirs: &[char]) -> Vec<Vec<char>> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < dirs.len() {
        if i + 1 < dirs.len() && is_pair(dirs[i], dirs[i + 1]) {
            tokens.push(vec![dirs[i], dirs[i + 1]]);
            i += 2;
        } else {
            tokens.push(vec![dirs[i]]);
            i += 1;
        }
    }
    tokens
}

/// Parses a Betza string into its move rules, one per atom.
pub fn parse(input: &str) -> Result<Vec<MoveRule>, BetzaError> {
    if input.is_empty() {
        return Err(BetzaError::Empty);
    }
    let chars: Vec<char> = input.chars().collect();
    let mut rules = Vec::new();
    let mut mods: Vec<char> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        i += 1;
        if "mceinpgfblrvs".contains(c) {
            mods.push(c);
            continue;
        }
        let (atoms, rider): (Vec<char>, bool) = match c {
            'K' => (vec!['W', 'F'], false),
            'R' => (vec!['W'], true),
            'B' => (vec!['F'], true),
            'Q' => (vec!['W', 'F'], true),
            _ if base_vector(c).is_some() => {
                let doubled = chars.get(i) == Some(&c);
                if doubled {
                    i += 1;
                }
                (vec![c], doubled)
            }
            _ => return Err(BetzaError::UnknownChar(c)),
        };
        let mut range = if rider { 0 } else { 1 };
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i > start {
            let n: u32 = chars[start..i]
                .iter()
                .collect::<String>()
                .parse()
                .unwrap_or(u32::MAX);
            if n > 15 {
                return Err(BetzaError::RangeTooLarge(n));
            }
            range = n as u8;
        }
        for atom in atoms {
            rules.push(build_rule(atom, range, &mods)?);
        }
        mods.clear();
    }
    if !mods.is_empty() {
        return Err(BetzaError::DanglingModifiers);
    }
    Ok(rules)
}

fn build_rule(atom: char, range: u8, mods: &[char]) -> Result<MoveRule, BetzaError> {
    let has = |m: char| mods.contains(&m);
    let lame = has('n');
    if lame && !"WFDAHGN".contains(atom) {
        return Err(BetzaError::UnsupportedLame(atom));
    }
    let dirs: Vec<char> = mods.iter().copied().filter(|m| "fblrvs".contains(*m)).collect();
    let tokens = direction_tokens(&dirs);
    let vectors = symmetries(base_vector(atom).expect("atom checked by caller"))
        .into_iter()
        .filter(|v| tokens.is_empty() || tokens.iter().any(|t| token_matches(t, *v)))
        .collect();
    let explicit_mode = has('m') || has('c') || has('e');
    Ok(MoveRule {
        atom,
        vectors,
        range,
        can_move: !explicit_mode || has('m'),
        can_capture: !explicit_mode || has('c'),
        en_passant: has('e'),
        initial: has('i'),
        lame,
        hop: if has('g') {
            Hop::Grasshopper
        } else if has('p') {
            Hop::Cannon
        } else {
            Hop::None
        },
    })
}
