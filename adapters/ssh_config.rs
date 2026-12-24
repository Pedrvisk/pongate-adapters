use pongate_ssh::{HostKeyPolicy, SshConfig};
use std::time::Duration;

pub fn config(connect_timeout: Duration, policy: &str) -> Option<SshConfig> {
    let host_key = match policy {
        "accept-new" => HostKeyPolicy::default(),
        "strict" => HostKeyPolicy::Strict { known_hosts: None },
        "accept-any" => HostKeyPolicy::AcceptAny,
        _ => return None,
    };
    Some(SshConfig {
        connect_timeout,
        host_key,
        ..SshConfig::default()
    })
}
