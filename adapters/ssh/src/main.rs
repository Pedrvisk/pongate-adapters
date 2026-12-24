use pongate_drivers::Drivers;
use pongate_ssh::SshTransport;
use std::process::ExitCode;
use std::sync::Arc;

#[path = "../../session.rs"]
mod session;
#[path = "../../ssh_config.rs"]
mod ssh_config;

fn main() -> ExitCode {
    let Ok(drivers) = Drivers::builtin().map(Arc::new) else {
        return ExitCode::FAILURE;
    };
    session::run("ssh", |timeout, policy| {
        Some(SshTransport::new(
            ssh_config::config(timeout, policy)?,
            Arc::clone(&drivers),
        ))
    })
}
