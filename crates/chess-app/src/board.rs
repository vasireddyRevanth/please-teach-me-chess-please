use shakmaty::{Color, File, Move, Piece, Role, Square};

const PIECE_WHITE_KING: &[u8] = include_bytes!("../assets/pieces/wK.svg");
const PIECE_WHITE_QUEEN: &[u8] = include_bytes!("../assets/pieces/wQ.svg");
const PIECE_WHITE_ROOK: &[u8] = include_bytes!("../assets/pieces/wR.svg");
const PIECE_WHITE_BISHOP: &[u8] = include_bytes!("../assets/pieces/wB.svg");
const PIECE_WHITE_KNIGHT: &[u8] = include_bytes!("../assets/pieces/wN.svg");
const PIECE_WHITE_PAWN: &[u8] = include_bytes!("../assets/pieces/wP.svg");
const PIECE_BLACK_KING: &[u8] = include_bytes!("../assets/pieces/bK.svg");
const PIECE_BLACK_QUEEN: &[u8] = include_bytes!("../assets/pieces/bQ.svg");
const PIECE_BLACK_ROOK: &[u8] = include_bytes!("../assets/pieces/bR.svg");
const PIECE_BLACK_BISHOP: &[u8] = include_bytes!("../assets/pieces/bB.svg");
const PIECE_BLACK_KNIGHT: &[u8] = include_bytes!("../assets/pieces/bN.svg");
const PIECE_BLACK_PAWN: &[u8] = include_bytes!("../assets/pieces/bP.svg");

pub(crate) fn piece_svg(piece: Piece) -> &'static [u8] {
    match (piece.color, piece.role) {
        (Color::White, Role::King) => PIECE_WHITE_KING,
        (Color::White, Role::Queen) => PIECE_WHITE_QUEEN,
        (Color::White, Role::Rook) => PIECE_WHITE_ROOK,
        (Color::White, Role::Bishop) => PIECE_WHITE_BISHOP,
        (Color::White, Role::Knight) => PIECE_WHITE_KNIGHT,
        (Color::White, Role::Pawn) => PIECE_WHITE_PAWN,
        (Color::Black, Role::King) => PIECE_BLACK_KING,
        (Color::Black, Role::Queen) => PIECE_BLACK_QUEEN,
        (Color::Black, Role::Rook) => PIECE_BLACK_ROOK,
        (Color::Black, Role::Bishop) => PIECE_BLACK_BISHOP,
        (Color::Black, Role::Knight) => PIECE_BLACK_KNIGHT,
        (Color::Black, Role::Pawn) => PIECE_BLACK_PAWN,
    }
}

/// The square a player clicks to make `mv`.
///
/// For castling, `Move::to()` is the rook square, but the interface must
/// accept the king's destination square (g1/c1 or g8/c8).
pub(crate) fn target_square(mv: Move) -> Square {
    match mv {
        Move::Castle { rook, .. } => {
            let file = if rook.file() == File::H {
                File::G
            } else {
                File::C
            };
            Square::from_coords(file, rook.rank())
        }
        _ => mv.to(),
    }
}
