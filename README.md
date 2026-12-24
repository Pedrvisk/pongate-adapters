# Pongate adapter catalog

[Português (Brasil)](README.pt-BR.md)

Official repository for community adapters for [Pongate](https://github.com/Pedrvisk/pongate). The [v1 index](catalog-v1.json) lists reviewed native releases only and is currently empty. The WASM adapters below install from a local clone, not from the index.

## Adapters in this repository

| Adapter | What it does | Minimum Pongate |
| --- | --- | --- |
| [Datacom WASM](adapters/datacom) | Provides the `datacom_dmos` CLI/SSH driver for DmOS OLTs and switches. The `<datacom>` tag parses CLI output as JSON. | 0.16 |
| [MySQL WASM](adapters/mysql) | Queries and writes to MySQL or MariaDB from scripts through a WASM component. | 0.17 |
| [MySQL native](adapters/mysql-native) | Queries and writes to MySQL or MariaDB from scripts through a local process. | 0.18 |

## Install locally

Run from the clone root. Both WASM package directories contain their manifest and `adapter.wasm`:

```text
pongate adapter install ./adapters/datacom
pongate adapter install ./adapters/mysql
```

The native MySQL directory contains source and a Windows manifest, not a ready-to-install executable. On Windows, run from the clone root in PowerShell with Rust 1.94 or later:

```powershell
Set-Location ./adapters/mysql-native
cargo build --locked --release
New-Item -ItemType Directory -Path dist -Force | Out-Null
Copy-Item target/release/pongate-mysql.exe dist/pongate-mysql.exe
Copy-Item pongate-adapter.windows.toml dist/pongate-adapter.toml
pongate adapter install ./dist
```

Both MySQL variants use the adapter name `mysql`. Installing one replaces the other. Review permissions and reapply database and credential grants after switching. Check them with `pongate adapter show mysql`.

## Submit a native adapter

1. Publish the source code, `pongate-adapter.toml` manifest, and build instructions. Document what the adapter does, its supported targets, and why each permission is needed.
2. For each target, upload the manifest and executable as two separate assets to a versioned GitHub release. Do not use a ZIP or tarball. The manifest must declare the same adapter name as the index entry and specify the executable filename. On Windows, the executable filename must end in `.exe`. The v1 catalog cannot install drivers.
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
