use board_game_io_base::server::Server;
use tracing_subscriber::{fmt::format::FmtSpan, FmtSubscriber};

use board_game_io_cross_clues::game::Game;

const DEFAULT_PORT: u16 = 9003;

/// Usage: board-game-io-cross-clues [PORT]   (listens on 127.0.0.1, default port 9003)
fn port_from_args() -> u16 {
    match std::env::args().nth(1) {
        None => DEFAULT_PORT,
        Some(arg) => arg.parse().unwrap_or_else(|_| {
            eprintln!("Invalid port {arg:?}; usage: board-game-io-cross-clues [PORT]");
            std::process::exit(2);
        }),
    }
}

#[tokio::main]
async fn main() {
    let port = port_from_args();
    let trace_subscriber = FmtSubscriber::builder()
        .with_span_events(FmtSpan::NONE)
        .finish();
    tracing::subscriber::set_global_default(trace_subscriber)
        .expect("setting tracing default failed");
    Server::<Game>::run(format!("127.0.0.1:{port}")).await;
}
