use fairy_engine::{Status, Variant};
use fairy_engine_wasm::Session;

#[test]
fn new_game_shows_the_initial_board() {
    let s = Session::new(&Variant::classic()).unwrap();
    let view = s.view();
    assert_eq!((view.width, view.height), (8, 8));
    assert_eq!(view.cells.len(), 32);
    let e1 = view.cells.iter().find(|c| c.square == "e1").unwrap();
    assert_eq!((e1.symbol, e1.name.as_str(), e1.royal), ('K', "King", true));
    assert!(!view.cells.iter().find(|c| c.square == "d1").unwrap().royal);
    assert_eq!(view.status, Status::Ongoing);
    assert_eq!(s.legal_moves().len(), 20);
}

#[test]
fn play_and_undo() {
    let mut s = Session::new(&Variant::classic()).unwrap();
    s.play("e2e4").unwrap();
    assert_eq!(s.view().last_move.as_deref(), Some("e2e4"));
    assert!(s.play("e2e4").is_err(), "the pawn is no longer there");
    assert!(s.undo());
    assert_eq!(s.view().fen, Variant::classic().setup);
    assert!(!s.undo(), "nothing left to undo");
}

#[test]
fn computer_plays_a_legal_move() {
    let mut s = Session::new(&Variant::capablanca()).unwrap();
    let mv = s.computer_move(2).unwrap();
    assert_eq!(s.view().last_move, Some(mv));
    assert_eq!(s.view().side, fairy_engine::Color::Black);
}

#[test]
fn view_reports_check() {
    let mut s = Session::new(&Variant::classic()).unwrap();
    for m in ["e2e4", "f7f6", "d1h5"] {
        s.play(m).unwrap();
    }
    assert!(s.view().check);
}
