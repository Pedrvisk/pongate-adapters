# MySQL adapter

Official pongate adapter for querying and writing to MySQL or MariaDB
from a script. The `<mysql>` tag contains the SQL statement. Set values
in `p1`, `p2`, and so on for the `?` placeholders. The result is returned
as JSON. No databases are allowed by default. An administrator must allow
each one after installation.

```bash
pongate adapter install ./adapters/mysql  # from the repository root
pongate adapter allow mysql --db 10.0.0.5:3306 --secret banco-noc
pongate credential add banco-noc -u coleta
```

```xml
<mysql url="mysql://10.0.0.5:3306/inventario" credential="banco-noc"
       p1="{{ device.name }}" as="clientes">
  SELECT nome, vlan FROM clientes WHERE olt = ?
</mysql>
```

See [`examples/`](examples) for a recipe and the
[pongate README](https://github.com/Pedrvisk/pongate#adapter-mysql) for full documentation.

## Build

Run from `adapters/mysql`.

```bash
rustup target add wasm32-wasip2
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
cp target/wasm32-wasip2/release/pongate_adapter_mysql.wasm adapter.wasm
```

```powershell
rustup target add wasm32-wasip2
cargo test --locked
cargo build --locked --release --target wasm32-wasip2
Copy-Item target\wasm32-wasip2\release\pongate_adapter_mysql.wasm adapter.wasm
```

## What was tested

The pongate tests run against a real MySQL 8.4 instance in CI and locally
with `PONGATE_TEST_MYSQL`. They cover table creation, parameterized writes,
queries with limits, data types (`DECIMAL`, `DATETIME`, `JSON`), vault
credentials, passwords in URLs and attributes, blocked databases, and
passwords staying out of execution history. MariaDB uses the same protocol
but is not tested in CI.
