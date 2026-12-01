use fairy_engine::{Color, Rules, Status, Variant};

fn classic() -> Rules {
    Rules::new(&Variant::classic()).unwrap()
}

fn play_all(rules: &Rules, fen: &str, moves: &[&str]) -> fairy_engine::Position {
    let mut pos = rules.parse_fen(fen).unwrap();
    for m in moves {
        let mv = rules.parse_move(&pos, m).unwrap_or_else(|e| panic!("{m}: {e}"));
        pos = rules.play(&pos, &mv);
    }
    pos
}

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[test]
fn initial_position_matches_the_classic_fen() {
    let rules = classic();
    let pos = rules.initial_position().unwrap();
    assert_eq!(rules.to_fen(&pos), START);
}

#[test]
fn fen_round_trip_keeps_rights_and_en_passant() {
    let rules = classic();
    let pos = play_all(&rules, START, &["e2e4"]);
    assert_eq!(
        rules.to_fen(&pos),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );
    let fen = "r3k2r/8/8/8/8/8/8/R3K2R w Kq - 3 20";
    assert_eq!(rules.to_fen(&rules.parse_fen(fen).unwrap()), fen);
}

#[test]
fn illegal_moves_are_rejected() {
    let rules = classic();
    let pos = rules.initial_position().unwrap();
    assert!(rules.parse_move(&pos, "e2e5").is_err());
    assert!(rules.parse_move(&pos, "e7e5").is_err());
    assert!(rules.parse_move(&pos, "zz").is_err());
}

#[test]
fn fools_mate_is_checkmate() {
    let rules = classic();
    let pos = play_all(&rules, START, &["f2f3", "e7e5", "g2g4", "d8h4"]);
    assert!(rules.in_check(&pos, Color::White));
    assert_eq!(rules.status(&pos), Status::Checkmate { winner: Color::Black });
}

#[test]
fn stalemate_is_detected() {
    let rules = classic();
    let pos = rules.parse_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert_eq!(rules.status(&pos), Status::Stalemate);
}

#[test]
fn castling_moves_rook_and_is_forbidden_through_check() {
    let rules = classic();
    let pos = play_all(&rules, "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", &["e1g1"]);
    assert_eq!(rules.to_fen(&pos), "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1");
    let through_check = rules.parse_fen("r3k2r/8/8/8/8/8/5r2/R3K2R w KQ - 0 1").unwrap();
    assert!(rules.parse_move(&through_check, "e1g1").is_err());
    assert!(rules.parse_move(&through_check, "e1c1").is_ok());
}

#[test]
fn promotion_offers_every_choice() {
    let rules = classic();
    let pos = rules.parse_fen("8/P7/8/8/8/8/8/k6K w - - 0 1").unwrap();
    let promos: Vec<String> = rules
        .legal_moves(&pos)
        .iter()
        .map(|m| rules.move_to_string(m))
        .filter(|m| m.starts_with("a7"))
        .collect();
    assert_eq!(promos.len(), 4);
    let pos = rules.play(&pos, &rules.parse_move(&pos, "a7a8n").unwrap());
    assert_eq!(rules.to_fen(&pos), "N7/8/8/8/8/8/8/k6K b - - 0 1");
}

#[test]
fn en_passant_removes_the_pawn() {
    let rules = classic();
    let pos = play_all(&rules, START, &["e2e4", "a7a6", "e4e5", "d7d5", "e5d6"]);
    assert_eq!(
        rules.to_fen(&pos),
        "rnbqkbnr/1pp1pppp/p2P4/8/8/8/PPPP1PPP/RNBQKBNR b KQkq - 0 3"
    );
}

#[test]
fn bigger_boards_parse_multi_digit_ranks() {
    let mut v = Variant::classic();
    v.width = 12;
    v.height = 12;
    v.setup = "rnbqk6r/pppppppppppp/12/12/12/12/12/12/12/12/PPPPPPPPPPPP/RNBQK6R w KQkq - 0 1".into();
    let rules = Rules::new(&v).unwrap();
    let pos = rules.initial_position().unwrap();
    assert!(rules.parse_move(&pos, "a2a4").is_ok());
    assert!(
        rules.parse_move(&pos, "e1k1").is_ok(),
        "king side castling lands on the second-to-last file"
    );
    let pos = rules.play(&pos, &rules.parse_move(&pos, "l2l4").unwrap());
    assert!(rules.parse_move(&pos, "a11a9").is_ok());
}

#[test]
fn invalid_variants_are_rejected() {
    let mut v = Variant::classic();
    v.width = 20;
    assert!(Rules::new(&v).is_err());
    let mut v = Variant::classic();
    v.pieces[0].betza = "X".into();
    assert!(Rules::new(&v).is_err());
}
