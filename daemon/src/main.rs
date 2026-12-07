mod artwork;
mod player;
mod server;

use std::{path::PathBuf, rc::Rc};

use anyhow::Result;
use mpris_server::Player;
use protocol::{BRIDGE_ADDR, PLAYER_NAME};
use tokio::{net::TcpListener, sync::mpsc, task::LocalSet};

use crate::artwork::ArtworkCache;

fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()?;
    runtime.block_on(LocalSet::new().run_until(run()))
}

async fn run() -> Result<()> {
    let listener = TcpListener::bind(BRIDGE_ADDR).await?;
    let player = Rc::new(
        Player::builder(PLAYER_NAME)
            .identity("Wine SMTC Bridge")
            .can_play(false)
            .can_pause(false)
            .can_go_previous(false)
            .can_go_next(false)
            .can_seek(false)
            .build()
            .await?,
    );

    let (state_tx, state_rx) = mpsc::unbounded_channel();
    let (hub_tx, hub_rx) = mpsc::unbounded_channel();
    server::connect_player_commands(&player, hub_tx.clone());

    let player_for_server = player.clone();
    tokio::task::spawn_local(async move {
        player_for_server.run().await;
    });
    tokio::task::spawn_local(player::apply_updates(
        player.clone(),
        state_rx,
        ArtworkCache::new(runtime_dir().join("artwork")),
    ));
    tokio::task::spawn_local(server::command_hub(hub_rx));

    loop {
        let (stream, _) = listener.accept().await?;
        let state_tx = state_tx.clone();
        let hub_tx = hub_tx.clone();
        tokio::task::spawn_local(async move {
            if let Err(error) = server::handle_connection(stream, state_tx, hub_tx).await {
                eprintln!("wine-smtc-mpris connection error: {error}");
            }
        });
    }
}

/// Per-user directory for files the bridge owns.
fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("wine-smtc-mpris")
}
