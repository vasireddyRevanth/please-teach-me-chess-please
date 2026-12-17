//! UCI engine process management.
//!
//! A single actor thread owns the engine process and its pipe. Commands and
//! stdout lines are serialized through one mailbox, so a new search can stop
//! the previous search and start the next one without stale lines leaking
//! into the new request.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command as ProcessCommand, Stdio};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use thiserror::Error;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Score {
    Cp(i32),
    Mate(i32),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnalysisLine {
    pub multipv: usize,
    pub depth: u32,
    pub score: Option<Score>,
    pub pv: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SearchRequest {
    pub id: u64,
    pub fen: String,
    pub multipv: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EngineEvent {
    Info {
        request_id: u64,
        line: AnalysisLine,
    },
    BestMove {
        request_id: u64,
        best: String,
        ponder: Option<String>,
    },
    Error(String),
    Exited,
}

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("failed to start engine: {0}")]
    Io(#[from] std::io::Error),
    #[error("engine channel closed")]
    Closed,
}

enum ActorMessage {
    Command(UciCommand),
    Line(String),
    Eof,
}

enum UciCommand {
    Analyze(SearchRequest),
    Stop,
    Shutdown,
}

/// Handle to a running UCI engine actor.
pub struct EngineHandle {
    tx: Sender<ActorMessage>,
}

impl EngineHandle {
    /// Start an engine executable and return its handle and event stream.
    pub fn start(
        executable: impl AsRef<Path>,
    ) -> Result<(Self, Receiver<EngineEvent>), EngineError> {
        let mut child = ProcessCommand::new(executable.as_ref())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| EngineError::Io(std::io::Error::other("engine stdin is unavailable")))?;
        let stdout = child.stdout.take().ok_or_else(|| {
            EngineError::Io(std::io::Error::other("engine stdout is unavailable"))
        })?;

        let (actor_tx, actor_rx) = mpsc::channel();
        let (event_tx, event_rx) = mpsc::channel();

        let reader_tx = actor_tx.clone();
        thread::Builder::new()
            .name("chess-engine-reader".into())
            .spawn(move || {
                let reader = BufReader::new(stdout);
                for line in reader.lines() {
                    match line {
                        Ok(line) => {
                            if reader_tx.send(ActorMessage::Line(line)).is_err() {
                                return;
                            }
                        }
                        Err(error) => {
                            let _ = reader_tx.send(ActorMessage::Line(format!(
                                "info string read error: {error}"
                            )));
                            break;
                        }
                    }
                }
                let _ = reader_tx.send(ActorMessage::Eof);
            })?;

        thread::Builder::new()
            .name("chess-engine-actor".into())
            .spawn(move || run_actor(child, stdin, actor_rx, event_tx))?;

        Ok((Self { tx: actor_tx }, event_rx))
    }

    pub fn analyze(&self, request: SearchRequest) -> Result<(), EngineError> {
        self.send(ActorMessage::Command(UciCommand::Analyze(request)))
    }

    pub fn stop(&self) -> Result<(), EngineError> {
        self.send(ActorMessage::Command(UciCommand::Stop))
    }

    fn send(&self, message: ActorMessage) -> Result<(), EngineError> {
        self.tx.send(message).map_err(|_| EngineError::Closed)
    }
}

impl Drop for EngineHandle {
    fn drop(&mut self) {
        let _ = self.send(ActorMessage::Command(UciCommand::Shutdown));
    }
}

fn run_actor(
    mut child: Child,
    mut stdin: ChildStdin,
    receiver: Receiver<ActorMessage>,
    events: Sender<EngineEvent>,
) {
    let mut searching: Option<SearchRequest> = None;
    let mut pending: Option<SearchRequest> = None;

    if let Err(error) =
        write_line(&mut stdin, "uci").and_then(|_| write_line(&mut stdin, "isready"))
    {
        let _ = events.send(EngineEvent::Error(error.to_string()));
    }

    for message in receiver {
        match message {
            ActorMessage::Command(UciCommand::Analyze(request)) => {
                if searching.is_some() {
                    pending = Some(request);
                    if let Err(error) = write_line(&mut stdin, "stop") {
                        let _ = events.send(EngineEvent::Error(error.to_string()));
                    }
                } else {
                    start_search(&mut stdin, request, &events, &mut searching);
                }
            }
            ActorMessage::Command(UciCommand::Stop) => {
                pending = None;
                if searching.is_some() {
                    if let Err(error) = write_line(&mut stdin, "stop") {
                        let _ = events.send(EngineEvent::Error(error.to_string()));
                    }
                }
            }
            ActorMessage::Command(UciCommand::Shutdown) => break,
            ActorMessage::Line(line) => {
                if let Some((best, ponder)) = parse_bestmove(&line) {
                    if let Some(request) = searching.take() {
                        let _ = events.send(EngineEvent::BestMove {
                            request_id: request.id,
                            best,
                            ponder,
                        });
                    }
                    if let Some(request) = pending.take() {
                        start_search(&mut stdin, request, &events, &mut searching);
                    }
                } else if let Some(request) = &searching {
                    if let Some(line) = parse_analysis_line(&line) {
                        let _ = events.send(EngineEvent::Info {
                            request_id: request.id,
                            line,
                        });
                    }
                }
            }
            ActorMessage::Eof => {
                let _ = events.send(EngineEvent::Exited);
                break;
            }
        }
    }

    let _ = write_line(&mut stdin, "quit");
    let _ = child.kill();
    let _ = child.wait();
}

