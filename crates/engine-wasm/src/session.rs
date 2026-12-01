//! A game session: rules, position history and views for the UI. Plain Rust,
//! so it is tested natively; `lib.rs` only wraps it for JavaScript.

use fairy_engine::{search, Color, Position, Rules, RulesError, Status, Variant};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CellView {
    pub square: String,
    pub symbol: char,
    pub color: Color,
    pub name: String,
    pub royal: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardView {
    pub width: u8,
    pub height: u8,
    pub side: Color,
    pub check: bool,
    pub status: Status,
    pub fen: String,
    pub last_move: Option<String>,
    pub cells: Vec<CellView>,
}

pub struct Session {
    rules: Rules,
    history: Vec<Position>,
    moves: Vec<String>,
}

impl Session {
    pub fn new(variant: &Variant) -> Result<Self, RulesError> {
        let rules = Rules::new(variant)?;
        let start = rules.initial_position()?;
        Ok(Self {
            rules,
            history: vec![start],
            moves: Vec::new(),
        })
    }

    fn position(&self) -> &Position {
        self.history.last().expect("history is never empty")
    }

    pub fn view(&self) -> BoardView {
        let pos = self.position();
        BoardView {
            width: self.rules.width(),
            height: self.rules.height(),
            side: pos.side,
            check: self.rules.in_check(pos, pos.side),
            status: self.rules.status(pos),
            fen: self.rules.to_fen(pos),
            last_move: self.moves.last().cloned(),
            cells: pos
                .pieces()
                .map(|(sq, p)| CellView {
                    square: sq.to_string(),
                    symbol: self.rules.def(p).symbol,
                    color: p.color,
                    name: self.rules.def(p).name.clone(),
                    royal: self.rules.def(p).royal,
                })
                .collect(),
        }
    }

    pub fn legal_moves(&self) -> Vec<String> {
        let pos = self.position();
        self.rules
            .legal_moves(pos)
            .iter()
            .map(|m| self.rules.move_to_string(m))
            .collect()
    }

    pub fn play(&mut self, text: &str) -> Result<(), RulesError> {
        let pos = self.position();
        let mv = self.rules.parse_move(pos, text)?;
        let next = self.rules.play(pos, &mv);
        self.history.push(next);
        self.moves.push(text.to_string());
        Ok(())
    }

    /// Takes back the last move; `false` if there is none.
    pub fn undo(&mut self) -> bool {
        if self.moves.pop().is_none() {
            return false;
        }
        self.history.pop();
        true
    }

    /// Lets the computer play; returns its move, or `None` if the game is over.
    pub fn computer_move(&mut self, depth: u32) -> Option<String> {
        let mv = search::best_move(&self.rules, self.position(), depth)?;
        let text = self.rules.move_to_string(&mv);
        self.play(&text).expect("search returns legal moves");
        Some(text)
    }
}
