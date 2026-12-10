//! Diagnostic: start Spotify on a Google Cast device and sign it in.
//! Afterwards the device should be listed in Spotify's device pickers.
//!
//!   cargo run --example cast_probe -- 192.168.1.20 8009 "nest audio"

use librespot_core::{Session, SessionConfig};

fn main() -> anyhow::Result<()> {
    fastframe_log::Logging::new("lantern-music", env!("CARGO_PKG_VERSION"))
        .filter("info")
        .init()?;
    let mut args = std::env::args().skip(1);
    let (Some(address), Some(port), Some(name)) = (args.next(), args.next(), args.next()) else {
        anyhow::bail!("usage: cast_probe <address> <port> <friendly name>");
    };

    let Some(lantern_music::credentials::Grant::Playback(grant)) = stored_grant()? else {
        anyhow::bail!("Enable playback in Lantern Music first");
    };
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    let session = {
        let _context = runtime.enter();
        Session::new(SessionConfig::default(), None)
    };
    runtime.block_on(session.connect(grant, false))?;
    println!("session connected");

    println!(
        "starting Spotify on {name} ({address}:{port}), device id {} ...",
        lantern_music::cast::device_id(&name)
    );
    lantern_music::cast::start(address.parse()?, port.parse()?, &name, |client, device| {
        println!("  clientID {client}, exchanging the session token ...");
        let token =
            runtime.block_on(lantern_music::cast::device_token(&session, client, device))?;
        println!("  got a device token ({} chars)", token.len());
        Ok(token)
    })?;
    println!("  accepted: {name} is signed in to Spotify Connect");
    Ok(())
}

fn stored_grant() -> anyhow::Result<Option<lantern_music::credentials::Grant>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let loaded = runtime.block_on(async {
        let store =
            lantern_music::credentials::Store::new(lantern_music::paths::AppDirs::discover().dirs);
        store
            .lease(lantern_music::credentials::Slot::Playback)
            .load()
            .await
    })?;
    if let Some(warning) = loaded.warning {
        eprintln!("{warning}");
    }
    Ok(loaded.grant)
}
