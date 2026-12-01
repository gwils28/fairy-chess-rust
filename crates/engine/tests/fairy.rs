use fairy_engine::{catalogue, diagram, Color, Rules, Status, Variant};

/// A 8x8 test variant mixing fairy pieces.
fn zoo() -> Rules {
    let names = [
        "King",
        "Pawn",
        "Rook",
        "Queen",
        "Grasshopper",
        "Cannon",
        "Nightrider",
        "Xiangqi Horse",
        "Bomber",
        "Medusa",
    ];
    let variant = Variant {
        name: "Zoo".into(),
        width: 8,
        height: 8,
        pieces: names.iter().map(|n| catalogue::get(n).unwrap()).collect(),
        setup: "4k3/8/8/8/8/8/8/4K3 w - - 0 1".into(),
        promotion: vec!['Q'],
    };
    Rules::new(&variant).unwrap()
}

/// Destination squares of the legal moves starting on `from`.
fn targets(rules: &Rules, fen: &str, from: &str) -> Vec<String> {
    let pos = rules.parse_fen(fen).unwrap();
    let mut out: Vec<String> = rules
        .legal_moves(&pos)
        .iter()
        .filter(|m| m.from.to_string() == from)
        .map(|m| m.to.to_string())
        .collect();
    out.sort();
    out
}

#[test]
fn grasshopper_lands_just_beyond_the_hurdle() {
    let rules = zoo();
    let moves = targets(&rules, "4k3/8/3p4/8/3H4/8/8/4K3 w - - 0 1", "d4");
    assert_eq!(moves, vec!["d7"], "only the hop over d6 is possible");
}

#[test]
fn cannon_moves_like_a_rook_but_captures_over_a_screen() {
    let rules = zoo();
    let moves = targets(&rules, "4k3/3r4/8/3P4/3O4/8/8/4K3 w - - 0 1", "d4");
    assert!(moves.contains(&"d7".to_string()), "captures over the d5 screen");
    assert!(
        !moves.contains(&"d5".to_string()),
        "cannot capture without a screen"
    );
    assert!(!moves.contains(&"d6".to_string()), "cannot move past the screen");
    assert!(moves.contains(&"a4".to_string()) && moves.contains(&"d1".to_string()));
}

#[test]
fn nightrider_repeats_knight_leaps_until_blocked() {
    let rules = zoo();
    let free = targets(&rules, "4k3/8/8/8/8/8/8/S3K3 w - - 0 1", "a1");
    for sq in ["b3", "c5", "d7", "c2", "e3", "g4"] {
        assert!(free.contains(&sq.to_string()), "{sq} missing from {free:?}");
    }
    let blocked = targets(&rules, "4k3/8/8/8/8/8/2P5/S3K3 w - - 0 1", "a1");
    assert!(!blocked.contains(&"e3".to_string()));
}

#[test]
fn xiangqi_horse_is_blocked_by_a_leg() {
    let rules = zoo();
    let free = targets(&rules, "4k3/8/8/8/3Y4/8/8/4K3 w - - 0 1", "d4");
    assert_eq!(free.len(), 8);
    let blocked = targets(&rules, "4k3/8/8/3P4/3Y4/8/8/4K3 w - - 0 1", "d4");
    assert!(!blocked.contains(&"c6".to_string()) && !blocked.contains(&"e6".to_string()));
    assert_eq!(blocked.len(), 6);
}

#[test]
fn bomber_explodes_on_capture_but_spares_royals() {
    let rules = zoo();
    let pos = rules.parse_fen("8/8/2pk4/3r4/2P5/8/8/3XK3 w - - 0 1").unwrap();
    let pos = rules.play(&pos, &rules.parse_move(&pos, "d1d5").unwrap());
    assert_eq!(rules.to_fen(&pos), "8/8/3k4/8/8/8/8/4K3 b - - 0 1");
}

#[test]
fn medusa_freezes_adjacent_enemies() {
    let rules = zoo();
    let pos = rules.parse_fen("4k3/8/8/8/3q4/3D4/8/4K3 b - - 0 1").unwrap();
    assert!(
        rules.legal_moves(&pos).iter().all(|m| m.from.to_string() != "d4"),
        "the queen is frozen"
    );
    let pos = rules.parse_fen("4k3/8/8/8/8/8/3q4/3DK3 w - - 0 1").unwrap();
    assert!(
        !rules.in_check(&pos, Color::White),
        "a frozen queen gives no check"
    );
    assert_eq!(rules.status(&pos), Status::Ongoing);
}

#[test]
fn catalogue_pieces_all_parse_with_unique_symbols() {
    let all = catalogue::all();
    assert!(all.len() >= 20);
    for (i, p) in all.iter().enumerate() {
        assert!(
            fairy_engine::betza::parse(&p.betza).is_ok(),
            "{} has a bad Betza",
            p.name
        );
        assert!(
            all[..i].iter().all(|q| q.symbol != p.symbol),
            "{} reuses a symbol",
            p.name
        );
        assert!(!p.description.is_empty(), "{} has no description", p.name);
    }
}

#[test]
fn diagram_shows_reachable_offsets() {
    let knight = diagram::movement(&catalogue::get("Knight").unwrap(), 4).unwrap();
    assert_eq!(knight.len(), 8);
    let rook = diagram::movement(&catalogue::get("Rook").unwrap(), 4).unwrap();
    assert_eq!(rook.len(), 16);
    assert!(rook.iter().all(|c| c.kind == diagram::CellKind::Both));
    let pawn = diagram::movement(&catalogue::get("Pawn").unwrap(), 4).unwrap();
    let kind_at = |dx, dy| pawn.iter().find(|c| (c.dx, c.dy) == (dx, dy)).map(|c| c.kind);
    assert_eq!(kind_at(0, 1), Some(diagram::CellKind::Move));
    assert_eq!(kind_at(1, 1), Some(diagram::CellKind::Capture));
    assert_eq!(kind_at(0, 2), Some(diagram::CellKind::Initial));
}

#[test]
fn variants_round_trip_through_json() {
    let v = Variant::capablanca();
    let json = serde_json::to_string(&v).unwrap();
    let back: Variant = serde_json::from_str(&json).unwrap();
    assert_eq!(back, v);
    let custom: Variant = serde_json::from_str(
        r#"{"name":"Mini","width":5,"height":5,"setup":"k4/5/5/5/4K w - - 0 1","promotion":[],
            "pieces":[{"symbol":"K","name":"King","betza":"K","royal":true,"effects":["freezer"]}]}"#,
    )
    .unwrap();
    assert!(Rules::new(&custom).is_ok());
}
