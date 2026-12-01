use fairy_engine::{search, Rules, Variant};

fn best(fen: &str, depth: u32) -> String {
    let rules = Rules::new(&Variant::classic()).unwrap();
    let pos = rules.parse_fen(fen).unwrap();
    let mv = search::best_move(&rules, &pos, depth).expect("a move exists");
    rules.move_to_string(&mv)
}

#[test]
fn finds_a_back_rank_mate_in_one() {
    assert_eq!(best("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", 2), "a1a8");
}

#[test]
fn takes_a_hanging_queen() {
    assert_eq!(best("4k3/8/8/3q4/8/8/3R4/4K3 w - - 0 1", 2), "d2d5");
}

#[test]
fn avoids_losing_its_queen() {
    // The queen on d4 is attacked by the pawn on e5: it must move away.
    let mv = best("4k3/8/8/4p3/3Q4/8/8/4K3 w - - 0 1", 3);
    assert!(mv.starts_with("d4"), "got {mv}");
}

#[test]
fn no_move_when_the_game_is_over() {
    let rules = Rules::new(&Variant::classic()).unwrap();
    let pos = rules.parse_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
    assert!(search::best_move(&rules, &pos, 2).is_none());
}
