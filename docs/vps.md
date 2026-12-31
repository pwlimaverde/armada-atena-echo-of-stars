# Desenvolver na VPS

O PC e a VPS usam o mesmo repositório, inclusive `.claude/` (agentes, skills, tarefas e relatórios do roteador). A chave do roteador não vai para o Git: cada máquina tem a sua.

Comandos para Linux com bash. **Nada aqui foi executado em uma VPS.** O que não foi conferido na documentação está marcado "a conferir".

## Antes

- **Processador:** `uname -m` precisa responder `x86_64`. O roteador não publica pacote para ARM; o jogo e o Claude Code rodam nos dois.
- **Memória:** o Claude Code pede 4 GB ou mais.
- **VPS com outro sistema em produção:** não compile Rust nela sem avaliar a carga. Compilar disputa memória e processador.

## 1. Ferramentas

| Ferramenta | Para quê | Versão |
| --- | --- | --- |
| Git e GitHub CLI (`gh`) | Código e envio | Qualquer atual |
| Claude Code | Desenvolvimento | Atual |
| Rust, com `rustfmt` e `clippy` | M1 em diante | 1.96, a testada no PC. O projeto ainda não fixa versão |
| Compilador C (ligador do Rust) | Compilar Rust no Linux | No Ubuntu ou Debian, pacote `build-essential` |
| Node.js | Referência em JavaScript | 24, a usada no PC. Mínima: a conferir |

A M1 não precisa de PostgreSQL, `protoc` nem Godot. O PostgreSQL 16 entra nas tarefas S. Android e Steam (P2 e P3) ficam no PC.

```sh
# Ubuntu ou Debian; os pacotes gh e nodejs da distribuição podem ser antigos (a conferir)
sudo apt update && sudo apt install -y git gh curl build-essential

# Claude Code
curl -fsSL https://claude.ai/install.sh | bash

# Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup toolchain install 1.96.0 --component rustfmt,clippy
rustup default 1.96.0
```

Node.js: siga <https://nodejs.org/en/download>.

## 2. Clonar

```sh
gh auth login
gh auth setup-git
git config --global user.name "<seu nome>"
git config --global user.email "<seu e-mail do GitHub>"

git clone https://github.com/pwlimaverde/armada-atena-echo-of-stars.git
cd armada-atena-echo-of-stars
git checkout develop      # a main está atrasada
```

## 3. Roteador

Instale pelo pacote da release. O repositório dele não traz o programa compilado, então apontar o Claude Code direto para o GitHub deixa o roteador inativo.

```sh
mkdir -p ~/roteador-pacote && cd ~/roteador-pacote
gh release download -R pwlimaverde/roteador-claude -p '*linux-musl.tar.gz' -p SHA256SUMS
sha256sum -c --ignore-missing SHA256SUMS
tar xzf roteador-*-linux-musl.tar.gz
cd roteador-*-linux-musl

claude plugin marketplace add "$PWD"
claude plugin install roteador@roteador-claude
bin/roteador atualizar --adotar
```

O último comando cria `~/.claude/roteador-plugin/`, que passa a receber as atualizações.

## 4. Chave

Na raiz do projeto:

```sh
~/.claude/roteador-plugin/bin/roteador instalar --projeto .
nano .claude/roteador/.env          # preencha TYPESAFE_API_KEY=
chmod 600 .claude/roteador/.env
git check-ignore .claude/roteador/.env      # precisa mostrar o caminho
```

O `instalar` cria o `.env` e mantém os arquivos que já existem. **Não use `--forcar`:** ele troca a configuração e o `.gitignore` do roteador pelos padrões.

Uma variável de ambiente `TYPESAFE_API_KEY`, se existir, vale antes do `.env`.

## 5. Conferir

```sh
~/.claude/roteador-plugin/bin/roteador validar
~/.claude/roteador-plugin/bin/roteador modo     # modo on e chave presente
claude doctor
claude                                          # e, na sessão: /tarefa-do-jogo M1
```

A máquina aparece como `VPS` se o nome dela contiver "vps". Senão, defina `ROTEADOR_MACHINE=VPS` no ambiente.

## Rotina entre PC e VPS

**Uma máquina por vez.** O roteador numera as tarefas por dia em `tarefas/indice.json`. Se as duas trabalharem sem sincronizar, criam tarefas diferentes com o mesmo código.

**Ao começar,** antes de abrir o Claude Code:

```sh
git checkout develop
git pull --ff-only
```

**Ao terminar,** com o Claude Code fechado, porque ele grava registros até o fim:

```sh
git status
git add .claude
git commit -m "chore: registros do roteador"
git push
```

Com uma `feature/*` aberta, envie a branch (`git push -u origin <branch>`) e continue nela na outra máquina.

**Se o `pull` recusar:**

- **Há mudança local:** faça o commit dela e repita.
- **As duas avançaram:** `git pull --no-rebase`. Os `.jsonl` e o `INDICE.md` se juntam sozinhos. Em conflito num `.json` de tarefa, junte os dois lados e, em `contadores`, fique com o maior número.

## Cuidados

- **O repositório é público.** Mensagens, decisões e textos dos subagentes também ficam públicos. O roteador mascara segredos conhecidos, mas não dados pessoais nem assuntos de outros projetos. Confira o `git diff --staged` antes do commit.
- **`settings.local.json`:** não é ignorado pelo projeto, mas o Claude Code costuma ignorá-lo na configuração global do Git. Não guarde chave nele.
- **Não vão para o Git:** `.env`, travas (`*.lock`), temporários e o cache do roteador (`catalogo_sessao/`, `classificador.json`, `retencao.json`, `status.txt`). Cada máquina recria os seus.
- **Memória do Claude Code** (`~/.claude/projects/`) não é compartilhada. O que vale nas duas vai no `CLAUDE.md`.
