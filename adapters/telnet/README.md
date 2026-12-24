# Telnet adapter

Optional native worker for `<telnet>` blocks on Pongate 1.5.0 or later.
It runs CLI commands on the inventory device (default TCP port 23).

**Telnet sends passwords, commands and replies in cleartext.** Anyone on the
network path can read or alter traffic. Prefer SSH. Use Telnet only on an
isolated management network with a dedicated low-privilege account.

## Install from source

From `adapters/telnet`, use Rust 1.95 or later. On Linux or macOS:

```sh
cargo build --locked --release
mkdir -p dist
install -m 755 target/release/pongate-telnet dist/pongate-telnet
cp pongate-adapter.toml dist/
```

On Windows (PowerShell):

```powershell
cargo build --locked --release
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/pongate-telnet.exe dist/
Copy-Item pongate-adapter.windows.toml dist/pongate-adapter.toml
```

Network access is denied by default. In `dist/pongate-adapter.toml`, set
`net = ["router.example.com:23"]` under `[permissions]` using the actual
host and port. Replace `router-01` with the inventory name:

```text
pongate adapter install ./dist
pongate run examples/show-version.pg --device router-01
```

## Login and CLI settings

Use the device's stored username and password or set the default vault
credential with `pongate adapter config telnet credential=lab-reader`.
For inline login, supply both `user` (alias `username`) and `password`.
Never commit real passwords. Vault storage does not encrypt Telnet traffic.
On drivers that support `enable`, use `<telnet enable_password="CHANGE-ME">show privilege</telnet>` with either login source. Repeat the attribute on each block to reuse the privileged session. With Pongate 1.6 and Telnet 0.3.0, the block value overrides the vault enable password. An inline login does not inherit it.

```xml
<telnet user="operator" password="CHANGE-ME">
  show version
</telnet>
```

`connect_timeout` defaults to 15 seconds and `timeout` to `30s` per command.
Use `mode` for the CLI mode and `expect` for the prompt pattern.
The worker does not support transactions, private keys or backups.
