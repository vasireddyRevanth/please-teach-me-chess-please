use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use chess_core::{GameTree, NodeId};
use chess_engine::{AnalysisLine, EngineEvent, EngineHandle, Score, SearchRequest};
use gpui::{
    div, img, prelude::*, px, rgb, rgba, App, ClickEvent, Context, Div, FocusHandle, Focusable,
    KeyDownEvent, Render, Stateful, Window,
};
use shakmaty::san::SanPlus;
use shakmaty::uci::UciMove;
use shakmaty::{Color, Position, Role, Square};

use crate::board::{piece_image, target_square};

const BACKGROUND: u32 = 0x11151b;
const PANEL: u32 = 0x1d232c;
const HEADER: u32 = 0x151a21;
const BORDER: u32 = 0x2c3542;
const TEXT: u32 = 0xe7e9ee;
const MUTED: u32 = 0x8e98a8;
const ACCENT: u32 = 0x7aa2f7;
const BUTTON: u32 = 0x2a3340;
const BUTTON_HOVER: u32 = 0x374354;
const BOARD_LIGHT: u32 = 0xf0d9b5;
const BOARD_DARK: u32 = 0xb58863;
const SELECTED: u32 = 0xf2d16b;

#[derive(Default)]
struct AnalysisState {
    request_id: u64,
    depth: u32,
    lines: BTreeMap<usize, AnalysisLine>,
}

pub struct ChessApp {
    tree: GameTree,
    current: NodeId,
    selected: Option<Square>,
    flipped: bool,
    focus_handle: FocusHandle,
    message: String,
    engine: Option<EngineHandle>,
    engine_error: Option<String>,
    analysis: AnalysisState,
}

impl ChessApp {
    pub fn new(cx: &mut Context<Self>, initial_pgn: Option<Result<String, String>>) -> Self {
        let mut message = "Local analysis board".to_string();
        let tree = match initial_pgn {
            Some(Ok(pgn)) => match GameTree::from_pgn(&pgn) {
                Ok(tree) => {
                    message = "PGN loaded.".to_string();
                    tree
                }
                Err(error) => {
                    message = format!("PGN error: {error}");
                    GameTree::default()
                }
            },
            Some(Err(error)) => {
                message = error;
                GameTree::default()
            }
            None => GameTree::default(),
        };
        let current = tree.root();
        let (engine, events, engine_error) = start_engine();

        let mut app = Self {
            tree,
            current,
            selected: None,
            flipped: false,
            focus_handle: cx.focus_handle(),
            message,
            engine,
            engine_error,
            analysis: AnalysisState::default(),
        };

        if let Some(events) = events {
            app.spawn_engine_listener(cx, events);
        }
        app.request_analysis();

        app
    }

    fn spawn_engine_listener(&self, cx: &mut Context<Self>, events: Receiver<EngineEvent>) {
        cx.spawn(async move |this, cx| loop {
            loop {
                match events.try_recv() {
                    Ok(event) => {
                        let _ = this.update(cx, |app, cx| app.on_engine_event(event, cx));
                    }
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => return,
                }
            }

            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
        })
        .detach();
    }

    fn on_engine_event(&mut self, event: EngineEvent, cx: &mut Context<Self>) {
        match event {
            EngineEvent::Info { request_id, line } => {
                if request_id != self.analysis.request_id {
                    return;
                }
                self.analysis.depth = self.analysis.depth.max(line.depth);
                self.analysis.lines.insert(line.multipv, line);
                cx.notify();
            }
            EngineEvent::BestMove { .. } => {}
            EngineEvent::Error(error) => {
                self.engine_error = Some(error);
                cx.notify();
            }
            EngineEvent::Exited => {
                self.engine = None;
                self.engine_error = Some("Engine exited unexpectedly.".to_string());
                cx.notify();
            }
        }
    }

