use pongate_netconf::{NetconfConfig, NetconfTransport};
use std::process::ExitCode;

fn main() -> ExitCode {
    pongate_adapter_sdk::session::run("netconf", |timeout, policy| {
        Some(NetconfTransport::new(NetconfConfig {
            ssh: pongate_ssh::SshConfig::from_policy(timeout, policy)?,
            ..NetconfConfig::default()
        }))
    })
}
