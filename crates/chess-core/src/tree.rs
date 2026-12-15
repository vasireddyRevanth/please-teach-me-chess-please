use shakmaty::fen::Fen;
use shakmaty::san::{San, SanPlus};
use shakmaty::{CastlingMode, Chess, EnPassantMode, Move, Position};

use crate::Error;

/// Identifier of a node in a [`GameTree`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct NodeId(usize);

impl NodeId {
    /// Index into the tree's node storage.
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug)]
struct Node {
    parent: Option<NodeId>,
    ply: u32,
    mv: Option<Move>,
    san: Option<String>,
    position: Chess,
    children: Vec<NodeId>,
}

/// A game tree with one root position and any number of variations.
///
/// Every node stores the position after its move and its complete path to
/// the root through parent links. `children` preserves insertion order, so
/// the first child is the mainline continuation when the tree came from PGN.
#[derive(Clone, Debug)]
pub struct GameTree {
    nodes: Vec<Node>,
    headers: Vec<(String, String)>,
}

impl Default for GameTree {
    fn default() -> Self {
        Self::new(Chess::default())
    }
}

impl GameTree {
    /// Create a tree rooted at `position` with no headers.
    pub fn new(position: Chess) -> Self {
        Self::with_headers(position, Vec::new())
    }

    pub(crate) fn with_headers(position: Chess, headers: Vec<(String, String)>) -> Self {
        let root = Node {
            parent: None,
            ply: 0,
            mv: None,
            san: None,
            position,
            children: Vec::new(),
        };
        Self {
            nodes: vec![root],
            headers,
        }
    }

    /// Create a tree rooted at a FEN position.
    pub fn from_fen(fen: &str) -> Result<Self, Error> {
        let fen = Fen::from_ascii(fen.as_bytes())
            .map_err(|err| Error::InvalidFen(err.to_string()))?;
        let position = fen
            .into_position(CastlingMode::Standard)
            .map_err(|err| Error::InvalidPosition(err.to_string()))?;
        Ok(Self::new(position))
    }

    /// The root node.
    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    /// All headers in PGN order.
    pub fn headers(&self) -> &[(String, String)] {
        &self.headers
    }

    /// Look up a header by its exact PGN name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }

    /// Position at `node`.
    pub fn position(&self, node: NodeId) -> &Chess {
        &self.nodes[node.0].position
    }

    /// SAN of the move that reached `node`, or `None` for the root.
    pub fn san(&self, node: NodeId) -> Option<&str> {
        self.nodes[node.0].san.as_deref()
    }

    /// Number of plies from the root to `node`.
    pub fn ply(&self, node: NodeId) -> u32 {
        self.nodes[node.0].ply
    }

    /// Parent of `node`, or `None` for the root.
    pub fn parent(&self, node: NodeId) -> Option<NodeId> {
        self.nodes[node.0].parent
    }

    /// Child nodes in insertion order.
    pub fn children(&self, node: NodeId) -> &[NodeId] {
        &self.nodes[node.0].children
    }

    /// Number of nodes, including the root.
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Path from the root to `node`, inclusive.
    pub fn path_to(&self, node: NodeId) -> Vec<NodeId> {
        let mut path = Vec::new();
        let mut current = node;
        loop {
            path.push(current);
            match self.nodes[current.0].parent {
                Some(parent) => current = parent,
                None => break,
            }
        }
        path.reverse();
        path
    }

    /// FEN of the position at `node`, using standard en-passant notation.
    pub fn fen(&self, node: NodeId) -> String {
        Fen::from_position(self.position(node), EnPassantMode::Always).to_string()
    }

    /// Play `mv` from `parent`, reusing an existing child for the same move.
    ///
    /// The new node records the move, its SAN and the resulting position.
    /// An illegal move returns [`Error::IllegalMove`].
    pub fn play(&mut self, parent: NodeId, mv: Move) -> Result<NodeId, Error> {
        if let Some(child) = self.nodes[parent.0]
            .children
            .iter()
            .copied()
            .find(|child| self.nodes[child.0].mv.as_ref() == Some(&mv))
        {
            return Ok(child);
        }

        let position = self.nodes[parent.0].position.clone();
        let next = position
            .clone()
            .play(mv.clone())
            .map_err(|err| Error::IllegalMove(err.to_string()))?;
        let san = SanPlus::from_move(position, mv.clone()).to_string();

        Ok(self.push_child(parent, mv, san, next))
    }

    /// Parse `san` and play it from `parent`.
    pub fn play_san(&mut self, parent: NodeId, san: &str) -> Result<NodeId, Error> {
        let parsed: San = san
            .parse()
            .map_err(|err: shakmaty::san::ParseSanError| Error::InvalidSan(err.to_string()))?;
        let mv = {
            let position = self.position(parent);
            parsed
                .to_move(position)
                .map_err(|err| Error::InvalidSan(err.to_string()))?
        };
        self.play(parent, mv)
    }

    fn push_child(
        &mut self,
        parent: NodeId,
        mv: Move,
        san: String,
        position: Chess,
    ) -> NodeId {
        let id = NodeId(self.nodes.len());
        let ply = self.nodes[parent.0].ply + 1;
        self.nodes[parent.0].children.push(id);
        self.nodes.push(Node {
            parent: Some(parent),
            ply,
            mv: Some(mv),
            san: Some(san),
            position,
            children: Vec::new(),
        });
        id
    }
}
