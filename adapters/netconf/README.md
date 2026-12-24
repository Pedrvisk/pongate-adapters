# NETCONF adapter

Optional native worker for `<netconf>` blocks on Pongate 1.5.0 or later.
It uses NETCONF over SSH on the inventory device (default TCP port 830).

## Install from source

From `adapters/netconf`, use Rust 1.94 or later. On Linux or macOS:

```sh
cargo build --locked --release
mkdir -p dist
install -m 755 target/release/pongate-netconf dist/pongate-netconf
cp pongate-adapter.toml dist/
```

On Windows (PowerShell):

```powershell
cargo build --locked --release
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/pongate-netconf.exe dist/
Copy-Item pongate-adapter.windows.toml dist/pongate-adapter.toml
```

Network access is denied by default. In `dist/pongate-adapter.toml`, set
`net = ["router.example.com:830"]` under `[permissions]` using the actual
host and port. Replace `router-01` with the inventory name:

```text
pongate adapter install ./dist
pongate adapter config netconf host_key_policy=strict
pongate run examples/get-config.pg --device router-01
```

`strict` requires a preverified host key. The default `accept-new` trusts
the first key and rejects changes, leaving the first connection vulnerable
to impersonation. Avoid `accept-any`, which disables host verification.

## Login and RPC settings

Use the device's stored username and password or set the default vault
credential with `pongate adapter config netconf credential=lab-reader`.
For inline login, supply both `username` (alias `user`) and `password`.
Never commit real passwords.

```xml
<netconf username="operator" password="CHANGE-ME" op="get-config" source="running"/>
```

`connect_timeout` defaults to 15 seconds and `timeout` to `30s` per RPC.
Use a read-only account for the example. Running configurations can contain
secrets, so the example logs only the reply length. The worker does not
support transactions, private keys or backups.