fn start_search(
    stdin: &mut ChildStdin,
    request: SearchRequest,
    events: &Sender<EngineEvent>,
    searching: &mut Option<SearchRequest>,
) {
    let result = write_line(
        stdin,
        &format!("setoption name MultiPV value {}", request.multipv),
    )
    .and_then(|_| write_line(stdin, &format!("position fen {}", request.fen)))
    .and_then(|_| write_line(stdin, "go infinite"));

    match result {
        Ok(()) => *searching = Some(request),
        Err(error) => {
            let _ = events.send(EngineEvent::Error(error.to_string()));
            *searching = None;
        }
    }
}

fn write_line(stdin: &mut ChildStdin, line: &str) -> std::io::Result<()> {
    writeln!(stdin, "{line}")?;
    stdin.flush()
}

/// Parse one UCI `info` line into a displayable line.
pub fn parse_analysis_line(line: &str) -> Option<AnalysisLine> {
    let mut tokens = line.split_whitespace();
    if tokens.next()? != "info" {
        return None;
    }

    let mut multipv = 1;
    let mut depth = 0;
    let mut score = None;
    let mut pv = Vec::new();

    while let Some(token) = tokens.next() {
        match token {
            "multipv" => multipv = tokens.next()?.parse().ok()?,
            "depth" => depth = tokens.next()?.parse().ok()?,
            "score" => {
                let kind = tokens.next()?;
                let value = tokens.next()?.parse::<i32>().ok()?;
                score = Some(match kind {
                    "cp" => Score::Cp(value),
                    "mate" => Score::Mate(value),
                    _ => return None,
                });
            }
            "pv" => {
                pv = tokens.map(str::to_owned).collect();
                break;
            }
            _ => {}
        }
    }

    if pv.is_empty() {
        return None;
    }

    Some(AnalysisLine {
        multipv,
        depth,
        score,
        pv,
    })
}

fn parse_bestmove(line: &str) -> Option<(String, Option<String>)> {
    let mut tokens = line.split_whitespace();
    if tokens.next()? != "bestmove" {
        return None;
    }

    let best = tokens.next()?.to_string();
    let mut ponder = None;
    while let Some(token) = tokens.next() {
        if token == "ponder" {
            ponder = tokens.next().map(str::to_owned);
            break;
        }
    }

    Some((best, ponder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cp_info_line() {
        let line =
            "info depth 18 seldepth 24 multipv 2 score cp -37 nodes 123456 pv d2d4 d7d5 c2c4 e7e6";
        let parsed = parse_analysis_line(line).unwrap();

        assert_eq!(parsed.multipv, 2);
        assert_eq!(parsed.depth, 18);
        assert_eq!(parsed.score, Some(Score::Cp(-37)));
        assert_eq!(parsed.pv, ["d2d4", "d7d5", "c2c4", "e7e6"]);
    }

    #[test]
    fn parses_mate_info_line() {
        let line = "info depth 12 multipv 1 score mate 3 pv h5f7 e8f7 b2b3";
        let parsed = parse_analysis_line(line).unwrap();

        assert_eq!(parsed.score, Some(Score::Mate(3)));
    }

    #[test]
    fn ignores_info_lines_without_pv() {
        assert!(parse_analysis_line("info depth 10 score cp 12 nodes 100").is_none());
        assert!(
            parse_analysis_line("info string NNUE evaluation using embedded network").is_none()
        );
    }

    #[test]
    fn parses_bestmove_with_ponder() {
        assert_eq!(
            parse_bestmove("bestmove e2e4 ponder e7e5"),
            Some(("e2e4".to_string(), Some("e7e5".to_string())))
        );
        assert_eq!(
            parse_bestmove("bestmove e2e4"),
            Some(("e2e4".to_string(), None))
        );
    }
}
