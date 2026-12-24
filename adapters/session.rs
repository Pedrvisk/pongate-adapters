use std::io::{self, Read, Write};
use std::process::ExitCode;
use std::time::Duration;

use pongate_adapter_sdk::v1::{Reply, ReplyOutput, VERSION, worker_loop};
use pongate_core::{BlockRequest, Credential, CredentialKind, Target, Transport};
fn network_allowed(rules: &[String], host: &str, port: u16) -> bool {
    let normalized_host = host
        .trim_matches(['[', ']'])
        .trim_end_matches('.')
        .to_ascii_lowercase();
    rules.iter().any(|rule| {
        let Some((rule_host, rule_port)) = rule.rsplit_once(':') else {
            return false;
        };
        let rule_host = rule_host
            .trim_matches(['[', ']'])
            .trim_end_matches('.')
            .to_ascii_lowercase();
        let host_ok = match rule_host.strip_prefix("*.") {
            Some(suffix) => normalized_host.ends_with(&format!(".{suffix}")),
            None => normalized_host == rule_host,
        };
        host_ok && (rule_port == "*" || rule_port.parse::<u16>().ok() == Some(port))
    })
}

fn login(
    user: Option<&str>,
    password: Option<&str>,
    stored: Option<&pongate_adapter_sdk::v1::Credential>,
    enable: Option<&str>,
) -> Option<CredentialKind> {
    let (username, password) = match (user, password) {
        (Some(user), Some(password)) => (user, password),
        (None, None) => {
            let stored = stored?;
            (stored.username.as_deref()?, stored.password.as_str())
        }
        _ => return None,
    };
    if username.trim().is_empty() || password.is_empty() {
        return None;
    }
    Some(CredentialKind::Password {
        username: username.into(),
        password: pongate_core::Secret::new(password),
        enable: enable.map(pongate_core::Secret::new),
    })
}

#[derive(PartialEq)]
struct SessionKey {
    id: u64,
    target: Target,
    login: CredentialKind,
    policy: String,
}

pub fn run<T: Transport>(tag: &str, build: impl Fn(Duration, &str) -> Option<T>) -> ExitCode {
    match serve(tag, build, io::stdin().lock(), io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

fn serve<T: Transport>(
    tag: &str,
    build: impl Fn(Duration, &str) -> Option<T>,
    mut input: impl Read,
    mut output: impl Write,
) -> io::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let mut session: Option<(SessionKey, T)> = None;
    worker_loop(&mut input, &mut output, |request| {
        let Ok(request) = request else {
            return Reply::failure("invalid request");
        };
        if request.version != VERSION || request.tag != tag {
            return Reply::failure("unsupported version or tag");
        }
        if !network_allowed(&request.net, &request.target.host, request.target.port) {
            return Reply::failure("target not allowed by adapter net permission");
        }
        let enable = if matches!(tag, "ssh" | "telnet") {
            request.attrs.get("enable_password").map(String::as_str)
        } else {
            None
        };
        if enable.is_some_and(|s| s.trim().is_empty() || s.contains(['\r', '\n', '\0'])) {
            return Reply::failure("invalid enable_password");
        }
        let Some(login) = login(
            request.attr("user").or_else(|| request.attr("username")),
            request.attr("password"),
            request.credential.as_ref(),
            enable,
        ) else {
            return Reply::failure("username and password required");
        };
        let key = SessionKey {
            id: request.session,
            target: Target {
                host: request.target.host.to_string(),
                port: request.target.port,
                platform: request.target.platform.to_string(),
            },
            login,
            policy: request
                .setting("host_key_policy")
                .unwrap_or("accept-new")
                .to_owned(),
        };
        let mut transport =
            if let Some((_, active)) = session.take().filter(|(previous, _)| previous == &key) {
                active
            } else {
                let Ok(seconds) = request
                    .setting("connect_timeout")
                    .unwrap_or("15")
                    .parse::<u32>()
                else {
                    return Reply::failure("invalid connect_timeout");
                };
                let Some(mut transport) = build(Duration::from_secs(seconds.into()), &key.policy)
                else {
                    return Reply::failure("invalid transport settings");
                };
                let credential = Credential {
                    name: "adapter-request".into(),
                    kind: key.login.clone(),
                };
                if runtime
                    .block_on(transport.connect(&key.target, &credential))
                    .is_err()
                {
                    return Reply::failure("connection or authentication failed");
                }
                transport
            };
        let mut attrs = request.attrs.into_owned();
        for name in [
            "enable_password",
            "user",
            "username",
            "password",
            "credential",
            "connect_timeout",
            "host_key_policy",
        ] {
            attrs.remove(name);
        }
        for name in ["timeout", "mode", "expect"] {
            if !attrs.contains_key(name)
                && let Some(value) = request.config.get(name)
            {
                attrs.insert(name.into(), value.clone());
            }
        }
        let block = BlockRequest {
            body: request.body.into_owned(),
            attrs,
        };
        match runtime.block_on(transport.execute(&block, request.vars.as_ref())) {
            Ok(output) => {
                session = Some((key, transport));
                Reply::success(ReplyOutput {
                    raw: output.raw,
                    parsed: output.structured,
                })
            }
            Err(_) => Reply::failure("operation failed; session discarded"),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_login_replaces_but_never_mixes_with_stored_login() {
        let stored = pongate_adapter_sdk::v1::Credential {
            username: Some("operator".into()),
            password: "stored".into(),
        };
        assert_eq!(
            login(None, None, Some(&stored), None),
            login(Some("operator"), Some("stored"), None, None)
        );
        assert_eq!(
            login(Some("reader"), Some("inline"), Some(&stored), None),
            login(Some("reader"), Some("inline"), None, None)
        );
        assert!(login(Some("reader"), None, Some(&stored), None).is_none());
        assert!(login(None, Some("inline"), Some(&stored), None).is_none());
    }

    #[test]
    fn enable_changes_session_login_for_both_credential_sources() {
        let stored = pongate_adapter_sdk::v1::Credential {
            username: Some("operator".into()),
            password: "stored".into(),
        };
        let privileged = login(None, None, Some(&stored), Some("first")).unwrap();
        assert_eq!(
            Some(privileged.clone()),
            login(Some("operator"), Some("stored"), None, Some("first"))
        );
        assert_ne!(
            Some(privileged.clone()),
            login(None, None, Some(&stored), None)
        );
        assert_ne!(
            Some(privileged),
            login(None, None, Some(&stored), Some("second"))
        );
    }
    #[test]
    fn allowlist_supports_ipv6_and_bracketed_rules() {
        assert!(network_allowed(
            &["[2001:db8::1]:22".into()],
            "2001:db8::1",
            22
        ));
        assert!(network_allowed(
            &["2001:db8::1:22".into()],
            "2001:db8::1",
            22
        ));
        assert!(!network_allowed(
            &["2001:db8::2:22".into()],
            "2001:db8::1",
            22
        ));
    }
}
