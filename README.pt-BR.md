# Catálogo de adaptadores do Pongate

[English](README.md)

Repositório oficial de adaptadores da comunidade para o [Pongate](https://github.com/Pedrvisk/pongate). O [índice v1](catalog-v1.json) lista apenas versões nativas revisadas e está vazio no momento. Os adaptadores WASM abaixo são instalados a partir de um clone local, não do índice.

## Adaptadores neste repositório

| Adaptador | O que faz | Versão mínima do Pongate |
| --- | --- | --- |
| [Datacom WASM](adapters/datacom) | Disponibiliza o driver CLI/SSH `datacom_dmos` para OLTs e switches DmOS. A tag `<datacom>` converte a saída da CLI em JSON. | 0.16 |
| [MySQL WASM](adapters/mysql) | Executa consultas e escritas em MySQL ou MariaDB a partir de scripts, por meio de um componente WASM. | 0.17 |
| [MySQL nativo](adapters/mysql-native) | Executa consultas e escritas em MySQL ou MariaDB a partir de scripts, por meio de um processo local. | 0.18 |

## Instalação local

Execute os comandos na raiz do clone. Os dois diretórios de pacotes WASM contêm o manifesto e o arquivo `adapter.wasm`:

```text
pongate adapter install ./adapters/datacom
pongate adapter install ./adapters/mysql
```

O diretório do MySQL nativo contém o código-fonte e um manifesto para Windows, mas não contém um executável pronto para instalação. No Windows, execute os comandos na raiz do clone, no PowerShell, com Rust 1.94 ou posterior:

```powershell
Set-Location ./adapters/mysql-native
cargo build --locked --release
New-Item -ItemType Directory -Path dist -Force | Out-Null
Copy-Item target/release/pongate-mysql.exe dist/pongate-mysql.exe
Copy-Item pongate-adapter.windows.toml dist/pongate-adapter.toml
pongate adapter install ./dist
```

As duas variantes do MySQL usam o nome `mysql`. Instalar uma substitui a outra. Revise as permissões e reaplique as autorizações de acesso ao banco e às credenciais após a troca. Confira as autorizações com `pongate adapter show mysql`.

## Enviar um adaptador nativo

1. Publique o código-fonte, o manifesto `pongate-adapter.toml` e as instruções de compilação. Documente o que o adaptador faz, os alvos compatíveis e por que cada permissão é necessária.
2. Para cada alvo, publique o manifesto e o executável como dois arquivos separados em uma release versionada no GitHub. Não use ZIP nem tarball. O manifesto deve declarar o mesmo nome de adaptador da entrada no índice e especificar o nome do executável. No Windows, o nome do executável deve terminar em `.exe`. O catálogo v1 não instala drivers.
3. Baixe os arquivos da release, calcule os tamanhos exatos e os hashes SHA-256 e abra uma proposta neste repositório com links para o código-fonte e a release e com a entrada proposta para o índice. Não inclua credenciais, configurações privadas nem outros segredos.
4. A equipe de manutenção confere se os artefatos correspondem ao código-fonte, testa a instalação local, revisa as permissões declaradas e verifica os dados dos arquivos. A entrada só é adicionada após aprovação. Publique uma nova versão em vez de substituir um arquivo já indexado.

## Formato do índice

O arquivo JSON usa UTF-8 e não pode ultrapassar 1 MiB. Todos os campos abaixo são obrigatórios. Não acrescente chaves desconhecidas nem repita nomes de adaptadores ou alvos.

| Campo | Valor |
| --- | --- |
| `version` | Inteiro `1`, a versão do formato. |
| `entries` | Lista de entradas. Use `[]` enquanto nenhum arquivo tiver passado pela revisão. |
| `entries[].name` | Nome único, igual a `adapter.name` no manifesto. Deve começar com uma letra ASCII minúscula, seguida de letras ASCII minúsculas, dígitos, `_` ou `-`. Máximo de 64 caracteres. |
| `entries[].repository` | `OWNER/REPO`, sem URL nem sufixo `.git`. |
| `entries[].release` | Tag exata da release, como `v1.2.3`. |
| `entries[].targets` | Objeto que associa cada alvo Rust publicado, como `x86_64-pc-windows-msvc`, a um objeto com `manifest` e `executable`. |
| `targets[target].manifest` | Objeto do arquivo de manifesto. Máximo de 64 KiB. |
| `targets[target].executable` | Objeto do arquivo executável nativo. Máximo de 64 MiB. |
| `file` | Nome exato do arquivo na release. Os dois nomes de arquivo de um mesmo alvo devem ser diferentes. |
| `size` | Inteiro positivo com o tamanho exato em bytes. |
| `sha256` | Hash SHA-256 dos bytes publicados, em 64 dígitos hexadecimais. |

`OWNER`, `REPO`, a tag, o alvo e os nomes dos arquivos devem ter de 1 a 128 caracteres. Use apenas letras ASCII, dígitos, `.`, `-` ou `_`. Esses valores não podem começar nem terminar com ponto.

A CLI baixa os arquivos de `https://github.com/OWNER/REPO/releases/download/TAG/FILE`. Os nomes dos arquivos podem incluir o alvo. Durante a instalação, a CLI salva o manifesto como `pongate-adapter.toml` e o executável com o nome declarado no manifesto.

## Verificar os arquivos da release

Compare o tamanho e o hash SHA-256 de cada arquivo baixado com os dados do índice antes de instalar. Se algum valor não coincidir, não instale. A correspondência do hash verifica os bytes em relação ao índice, não a identidade de quem publicou o arquivo, e não substitui a revisão do código. Um adaptador nativo roda como processo local com as permissões da conta que executa o Pongate. Só instale se confiar no código e na origem.

**Bash**

```bash
wc -c < ./arquivo-baixado
sha256sum ./arquivo-baixado       # Linux
shasum -a 256 ./arquivo-baixado   # macOS
```

**PowerShell**

```powershell
(Get-Item -LiteralPath './arquivo-baixado').Length
(Get-FileHash -Algorithm SHA256 -LiteralPath './arquivo-baixado').Hash.ToLowerInvariant()
```
