use fairy_engine::Square;

#[test]
fn parses_and_formats_small_squares() {
    let sq: Square = "e4".parse().unwrap();
    assert_eq!((sq.file, sq.rank), (4, 3));
    assert_eq!(sq.to_string(), "e4");
}

#[test]
fn handles_two_digit_ranks_and_wide_files() {
    let sq: Square = "p16".parse().unwrap();
    assert_eq!((sq.file, sq.rank), (15, 15));
    assert_eq!(Square::new(9, 9).to_string(), "j10");
}

#[test]
fn rejects_invalid_squares() {
    for bad in ["", "e", "e0", "q1", "a17", "4e", "a1x"] {
        assert!(bad.parse::<Square>().is_err(), "{bad} should be rejected");
    }
}
