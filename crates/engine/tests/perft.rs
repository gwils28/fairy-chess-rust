//! Perft counts: the number of leaf nodes of the legal move tree. Reference
//! values from the Chess Programming Wiki (classic) and Fairy-Stockfish (Capablanca).

use fairy_engine::{Rules, Variant};

fn perft(variant: &Variant, fen: &str, depth: u32) -> u64 {
    let rules = Rules::new(variant).unwrap();
    let pos = rules.parse_fen(fen).unwrap();
    rules.perft(&pos, depth)
}

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";

#[test]
fn start_position() {
    let v = Variant::classic();
    assert_eq!(perft(&v, START, 1), 20);
    assert_eq!(perft(&v, START, 2), 400);
    assert_eq!(perft(&v, START, 3), 8902);
}

#[test]
fn kiwipete_castling_and_pins() {
    let v = Variant::classic();
    assert_eq!(perft(&v, KIWIPETE, 1), 48);
    assert_eq!(perft(&v, KIWIPETE, 2), 2039);
}

#[test]
fn position3_en_passant_and_discovered_checks() {
    let v = Variant::classic();
    assert_eq!(perft(&v, POS3, 1), 14);
    assert_eq!(perft(&v, POS3, 2), 191);
    assert_eq!(perft(&v, POS3, 3), 2812);
}

#[test]
fn position4_promotions() {
    let v = Variant::classic();
    assert_eq!(perft(&v, POS4, 1), 6);
    assert_eq!(perft(&v, POS4, 2), 264);
    assert_eq!(perft(&v, POS4, 3), 9467);
}

#[test]
fn position5() {
    let v = Variant::classic();
    assert_eq!(perft(&v, POS5, 1), 44);
    assert_eq!(perft(&v, POS5, 2), 1486);
}

#[test]
fn capablanca_start() {
    let v = Variant::capablanca();
    let rules = Rules::new(&v).unwrap();
    let pos = rules.initial_position().unwrap();
    assert_eq!(rules.perft(&pos, 1), 28);
    assert_eq!(rules.perft(&pos, 2), 784);
    assert_eq!(rules.perft(&pos, 3), 25228);
}

#[test]
#[ignore = "slow: run with cargo test --release -- --ignored"]
fn deep_perft() {
    let v = Variant::classic();
    assert_eq!(perft(&v, START, 4), 197_281);
    assert_eq!(perft(&v, KIWIPETE, 3), 97_862);
    assert_eq!(perft(&v, POS3, 4), 43_238);
    assert_eq!(perft(&v, POS5, 3), 62_379);
}
