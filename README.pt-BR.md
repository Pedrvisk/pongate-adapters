# Adapters do Pongate

[English](README.md)

Este repositório mantém os pacotes nativos, exemplos, testes e releases do [Pongate](https://github.com/Pedrvisk/pongate). O [catálogo](catalog-v1.json) lista apenas releases revisadas. Enquanto a entrada não estiver disponível, compile o pacote e siga o guia de instalação correspondente.

## Pacotes

[Datacom](adapters/datacom/) · [HTTP](adapters/http/) · [MySQL](adapters/mysql/) · [SNMP](adapters/snmp/) · [SSH](adapters/ssh/) · [Telnet](adapters/telnet/) · [NETCONF](adapters/netconf/)

Cada adapter compila de forma independente com seu próprio `Cargo.toml`. Basta manter o diretório `adapters/<nome>/` escolhido e o repositório `pongate` ao lado de `pongate-adapters` para acessar o SDK 1.7.0 e as demais crates locais. SSH, Telnet e NETCONF usam a feature `session` do SDK.

Clone os repositórios lado a lado. Use Rust 1.95 ou superior. Depois de instalar o adapter SSH e autorizar o destino, execute o exemplo com a credencial do cofre de `sw01`.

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

Após a [instalação do SSH](adapters/ssh/README.md), no Bash ou PowerShell:

```text
pongate run adapters/ssh/examples/show-version.pg --device sw01
```

Compile o [adapter HTTP](adapters/http/) a partir do código-fonte. Autorize o destino da API e execute o exemplo no Bash ou PowerShell. Use `response="json"` ou `response="xml"` para exigir o formato. O [exemplo SOAP](adapters/http/examples/soap.pg) verifica o status e trata falhas SOAP.

```sh
pongate adapter allow http --net api.example.com:443
pongate run adapters/http/examples/health.pg --device sw01
```

SSH e Telnet 0.3.0 exigem Pongate 1.6. Logins por senha do cofre incluem a senha opcional de enable. Use `enable_password` para sobrescrevê-la por bloco. Um login no bloco substitui toda a credencial do cofre. SSH também aceita chaves do cofre com frase secreta opcional. Alterar a credencial abre outra sessão.

**Instale apenas executáveis confiáveis.** Eles rodam sem sandbox e podem receber a credencial selecionada. SSH, Telnet e NETCONF aceitam `user` e `password`, SNMP aceita `community` e MySQL aceita URL ou usuário e senha. Prefira o cofre. Não versione segredos. Telnet transmite dados sem criptografia.

Consulte o [guia de contribuição](adapters/README.md). Para publicar um pacote, execute `release-native.yml` na `main` com o nome e a tag (por exemplo, `ssh` e `ssh-native-v0.1.0`). Revise o catálogo gerado antes de alterar o índice.

## Enviar um adaptador nativo

1. Publique o código-fonte, o manifesto `pongate-adapter.toml` e as instruções de compilação. Documente o que o adaptador faz, os alvos compatíveis e por que cada permissão é necessária.
2. Publique o manifesto, o executável e cada driver declarado como arquivos separados por plataforma. Use `.exe` no Windows. O campo opcional `targets[target].drivers` associa cada nome de driver ao arquivo correspondente (até 64 KiB).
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
