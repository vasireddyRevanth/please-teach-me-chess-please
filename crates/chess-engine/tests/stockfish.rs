use std::path::PathBuf;
use std::sync::mpsc::RecvTimeoutError;
use std::time::Duration;

use chess_engine::{EngineEvent, EngineHandle, SearchRequest};

#[test]
#[ignore = "requires Stockfish at engines/stockfish"]
fn analyzes_start_position() {
    let executable = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../engines/stockfish");
    let (engine, events) = EngineHandle::start(executable).expect("start Stockfish");

    engine
        .analyze(SearchRequest {
            id: 1,
            fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string(),
            multipv: 2,
        })
        .expect("request analysis");

    let mut saw_info = false;
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while std::time::Instant::now() < deadline {
        match events.recv_timeout(Duration::from_millis(200)) {
            Ok(EngineEvent::Info { request_id, line }) => {
                assert_eq!(request_id, 1);
                if line.depth >= 5 {
                    assert!(!line.pv.is_empty());
                    saw_info = true;
                    break;
                }
            }
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    engine.stop().expect("stop search");
    assert!(saw_info, "engine did not emit an analysis line");
}
