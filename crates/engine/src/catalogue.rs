//! The inventory of known pieces, from classic chess and the fairy chess
//! literature, plus the chimeras of this project.

use crate::piece::{CastlingRole, Effect, PieceDef};

fn describe(mut def: PieceDef, description: &str) -> PieceDef {
    def.description = description.to_string();
    def
}

/// Every piece of the inventory, classic pieces first.
pub fn all() -> Vec<PieceDef> {
    let mut king = PieceDef::new('K', "King", "K", 0);
    king.royal = true;
    king.castling = CastlingRole::King;
    let mut rook = PieceDef::new('R', "Rook", "R", 500);
    rook.castling = CastlingRole::Partner;
    let mut pawn = PieceDef::new('P', "Pawn", "fmWfceFifmnD", 100);
    pawn.promotes = true;
    let mut bomber = PieceDef::new('X', "Bomber", "R", 450);
    bomber.effects = vec![Effect::Explosive];
    let mut medusa = PieceDef::new('D', "Medusa", "K", 400);
    medusa.effects = vec![Effect::Freezer];

    vec![
        describe(king, "Classic. Moves one square in any direction."),
        describe(
            PieceDef::new('Q', "Queen", "Q", 900),
            "Classic. Rook plus bishop.",
        ),
        describe(rook, "Classic. Slides orthogonally."),
        describe(
            PieceDef::new('B', "Bishop", "B", 330),
            "Classic. Slides diagonally.",
        ),
        describe(PieceDef::new('N', "Knight", "N", 320), "Classic. Leaps (1,2)."),
        describe(pawn, "Classic. Steps forward, captures diagonally, promotes."),
        describe(
            PieceDef::new('A', "Archbishop", "BN", 875),
            "Capablanca. Bishop plus knight.",
        ),
        describe(
            PieceDef::new('C', "Chancellor", "RN", 900),
            "Capablanca. Rook plus knight.",
        ),
        describe(
            PieceDef::new('M', "Amazon", "QN", 1200),
            "Queen plus knight, the strongest classic compound.",
        ),
        describe(
            PieceDef::new('L', "Camel", "C", 250),
            "Leaps (1,3), colour-bound.",
        ),
        describe(PieceDef::new('Z', "Zebra", "Z", 250), "Leaps (2,3)."),
        describe(
            PieceDef::new('G', "Giraffe", "D", 150),
            "Dabbaba: leaps two squares orthogonally.",
        ),
        describe(
            PieceDef::new('E', "Elephant", "FA", 300),
            "Shatranj-style: one or two diagonal steps, jumping.",
        ),
        describe(
            PieceDef::new('S', "Nightrider", "NN", 500),
            "Repeats knight leaps in a straight line.",
        ),
        describe(
            PieceDef::new('H', "Grasshopper", "gQ", 250),
            "Hops over the first piece on a queen line and lands right behind it.",
        ),
        describe(
            PieceDef::new('O', "Cannon", "mRcpR", 450),
            "Xiangqi. Moves like a rook, captures by jumping over one screen.",
        ),
        describe(PieceDef::new('W', "Wildebeest", "NC", 550), "Knight plus camel."),
        describe(PieceDef::new('F', "Ferz", "F", 150), "One diagonal step."),
        describe(PieceDef::new('U', "Wazir", "W", 150), "One orthogonal step."),
        describe(PieceDef::new('T', "Mann", "K", 350), "Non-royal king."),
        describe(
            PieceDef::new('Y', "Xiangqi Horse", "nN", 280),
            "Knight that can be blocked on its first orthogonal step.",
        ),
        describe(
            bomber,
            "Chimera. A rook that explodes when it captures, taking every adjacent non-royal piece with it.",
        ),
        describe(
            medusa,
            "Chimera. Steps like a king; adjacent enemy pieces are frozen.",
        ),
    ]
}

/// A catalogue piece by name (case-insensitive).
pub fn get(name: &str) -> Option<PieceDef> {
    all().into_iter().find(|p| p.name.eq_ignore_ascii_case(name))
}
