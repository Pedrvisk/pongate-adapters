# Datacom (DmOS) adapter

Official pongate adapter for Datacom OLTs and switches running DmOS. It
provides the `datacom_dmos` driver (CLI with `config`/`commit`/`abort`,
pagination disabled with `paginate false`, and backups via `show running-config`)
and the `<datacom>` tag, which parses DmOS output into JSON (`op` = `onus`,
`onu`, `rssi`, `alarms`, `table`, `kv`). It requires neither network access
nor secrets.

Install from the repository root:

```bash
pongate adapter install ./adapters/datacom
```

See [`examples/`](examples) for recipes and the
[pongate README](https://github.com/Pedrvisk/pongate#adapter-datacom-dmos) for full documentation.

## Build

Run from `adapters/datacom`.

```bash
rustup target add wasm32-wasip2
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/pongate_adapter_datacom.wasm adapter.wasm
```

```powershell
rustup target add wasm32-wasip2
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
Copy-Item target\wasm32-wasip2\release\pongate_adapter_datacom.wasm adapter.wasm
```

## What was tested

The commands follow the DmOS 12.6 CLI (DM4610). Tests use a simulated
DmOS device. Check the exact table and `commit` message formats on a real
device before using the adapter in production.