    fn request_analysis(&mut self) {
        self.analysis.lines.clear();
        self.analysis.depth = 0;
        self.analysis.request_id += 1;

        if let Some(engine) = &self.engine {
            let request = SearchRequest {
                id: self.analysis.request_id,
                fen: self.tree.fen(self.current),
                multipv: 3,
            };
            if let Err(error) = engine.analyze(request) {
                self.engine_error = Some(error.to_string());
            }
        }
    }

    fn mainline_nodes(&self) -> Vec<NodeId> {
        let mut nodes = Vec::new();
        let mut current = self.tree.root();
        while let Some(&child) = self.tree.children(current).first() {
            nodes.push(child);
            current = child;
        }
        nodes
    }

    fn branch_label(&self, mainline: &[NodeId]) -> &'static str {
        if self.current == self.tree.root() {
            "Start"
        } else if mainline.contains(&self.current) {
            "Main line"
        } else {
            "Variation"
        }
    }

    fn move_label(&self, node: NodeId) -> String {
        let Some(parent) = self.tree.parent(node) else {
            return self.tree.san(node).unwrap_or("start").to_string();
        };
        let position = self.tree.position(parent);
        let number = position.fullmoves().get();
        let prefix = match position.turn() {
            Color::White => format!("{number}."),
            Color::Black => format!("{number}..."),
        };
        format!("{prefix} {}", self.tree.san(node).unwrap_or("?"))
    }

    fn status_text(&self) -> String {
        let position = self.tree.position(self.current);
        if position.is_checkmate() {
            "Checkmate".to_string()
        } else if position.is_stalemate() {
            "Stalemate".to_string()
        } else if position.is_insufficient_material() {
            "Draw by insufficient material".to_string()
        } else if position.is_check() {
            "Check".to_string()
        } else {
            match position.turn() {
                Color::White => "White to move".to_string(),
                Color::Black => "Black to move".to_string(),
            }
        }
    }

    fn go_to(&mut self, node: NodeId, cx: &mut Context<Self>) {
        self.current = node;
        self.selected = None;
        self.request_analysis();
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "left" => {
                if let Some(parent) = self.tree.parent(self.current) {
                    self.go_to(parent, cx);
                }
            }
            "right" => {
                if let Some(&child) = self.tree.children(self.current).first() {
                    self.go_to(child, cx);
                }
            }
            "home" => self.go_to(self.tree.root(), cx),
            "escape" => {
                self.selected = None;
                cx.notify();
            }
            "f" => {
                self.flipped = !self.flipped;
                cx.notify();
            }
            _ => {}
        }
    }

    fn click_square(&mut self, square: Square, cx: &mut Context<Self>) {
        if let Some(from) = self.selected {
            if from == square {
                self.selected = None;
                cx.notify();
                return;
            }

            let (mv, own_piece) = {
                let position = self.tree.position(self.current);
                let mut found = None;
                for candidate in position.legal_moves() {
                    if candidate.from() == Some(from) && target_square(candidate) == square {
                        if candidate.promotion() == Some(Role::Queen) {
                            found = Some(candidate);
                            break;
                        }
                        if found.is_none() {
                            found = Some(candidate);
                        }
                    }
                }
                let own_piece = position
                    .board()
                    .piece_at(square)
                    .is_some_and(|piece| piece.color == position.turn());
                (found, own_piece)
            };

            if let Some(mv) = mv {
                match self.tree.play(self.current, mv) {
                    Ok(node) => {
                        self.current = node;
                        self.selected = None;
                        self.request_analysis();
                        cx.notify();
                    }
                    Err(error) => {
                        self.message = format!("Move error: {error}");
                        cx.notify();
                    }
                }
            } else if own_piece {
                self.selected = Some(square);
                cx.notify();
            } else {
                self.selected = None;
                cx.notify();
            }
        } else {
            let own_piece = {
                let position = self.tree.position(self.current);
                position
                    .board()
                    .piece_at(square)
                    .is_some_and(|piece| piece.color == position.turn())
            };
            if own_piece {
                self.selected = Some(square);
                cx.notify();
            }
        }
    }

    fn new_game(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.tree = GameTree::default();
        self.current = self.tree.root();
        self.selected = None;
        self.message = "New game.".to_string();
        self.request_analysis();
        cx.notify();
    }

    fn paste_pgn(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        match cx.read_from_clipboard().and_then(|item| item.text()) {
            Some(text) => self.load_pgn(&text),
            None => self.message = "Clipboard has no text.".to_string(),
        }
        cx.notify();
    }

    fn toggle_flip(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.flipped = !self.flipped;
        cx.notify();
    }

    fn load_pgn(&mut self, pgn: &str) {
        match GameTree::from_pgn(pgn) {
            Ok(tree) => {
                self.tree = tree;
                self.current = self.tree.root();
                self.selected = None;
                self.message = "PGN loaded.".to_string();
                self.request_analysis();
            }
            Err(error) => {
                self.message = format!("PGN error: {error}");
            }
        }
    }

    fn toolbar_button(
        id: &'static str,
        label: &'static str,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Stateful<Div> {
        div()
            .id(id)
            .h(px(32.))
            .px_3()
            .flex()
            .items_center()
            .rounded_md()
            .bg(rgb(BUTTON))
            .text_sm()
            .text_color(rgb(TEXT))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(BUTTON_HOVER)))
            .child(label)
            .on_click(on_click)
    }

    fn render_square(
        &self,
        square: Square,
        is_target: bool,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let position = self.tree.position(self.current);
        let piece_here = position.board().piece_at(square);
        let selected = self.selected == Some(square);
        let base = if square.is_light() {
            BOARD_LIGHT
        } else {
            BOARD_DARK
        };

        div()
            .id(("square", square.to_u32()))
            .size(px(80.))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(base))
            .when(selected, |style| style.bg(rgb(SELECTED)))
            .when(is_target && piece_here.is_none(), |style| {
                style.child(
                    div()
                        .absolute()
                        .top(px(31.))
                        .left(px(31.))
                        .size(px(18.))
                        .rounded_full()
                        .bg(rgba(0x1f293766)),
                )
            })
            .when(is_target && piece_here.is_some(), |style| {
                style.border_2().border_color(rgb(0xf6d365))
            })
            .when_some(piece_here.map(piece_image), |style, piece| {
                style.child(img(piece).size(px(64.)))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.click_square(square, cx)))
    }

    fn render_board(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let position = self.tree.position(self.current);
        let targets: Vec<Square> = match self.selected {
            Some(from) => position
                .legal_moves()
                .iter()
                .copied()
                .filter(|mv| mv.from() == Some(from))
                .map(target_square)
                .collect(),
            None => Vec::new(),
        };

        let files: Vec<u32> = if self.flipped {
            (0..8).rev().collect()
        } else {
            (0..8).collect()
        };
        let ranks: Vec<u32> = if self.flipped {
            (0..8).collect()
        } else {
            (0..8).rev().collect()
        };

        let mut board = div()
            .flex_none()
            .w(px(640.))
            .h(px(640.))
            .flex()
            .flex_col()
            .rounded_md()
            .overflow_hidden();

        for rank in ranks {
            let mut row = div().flex().flex_row();
            for &file in &files {
                let square = Square::new(rank * 8 + file);
                row = row.child(self.render_square(square, targets.contains(&square), cx));
            }
            board = board.child(row);
        }

        board
    }

    fn render_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(px(68.))
            .px_4()
            .bg(rgb(HEADER))
            .border_b_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xl().child("Chess Thing"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(self.message.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(Self::toolbar_button(
                        "new-game",
                        "New",
                        cx.listener(Self::new_game),
                    ))
                    .child(Self::toolbar_button(
                        "paste-pgn",
                        "Paste PGN",
                        cx.listener(Self::paste_pgn),
                    ))
                    .child(Self::toolbar_button(
                        "flip-board",
                        "Flip",
                        cx.listener(Self::toggle_flip),
                    )),
            )
    }

    fn render_moves_card(
        &self,
        mainline: &[NodeId],
        branch: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content = if mainline.is_empty() {
            div()
                .text_sm()
                .text_color(rgb(MUTED))
                .child("Paste a PGN or play from the start.")
        } else {
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(mainline.iter().map(|&node| {
                    let selected = self.current == node;
                    div()
                        .id(("mainline", node.index()))
                        .h(px(24.))
                        .px_1()
                        .flex()
                        .items_center()
                        .rounded_md()
                        .text_sm()
                        .cursor_pointer()
                        .when(selected, |style| {
                            style.bg(rgb(ACCENT)).text_color(rgb(0x0f172a))
                        })
                        .when(!selected, |style| {
                            style.hover(|hover| hover.bg(rgb(BUTTON_HOVER)))
                        })
                        .child(self.move_label(node))
                        .on_click(cx.listener(move |this, _, _, cx| this.go_to(node, cx)))
                }))
        };

        div()
            .flex()
            .flex_1()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().child("Moves"))
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(BUTTON))
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(branch),
                    ),
            )
            .child(
                div()
                    .id("moves-scroll")
                    .flex()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(content),
            )
    }

    fn render_next_card(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let children = self.tree.children(self.current);
        let content = if children.is_empty() {
            div()
                .text_sm()
                .text_color(rgb(MUTED))
                .child("No continuation.")
        } else {
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(children.iter().map(|&node| {
                    div()
                        .id(("next", node.index()))
                        .px_3()
                        .py_1()
                        .rounded_md()
                        .bg(rgb(BUTTON))
                        .text_sm()
                        .cursor_pointer()
                        .hover(|style| style.bg(rgb(BUTTON_HOVER)))
                        .child(self.tree.san(node).unwrap_or("?").to_string())
                        .on_click(cx.listener(move |this, _, _, cx| this.go_to(node, cx)))
                }))
        };

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .child(div().text_sm().child("Next moves"))
            .child(content)
    }

    fn render_position_card(&self) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .rounded_md()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().child("Position"))
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(MUTED))
                            .child(self.status_text()),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child(format!("FEN: {}", self.tree.fen(self.current))),
            )
            .child(
                div()
                    .pt_1()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("Left/Right navigate · F flips the board · Esc clears selection"),
            )
    }

    fn white_score(&self, score: Score) -> Score {
        if self.tree.position(self.current).turn() == Color::White {
            score
        } else {
            match score {
                Score::Cp(value) => Score::Cp(-value),
                Score::Mate(value) => Score::Mate(-value),
            }
        }
    }

    fn format_white_score(&self, score: Option<Score>) -> String {
        match score.map(|score| self.white_score(score)) {
            Some(Score::Cp(cp)) => {
                let pawns = cp as f32 / 100.0;
                if cp > 0 {
                    format!("+{pawns:.2}")
                } else {
                    format!("{pawns:.2}")
                }
            }
            Some(Score::Mate(mate)) => {
                if mate > 0 {
                    format!("M{mate}")
                } else {
                    format!("-M{}", mate.abs())
                }
            }
            None => "…".to_string(),
        }
    }

    fn eval_fraction(&self) -> f32 {
        let Some(score) = self
            .analysis
            .lines
            .get(&1)
            .and_then(|line| line.score)
            .map(|score| self.white_score(score))
        else {
            return 0.5;
        };

        match score {
            Score::Cp(cp) => 1.0 / (1.0 + 10_f32.powf(-(cp as f32) / 400.0)),
            Score::Mate(mate) if mate > 0 => 1.0,
            Score::Mate(_) => 0.0,
        }
    }

    fn pv_san(&self, pv: &[String]) -> String {
        let mut position = self.tree.position(self.current).clone();
        let mut san_moves = Vec::new();

        for token in pv.iter().take(6) {
            let Ok(uci) = token.parse::<UciMove>() else {
                break;
            };
            let Ok(mv) = uci.to_move(&position) else {
                break;
            };
            san_moves.push(SanPlus::from_move(position.clone(), mv).to_string());
            match position.clone().play(mv) {
                Ok(next) => position = next,
                Err(_) => break,
            }
        }

        san_moves.join(" ")
    }

    fn render_eval_bar(&self) -> impl IntoElement {
        let white_fraction = self.eval_fraction();
        let white_height = 640. * white_fraction;
        let black_height = 640. - white_height;

        div()
            .flex_none()
            .w(px(18.))
            .h(px(640.))
            .flex()
            .flex_col()
            .rounded_md()
            .overflow_hidden()
            .border_1()
            .border_color(rgb(BORDER))
            .child(div().w_full().h(px(black_height)).bg(rgb(0x1f2937)))
            .child(div().w_full().h(px(white_height)).bg(rgb(0xf3f4f6)))
    }

    fn render_analysis_card(&self) -> impl IntoElement {
        let header_right = if self.engine.is_some() {
            let score = self
                .analysis
                .lines
                .get(&1)
                .map(|line| self.format_white_score(line.score))
                .unwrap_or_else(|| "…".to_string());
            format!("depth {}  {score}", self.analysis.depth)
        } else {
            String::new()
        };

        let mut body = div().flex().flex_col().gap_1();
        if let Some(error) = &self.engine_error {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(rgb(0xf87171))
                    .child(error.clone()),
            );
        } else if self.engine.is_none() {
            body = body.child(
                div()
                    .text_xs()
                    .text_color(rgb(MUTED))
                    .child("No engine configured."),
            );
        } else if self.analysis.lines.is_empty() {
            body = body.child(div().text_xs().text_color(rgb(MUTED)).child("Analyzing..."));
        } else {
            for (multipv, line) in self.analysis.lines.iter().take(3) {
                body = body.child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .items_center()
                        .child(
                            div()
                                .w(px(18.))
                                .text_xs()
                                .text_color(rgb(MUTED))
                                .child(format!("{multipv}.")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_xs()
                                .text_color(rgb(TEXT))
                                .child(format!(
                                    "{}  {}",
                                    self.format_white_score(line.score),
                                    self.pv_san(&line.pv)
                                )),
                        ),
                );
            }
        }

        div()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_md()
            .bg(rgb(PANEL))
            .border_1()
            .border_color(rgb(BORDER))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(div().text_sm().child("Analysis"))
                    .child(div().text_xs().text_color(rgb(MUTED)).child(header_right)),
            )
            .child(body)
    }

    fn render_body(
        &self,
        mainline: &[NodeId],
        branch: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .flex()
            .flex_1()
            .flex_row()
            .gap_4()
            .p_4()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_row()
                    .gap_2()
                    .child(self.render_eval_bar())
                    .child(self.render_board(cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .flex_col()
                    .gap_3()
                    .child(self.render_moves_card(mainline, branch, cx))
                    .child(self.render_analysis_card())
                    .child(self.render_next_card(cx))
                    .child(self.render_position_card()),
            )
    }
}

fn find_engine() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("CHESS_ENGINE") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }

    let local = PathBuf::from("engines/stockfish");
    if local.is_file() {
        return Some(local);
    }

    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|directory| directory.join("stockfish"))
        .find(|candidate| candidate.is_file())
}

fn start_engine() -> (
    Option<EngineHandle>,
    Option<Receiver<EngineEvent>>,
    Option<String>,
) {
    let Some(path) = find_engine() else {
        return (
            None,
            None,
            Some(
                "Stockfish not found. Put it at engines/stockfish or set CHESS_ENGINE.".to_string(),
            ),
        );
    };

    match EngineHandle::start(path) {
        Ok((engine, events)) => (Some(engine), Some(events), None),
        Err(error) => (None, None, Some(format!("Engine error: {error}"))),
    }
}

impl Focusable for ChessApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for ChessApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mainline = self.mainline_nodes();
        let branch = self.branch_label(&mainline);

        div()
            .id("app")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::key_down))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(self.render_header(cx))
            .child(self.render_body(&mainline, branch, cx))
    }
}
