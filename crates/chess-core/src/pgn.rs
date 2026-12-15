use std::ops::ControlFlow;

use pgn_reader::{RawTag, Reader, SanPlus, Skip, Visitor};
use shakmaty::fen::Fen;
use shakmaty::{CastlingMode, Chess};

use crate::tree::{GameTree, NodeId};
use crate::Error;

impl GameTree {
    /// Parse the first game in a PGN string into a move tree.
    ///
    /// Variations are preserved as sibling branches. The first child of each
    /// node is the mainline continuation from the PGN.
    pub fn from_pgn(pgn: &str) -> Result<Self, Error> {
        let mut reader = Reader::new(pgn.as_bytes());
        let mut visitor = PgnVisitor;
        match reader.read_game(&mut visitor) {
            Ok(Some(Ok(tree))) => Ok(tree),
            Ok(Some(Err(err))) => Err(err),
            Ok(None) => Err(Error::NoGame),
            Err(err) => Err(Error::PgnRead(err.to_string())),
        }
    }
}

#[derive(Default)]
struct GameTags {
    headers: Vec<(String, String)>,
    start_position: Option<Chess>,
}

struct PgnState {
    tree: GameTree,
    path: Vec<NodeId>,
    return_paths: Vec<Vec<NodeId>>,
}

struct PgnVisitor;

impl Visitor for PgnVisitor {
    type Tags = GameTags;
    type Movetext = PgnState;
    type Output = Result<GameTree, Error>;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Self::Tags> {
        ControlFlow::Continue(GameTags::default())
    }

    fn tag(
        &mut self,
        tags: &mut Self::Tags,
        name: &[u8],
        value: RawTag<'_>,
    ) -> ControlFlow<Self::Output> {
        let name = String::from_utf8_lossy(name).into_owned();

        if name == "FEN" {
            let fen = match Fen::from_ascii(value.as_bytes()) {
                Ok(fen) => fen,
                Err(err) => return ControlFlow::Break(Err(Error::InvalidFen(err.to_string()))),
            };
            let position = match fen.into_position(CastlingMode::Standard) {
                Ok(position) => position,
                Err(err) => {
                    return ControlFlow::Break(Err(Error::InvalidPosition(err.to_string())))
                }
            };
            tags.start_position = Some(position);
        }

        tags.headers
            .push((name, value.decode_utf8_lossy().into_owned()));
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, tags: Self::Tags) -> ControlFlow<Self::Output, Self::Movetext> {
        let tree = GameTree::with_headers(tags.start_position.unwrap_or_default(), tags.headers);
        let path = vec![tree.root()];
        ControlFlow::Continue(PgnState {
            tree,
            path,
            return_paths: Vec::new(),
        })
    }

    fn san(&mut self, state: &mut Self::Movetext, san_plus: SanPlus) -> ControlFlow<Self::Output> {
        let parent = *state.path.last().expect("PGN path is never empty");
        let mv = match san_plus.san.to_move(state.tree.position(parent)) {
            Ok(mv) => mv,
            Err(err) => return ControlFlow::Break(Err(Error::InvalidSan(err.to_string()))),
        };

        match state.tree.play(parent, mv) {
            Ok(child) => {
                state.path.push(child);
                ControlFlow::Continue(())
            }
            Err(err) => ControlFlow::Break(Err(err)),
        }
    }

    fn begin_variation(&mut self, state: &mut Self::Movetext) -> ControlFlow<Self::Output, Skip> {
        state.return_paths.push(state.path.clone());
        if state.path.len() > 1 {
            state.path.pop();
        }
        ControlFlow::Continue(Skip(false))
    }

    fn end_variation(&mut self, state: &mut Self::Movetext) -> ControlFlow<Self::Output> {
        if let Some(path) = state.return_paths.pop() {
            state.path = path;
        }
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, state: Self::Movetext) -> Self::Output {
        Ok(state.tree)
    }
}
