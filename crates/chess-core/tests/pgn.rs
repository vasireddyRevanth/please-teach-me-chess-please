use chess_core::{Error, GameTree};

#[test]
fn parses_mainline_san_and_fen() {
    let tree = GameTree::from_pgn("1. e4 e5 2. Nf3 *").unwrap();
    let root = tree.root();

    let e4 = tree.children(root)[0];
    assert_eq!(tree.san(e4), Some("e4"));
    assert_eq!(tree.ply(e4), 1);
    assert_eq!(
        tree.fen(e4),
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"
    );

    let e5 = tree.children(e4)[0];
    assert_eq!(tree.san(e5), Some("e5"));
    assert_eq!(tree.ply(e5), 2);

    let nf3 = tree.children(e5)[0];
    assert_eq!(tree.san(nf3), Some("Nf3"));
    assert_eq!(tree.ply(nf3), 3);
    assert_eq!(tree.path_to(nf3), vec![root, e4, e5, nf3]);
    assert_eq!(tree.parent(nf3), Some(e5));
}

#[test]
fn preserves_variations_as_sibling_branches() {
    let tree = GameTree::from_pgn("1. e4 e5 (1... c5 2. Nf3) 2. Bc4 *").unwrap();
    let e4 = tree.children(tree.root())[0];
    let e4_children = tree.children(e4);

    assert_eq!(e4_children.len(), 2);
    assert_eq!(tree.san(e4_children[0]), Some("e5"));
    assert_eq!(tree.san(e4_children[1]), Some("c5"));

    let e5 = e4_children[0];
    let c5 = e4_children[1];
    assert_eq!(tree.san(tree.children(e5)[0]), Some("Bc4"));
    assert_eq!(tree.san(tree.children(c5)[0]), Some("Nf3"));
}

#[test]
fn supports_non_standard_start_positions() {
    let pgn = concat!(
        "[FEN \"8/8/8/8/8/8/8/K6k w - - 0 1\"]\n",
        "[SetUp \"1\"]\n\n",
        "1. Kb2 *"
    );
    let tree = GameTree::from_pgn(pgn).unwrap();

    assert_eq!(tree.fen(tree.root()), "8/8/8/8/8/8/8/K6k w - - 0 1");
    let kb2 = tree.children(tree.root())[0];
    assert_eq!(tree.san(kb2), Some("Kb2"));
}

#[test]
fn keeps_pgn_headers() {
    let pgn = "[White \"Alice\"]\n[Black \"Bob\"]\n\n1. e4 *";
    let tree = GameTree::from_pgn(pgn).unwrap();

    assert_eq!(tree.header("White"), Some("Alice"));
    assert_eq!(tree.header("Black"), Some("Bob"));
    assert_eq!(tree.headers().len(), 2);
}

#[test]
fn rejects_illegal_san() {
    let err = GameTree::from_pgn("1. e5 *").unwrap_err();
    assert!(matches!(err, Error::InvalidSan(_)), "got {err:?}");
}

#[test]
fn errors_on_empty_pgn() {
    let err = GameTree::from_pgn("").unwrap_err();
    assert!(matches!(err, Error::NoGame), "got {err:?}");
}

#[test]
fn parses_bundled_sample_game() {
    let tree = GameTree::from_pgn(include_str!("../../../assets/sample.pgn")).unwrap();
    assert_eq!(tree.header("White"), Some("Paul Morphy"));

    let mut node = tree.root();
    let mut plies = 0;
    while let Some(&child) = tree.children(node).first() {
        node = child;
        plies += 1;
    }

    assert_eq!(plies, 33);
    assert_eq!(tree.san(node), Some("Rd8#"));
}
