# Pongate adapters

[Português (Brasil)](README.pt-BR.md)

This repository maintains native packages, examples, tests and releases for [Pongate](https://github.com/Pedrvisk/pongate). The [catalog](catalog-v1.json) lists reviewed releases only. Until a package is listed, build it locally and follow its installation guide.

## Packages

[Datacom](adapters/datacom/) · [HTTP](adapters/http/) · [MySQL](adapters/mysql/) · [SNMP](adapters/snmp/) · [SSH](adapters/ssh/) · [Telnet](adapters/telnet/) · [NETCONF](adapters/netconf/)

Each adapter builds independently from its own `Cargo.toml`. You only need the selected `adapters/<name>/` directory and a sibling `pongate` checkout for the SDK 1.7.0 and other local crates. SSH, Telnet and NETCONF use the SDK's `session` feature.

Clone both repositories side by side. Use Rust 1.95 or later. After installing the SSH adapter and allowing the destination, run the example using the vault credential for `sw01`.

```bash
git clone https://github.com/Pedrvisk/pongate.git
git clone https://github.com/Pedrvisk/pongate-adapters.git
cd pongate-adapters
cargo build --locked --release --manifest-path adapters/ssh/Cargo.toml
```

```powershell
git clone https://github.com/Pedrvisk/pongate.git
git clone https://github.com/Pedrvisk/pongate-adapters.git
Set-Location pongate-adapters
cargo build --locked --release --manifest-path adapters/ssh/Cargo.toml
```

After [installing SSH](adapters/ssh/README.md), in Bash or PowerShell:

```text
pongate run adapters/ssh/examples/show-version.pg --device sw01
```

Build the [HTTP adapter](adapters/http/) from source. Grant the API destination, then run the example in Bash or PowerShell. Use `response="json"` or `response="xml"` for strict decoding. The [SOAP example](adapters/http/examples/soap.pg) checks the response status and handles SOAP faults.

```sh
pongate adapter allow http --net api.example.com:443
pongate run adapters/http/examples/health.pg --device sw01
```

SSH and Telnet 0.3.0 require Pongate 1.6. Vault password logins include the optional enable password. Override it per block with `enable_password`. An inline login replaces the entire vault login. SSH also accepts vault keys with optional passphrases. Changing credentials opens a new session.

**Install only trusted executables.** They run without a sandbox and can receive the selected credential. SSH, Telnet and NETCONF accept `user` and `password`, SNMP accepts `community`, and MySQL accepts a URL or username and password. Prefer the vault. Never commit secrets. Telnet sends data in clear text.

See the [contribution guide](adapters/README.md). To publish a package, dispatch `release-native.yml` on `main` with its name and tag (for example, `ssh` and `ssh-native-v0.1.0`). Review the generated catalog entry before updating the index.

## Submit a native adapter

1. Publish the source code, `pongate-adapter.toml` manifest, and build instructions. Document what the adapter does, its supported targets, and why each permission is needed.
2. Publish the manifest, executable and each declared driver as separate assets per target. Use `.exe` on Windows. The optional `targets[target].drivers` maps each driver name to its asset (up to 64 KiB).
3. Download the release assets, calculate their exact sizes and SHA-256 hashes, and open a proposal in this repository linking the source code and release and including the proposed index entry. Do not include credentials, private configuration, or other secrets.
4. Maintainers check that the artifacts match the source, test local installation, review declared permissions, and verify asset metadata. Entries are added only after approval. Publish a new version rather than replacing an indexed asset.

## Index format

The JSON file uses UTF-8 and must not exceed 1 MiB. All fields below are required. Do not add unknown keys or repeat adapter names or targets.

| Field | Value |
| --- | --- |
| `version` | Integer `1`, the format version. |
| `entries` | List of entries. Use `[]` when no assets have passed review. |
| `entries[].name` | Unique name matching `adapter.name` in the manifest. Start with a lowercase ASCII letter, followed by lowercase ASCII letters, digits, `_`, or `-`. Maximum 64 characters. |
| `entries[].repository` | `OWNER/REPO`, without a URL or `.git` suffix. |
| `entries[].release` | Exact release tag, such as `v1.2.3`. |
| `entries[].targets` | Object mapping each published Rust target, such as `x86_64-pc-windows-msvc`, to an object with `manifest` and `executable`. |
| `targets[target].manifest` | Manifest asset object. Maximum 64 KiB. |
| `targets[target].executable` | Native executable asset object. Maximum 64 MiB. |
| `file` | Exact release asset filename. The two filenames for a target must be different. |
| `size` | Positive integer giving the exact size in bytes. |
| `sha256` | SHA-256 hash of the published bytes, as 64 hexadecimal digits. |

`OWNER`, `REPO`, the tag, the target, and asset filenames must be 1 to 128 characters long. Use ASCII letters, digits, `.`, `-`, or `_` only. These values cannot begin or end with a dot.

The CLI downloads from `https://github.com/OWNER/REPO/releases/download/TAG/FILE`. Asset filenames may include the target. During installation, the CLI saves the manifest as `pongate-adapter.toml` and saves the executable under the filename declared in the manifest.

## Verify release assets

Compare each downloaded file's size and SHA-256 hash with the index before installing. Do not install if either value differs. A matching hash verifies the bytes against the index, not the publisher's identity, and does not replace code review. A native adapter runs as a local process with the permissions of the account running Pongate. Install it only if you trust the code and its source.

**Bash**

```bash
wc -c < ./downloaded-asset
sha256sum ./downloaded-asset       # Linux
shasum -a 256 ./downloaded-asset   # macOS
```

**PowerShell**

```powershell
(Get-Item -LiteralPath './downloaded-asset').Length
(Get-FileHash -Algorithm SHA256 -LiteralPath './downloaded-asset').Hash.ToLowerInvariant()
```
