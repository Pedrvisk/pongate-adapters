use pongate_drivers::Drivers;
use pongate_ssh::SshTransport;
use std::process::ExitCode;
use std::sync::Arc;

fn main() -> ExitCode {
    let Ok(drivers) = Drivers::builtin().map(Arc::new) else {
        return ExitCode::FAILURE;
    };
    pongate_adapter_sdk::session::run("ssh", |timeout, policy| {
        Some(SshTransport::new(
            pongate_ssh::SshConfig::from_policy(timeout, policy)?,
            Arc::clone(&drivers),
        ))
    })
}
