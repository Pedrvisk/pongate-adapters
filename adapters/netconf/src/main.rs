use pongate_netconf::{NetconfConfig, NetconfTransport};
use std::process::ExitCode;

#[path = "../../session.rs"]
mod session;
#[path = "../../ssh_config.rs"]
mod ssh_config;

fn main() -> ExitCode {
    session::run("netconf", |timeout, policy| {
        Some(NetconfTransport::new(NetconfConfig {
            ssh: ssh_config::config(timeout, policy)?,
            ..NetconfConfig::default()
        }))
    })
}
