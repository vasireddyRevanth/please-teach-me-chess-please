use chess_core::{Error, GameTree};

#[test]
fn branches_reuse_identical_moves() {
    let mut tree = GameTree::default();
    let root = tree.root();

    let e4 = tree.play_san(root, "e4").unwrap();
    let e4_again = tree.play_san(root, "e4").unwrap();
    let d4 = tree.play_san(root, "d4").unwrap();

    assert_eq!(e4, e4_again);
    assert_ne!(e4, d4);
    assert_eq!(tree.children(root).len(), 2);
    assert_eq!(tree.san(e4), Some("e4"));
    assert_eq!(tree.san(d4), Some("d4"));
}

#[test]
fn rejects_illegal_branch_move() {
    let mut tree = GameTree::default();
    let err = tree.play_san(tree.root(), "e5").unwrap_err();
    assert!(matches!(err, Error::InvalidSan(_)), "got {err:?}");
}

#[test]
fn creates_from_fen_and_continues() {
    let mut tree = GameTree::from_fen("8/8/8/8/8/8/8/K6k w - - 0 1").unwrap();
    let root = tree.root();
    let kb2 = tree.play_san(root, "Kb2").unwrap();

    assert_eq!(tree.san(kb2), Some("Kb2"));
    assert_eq!(tree.fen(root), "8/8/8/8/8/8/8/K6k w - - 0 1");
}

#[test]
fn invalid_fen_is_reported() {
    let err = GameTree::from_fen("not a fen").unwrap_err();
    assert!(matches!(err, Error::InvalidFen(_)), "got {err:?}");
}
