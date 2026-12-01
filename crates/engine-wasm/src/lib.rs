//! WebAssembly bindings of the fairy chess engine. All logic lives in
//! `Session` and in `fairy-engine`; this file only converts values.

mod session;

pub use session::{BoardView, CellView, Session};

use fairy_engine::{catalogue, diagram, PieceDef, Variant};
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    // Plain objects rather than Maps, so the UI can read fields directly.
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    value
        .serialize(&serializer)
        .map_err(|e| JsError::new(&e.to_string()))
}

fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, JsError> {
    serde_wasm_bindgen::from_value(value).map_err(|e| JsError::new(&e.to_string()))
}

/// Every piece of the inventory.
#[wasm_bindgen]
pub fn catalogue() -> Result<JsValue, JsError> {
    to_js(&catalogue::all())
}

/// The built-in variants (Classic, Capablanca...).
#[wasm_bindgen(js_name = builtinVariants)]
pub fn builtin_variants() -> Result<JsValue, JsError> {
    to_js(&Variant::builtins())
}

/// Movement diagram of a piece definition, within `radius` squares.
#[wasm_bindgen]
pub fn diagram(piece: JsValue, radius: u8) -> Result<JsValue, JsError> {
    let def: PieceDef = from_js(piece)?;
    let cells = diagram::movement(&def, radius).map_err(|e| JsError::new(&e.to_string()))?;
    to_js(&cells)
}

#[wasm_bindgen]
pub struct Game(Session);

#[wasm_bindgen]
impl Game {
    #[wasm_bindgen(constructor)]
    pub fn new(variant: JsValue) -> Result<Game, JsError> {
        let variant: Variant = from_js(variant)?;
        Session::new(&variant)
            .map(Game)
            .map_err(|e| JsError::new(&e.to_string()))
    }

    pub fn view(&self) -> Result<JsValue, JsError> {
        to_js(&self.0.view())
    }

    #[wasm_bindgen(js_name = legalMoves)]
    pub fn legal_moves(&self) -> Vec<String> {
        self.0.legal_moves()
    }

    pub fn play(&mut self, mv: &str) -> Result<(), JsError> {
        self.0.play(mv).map_err(|e| JsError::new(&e.to_string()))
    }

    pub fn undo(&mut self) -> bool {
        self.0.undo()
    }

    #[wasm_bindgen(js_name = computerMove)]
    pub fn computer_move(&mut self, depth: u32) -> Option<String> {
        self.0.computer_move(depth)
    }
}
