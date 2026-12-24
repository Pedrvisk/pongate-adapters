# Catálogo de adapters do pongate

Índice oficial de adapters nativos da comunidade para o [pongate](https://github.com/Pedrvisk/pongate). O arquivo [`catalog-v1.json`](catalog-v1.json) começa vazio. Só recebe entradas depois da publicação e revisão dos artefatos.

## Enviar um adapter

1. Publique o código-fonte, o manifesto `pongate-adapter.toml` e as instruções de build. Documente o que o adapter faz, os alvos compatíveis e por que cada permissão é necessária.
2. Em uma release versionada no GitHub, publique dois assets avulsos por alvo: o manifesto e o executável. Não envie ZIP ou tarball. O manifesto deve declarar o mesmo nome da entrada e o nome do binário nativo. No Windows, esse nome precisa terminar em `.exe`. O catálogo v1 não instala drivers.
3. Baixe os assets publicados, calcule o tamanho e o SHA-256 de cada um e abra uma proposta neste repositório com o código-fonte, a release e a entrada para o índice. Não inclua credenciais, configurações privadas ou outros segredos.
4. A manutenção confere se os artefatos correspondem ao código-fonte, testa a instalação local, revisa as permissões declaradas e verifica os dados dos assets baixados. A entrada só é adicionada após aprovação. Publique outra versão em vez de substituir um asset já indexado.

## Preencher o índice

O JSON usa UTF-8 e não pode ultrapassar 1 MiB. Todos os campos abaixo são obrigatórios. Não acrescente chaves desconhecidas nem repita nomes ou alvos.

| Campo | Tipo e conteúdo |
| --- | --- |
| `version` | Inteiro `1`, versão do formato. |
| `entries` | Lista de entradas. Use `[]` enquanto não houver assets revisados. |
| `entries[].name` | Nome único, igual a `adapter.name` no manifesto. Começa com letra ASCII minúscula, seguido de letras ASCII minúsculas, dígitos, `_` ou `-`, até 64 caracteres para valer também no manifesto. |
| `entries[].repository` | Texto `OWNER/REPO`, sem URL ou sufixo `.git`. |
| `entries[].release` | Texto com a tag exata da release, como `v1.2.3`. |
| `entries[].targets` | Objeto que associa cada alvo Rust publicado, como `x86_64-pc-windows-msvc`, a um objeto com `manifest` e `executable`. |
| `targets[alvo].manifest` | Objeto do asset com o manifesto. Limite: 64 KiB. |
| `targets[alvo].executable` | Objeto do asset com o binário nativo. Limite: 64 MiB. |
| `file` | Nome exato do asset na release. Os dois nomes de um mesmo alvo devem ser distintos. |
| `size` | Inteiro positivo com o tamanho exato em bytes. |
| `sha256` | Texto com 64 dígitos hexadecimais do SHA-256 dos bytes publicados. |

Os componentes `OWNER`, `REPO`, a tag, o alvo e os nomes dos assets têm entre 1 e 128 caracteres, aceitam apenas letras ASCII, dígitos, `.`, `-` e `_` e não começam nem terminam com ponto. O CLI monta o URL `https://github.com/OWNER/REPO/releases/download/TAG/FILE`. O nome do asset pode incluir o alvo. Na instalação, o CLI salva o manifesto como `pongate-adapter.toml` e usa o nome declarado no manifesto para salvar o executável.

## Verificar os assets

Compare o tamanho e o SHA-256 de cada arquivo baixado com a entrada antes de instalar. Se algum valor não coincidir, não instale. O hash verifica os bytes em relação ao índice, mas não comprova autoria nem substitui a revisão do código. Um adapter nativo roda como processo local com as permissões da conta do pongate. Só aprove a instalação se confiar no código e na origem.

**Bash**

```bash
wc -c < ./asset-baixado
sha256sum ./asset-baixado       # Linux
shasum -a 256 ./asset-baixado   # macOS
```

**PowerShell**

```powershell
(Get-Item -LiteralPath './asset-baixado').Length
(Get-FileHash -Algorithm SHA256 -LiteralPath './asset-baixado').Hash.ToLowerInvariant()
```
