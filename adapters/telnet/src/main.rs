use pongate_drivers::Drivers;
use pongate_telnet::{TelnetConfig, TelnetTransport};
use std::process::ExitCode;
use std::sync::Arc;

#[path = "../../session.rs"]
mod session;

fn main() -> ExitCode {
    let Ok(drivers) = Drivers::builtin().map(Arc::new) else {
        return ExitCode::FAILURE;
    };
    session::run("telnet", |connect_timeout, _| {
        let config = TelnetConfig {
            connect_timeout,
            ..TelnetConfig::default()
        };
        Some(TelnetTransport::new(config, Arc::clone(&drivers)))
    })
}
