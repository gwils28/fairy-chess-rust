use fairy_engine::betza::{parse, Hop, MoveRule};
use std::collections::BTreeSet;

fn vectors(rules: &[MoveRule]) -> BTreeSet<(i8, i8)> {
    rules.iter().flat_map(|r| r.vectors.iter().copied()).collect()
}

#[test]
fn wazir_is_four_orthogonal_steps() {
    let rules = parse("W").unwrap();
    assert_eq!(rules.len(), 1);
    assert_eq!(
        vectors(&rules),
        BTreeSet::from([(0, 1), (0, -1), (1, 0), (-1, 0)])
    );
    assert_eq!(rules[0].range, 1);
    assert!(rules[0].can_move && rules[0].can_capture);
}

#[test]
fn knight_has_eight_leaps() {
    assert_eq!(vectors(&parse("N").unwrap()).len(), 8);
}

#[test]
fn shortcuts_expand_to_their_atoms() {
    let rook = parse("R").unwrap();
    assert_eq!(vectors(&rook).len(), 4);
    assert!(rook.iter().all(|r| r.range == 0));
    assert_eq!(vectors(&parse("Q").unwrap()).len(), 8);
    let king = parse("K").unwrap();
    assert_eq!(vectors(&king).len(), 8);
    assert!(king.iter().all(|r| r.range == 1));
}

#[test]
fn doubled_atom_is_a_rider_and_digit_is_a_range() {
    let nightrider = parse("NN").unwrap();
    assert_eq!(nightrider[0].range, 0);
    assert_eq!(parse("W3").unwrap()[0].range, 3);
}

#[test]
fn direction_modifiers_filter_vectors() {
    assert_eq!(vectors(&parse("fW").unwrap()), BTreeSet::from([(0, 1)]));
    assert_eq!(vectors(&parse("vW").unwrap()), BTreeSet::from([(0, 1), (0, -1)]));
    assert_eq!(vectors(&parse("fbW").unwrap()), BTreeSet::from([(0, 1), (0, -1)]));
    assert_eq!(vectors(&parse("sW").unwrap()), BTreeSet::from([(1, 0), (-1, 0)]));
    assert_eq!(vectors(&parse("fF").unwrap()), BTreeSet::from([(1, 1), (-1, 1)]));
    assert_eq!(vectors(&parse("flF").unwrap()), BTreeSet::from([(-1, 1)]));
    assert_eq!(vectors(&parse("fN").unwrap()).len(), 4);
    assert_eq!(vectors(&parse("ffN").unwrap()), BTreeSet::from([(1, 2), (-1, 2)]));
    assert_eq!(vectors(&parse("fsN").unwrap()), BTreeSet::from([(2, 1), (-2, 1)]));
}

#[test]
fn pawn_definition() {
    let rules = parse("fmWfceFifmnD").unwrap();
    assert_eq!(rules.len(), 3);
    let (step, capture, double) = (&rules[0], &rules[1], &rules[2]);
    assert!(step.can_move && !step.can_capture);
    assert!(!capture.can_move && capture.can_capture && capture.en_passant);
    assert!(double.initial && double.lame && double.can_move && !double.can_capture);
    assert_eq!(double.vectors, vec![(0, 2)]);
}

#[test]
fn hoppers() {
    let grasshopper = parse("gQ").unwrap();
    assert!(grasshopper.iter().all(|r| r.hop == Hop::Grasshopper));
    let cannon = parse("mRcpR").unwrap();
    assert_eq!(cannon[0].hop, Hop::None);
    assert!(!cannon[0].can_capture);
    assert_eq!(cannon[1].hop, Hop::Cannon);
    assert!(!cannon[1].can_move);
}

#[test]
fn rejects_bad_notation() {
    for bad in ["", "X", "f", "nC", "W99"] {
        assert!(parse(bad).is_err(), "{bad} should be rejected");
    }
}
