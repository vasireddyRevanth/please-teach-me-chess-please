use std::sync::{Arc, OnceLock};

use gpui::{Image, ImageFormat};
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

static PIECE_IMAGES: OnceLock<[Arc<Image>; 12]> = OnceLock::new();

/// The `svg()` element paints a monochrome alpha mask and requires a text color.
/// Piece art is multicolored, so it goes through the image pipeline instead.
fn piece_images() -> &'static [Arc<Image>; 12] {
    PIECE_IMAGES.get_or_init(|| {
        [
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_KING.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_QUEEN.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_ROOK.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_BISHOP.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_KNIGHT.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_WHITE_PAWN.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_KING.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_QUEEN.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_ROOK.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_BISHOP.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_KNIGHT.to_vec()),
            Image::from_bytes(ImageFormat::Svg, PIECE_BLACK_PAWN.to_vec()),
        ]
        .map(Arc::new)
    })
}

pub(crate) fn piece_image(piece: Piece) -> Arc<Image> {
    let index = match (piece.color, piece.role) {
        (Color::White, Role::King) => 0,
        (Color::White, Role::Queen) => 1,
        (Color::White, Role::Rook) => 2,
        (Color::White, Role::Bishop) => 3,
        (Color::White, Role::Knight) => 4,
        (Color::White, Role::Pawn) => 5,
        (Color::Black, Role::King) => 6,
        (Color::Black, Role::Queen) => 7,
        (Color::Black, Role::Rook) => 8,
        (Color::Black, Role::Bishop) => 9,
        (Color::Black, Role::Knight) => 10,
        (Color::Black, Role::Pawn) => 11,
    };

    piece_images()[index].clone()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_assets_are_embedded_and_distinct() {
        let white_king = piece_image(Piece {
            color: Color::White,
            role: Role::King,
        });
        let black_king = piece_image(Piece {
            color: Color::Black,
            role: Role::King,
        });

        assert!(!white_king.bytes.is_empty());
        assert_eq!(white_king.bytes, PIECE_WHITE_KING);
        assert_ne!(white_king.id(), black_king.id());
    }
}
