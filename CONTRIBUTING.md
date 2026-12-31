# Como trabalhar neste projeto

Vale igual no PC, na VPS e em qualquer outro lugar. **Tarefa é issue, entrega é PR, e a verificação é o CI.**

## Uma tarefa, do começo ao fim

1. **Escolha a issue.** Uma por vez, sem dependência aberta: a lista fica no fim da issue e em "Blocked by".

   ```sh
   gh issue list --milestone "Fase 3: Motor"
   gh issue list --search "[M1] in:title"
   gh issue view <número>
   ```

2. **Crie a branch** a partir da `develop` atualizada. O nome leva o número da issue:

   ```sh
   git switch develop && git pull --ff-only
   git switch -c feature/<número>-<código>-<assunto>     # feature/1-m1-workspace
   ```

3. **Abra o PR cedo, como rascunho.** É ele que faz o CI rodar.

   ```sh
   git push -u origin HEAD
   gh pr create --draft --base develop --title "feat(motor): criar o workspace" --body-file <arquivo>
   ```

   O corpo segue `.github/pull_request_template.md`, com `Closes #<número>` na primeira linha.

4. **Acompanhe o CI** e corrija até ficar verde:

   ```sh
   gh pr checks --watch
   gh run view <id> --log-failed
   ```

5. **Conclua.** Prove cada item de "Pronta quando", tire do rascunho (`gh pr ready`) e chame o `revisor` se a mudança toca motor, moeda, segredo da Arena, conta ou compra.
6. **Merge só com pedido do Paulo:** `gh pr merge --merge`. A issue fecha sozinha, e a branch é apagada.

Mudança pequena de documentação também passa por PR. A issue é dispensável nesse caso.

## Rust só é compilado no CI

Não rode `cargo build`, `check`, `clippy`, `test` nem `run` no PC ou na VPS. No editor, desligue a verificação automática do rust-analyzer: ela também compila.

| Pode rodar local | Por quê |
| --- | --- |
| `cargo fmt` | Só lê e formata o texto |
| `cargo generate-lockfile` e `cargo update` | Só resolvem versões e gravam o `Cargo.lock`. O CI usa `--locked` e falha se ele faltar ou estiver velho |
| `node …` da referência | JavaScript |

Na primeira vez, o `rust-toolchain.toml` faz o rustup baixar a versão fixada.

**O que isso custa:** cada tentativa leva minutos, e não segundos, e um erro de tipo só aparece depois do push. Para gastar menos voltas, rode `cargo fmt` antes de cada push, escreva o teste junto e leia o log inteiro da falha antes de corrigir. O GitHub Actions não é cobrado em repositório público, nos executores comuns.

**O que ainda pede uma máquina local:**

- **Editor do Godot:** abre o projeto com a DLL baixada do CI: `gh run download <id> -n cliente-windows -D app/godot/bin` ([passo a passo](app/README.md)). Falta conferir em um PC.
- **Ver a tela e o celular:** instala-se o pacote feito no CI. A conferir na W1 e na P2. Até lá, o artefato `telas-da-luta` do `CI` mostra a luta desenhada por software.

## O que o CI faz

| Workflow | Quando | O quê |
| --- | --- | --- |
| `CI` | Todo PR, e push em `develop` e `main` | Confere a referência em JavaScript; formatação, clippy e testes de `server/` e `app/rust/`; aceite de 5.000 casos; importa o projeto no Godot, assiste a lutas e compara a vida desenhada com a do arquivo; e o app cria conta, treina e tenta de novo sem rede no servidor de verdade, com um banco vazio e HTTPS |
| `Imagem do servidor` | PR e push na `develop` que mexem em `server/`, e tag `v*` | Constrói a imagem e confere se ela sobe com um banco vazio. Fora de PR, publica no GHCR |
| `Publicação` | PR e push na `develop` que mexem em `publicacao/` | Segue o [roteiro](docs/publicacao.md) em máquinas vazias: atualização, volta de versão, HTTPS com certificado próprio e firewall |
| `Biblioteca do cliente no Windows` | PR que mexe em `app/`, no contrato ou no servidor mínimo | Entrega a DLL e o [servidor mínimo](server/crates/servidor_minimo/README.md) por 14 dias, depois de assistir a lutas com os dois no Godot do Windows, sem janela e em uma janela desenhada por software. As telas ficam no artefato `telas-da-luta-windows` |
| `Servidor público` | PR que mexe em `app/rust/` | O cliente pede sem token ao servidor que está no ar e recebe "não autenticado". Não é exigido no merge |

Cada parte fica parada até o código dela existir. O check exigido para o merge é `verificacao`, que resume os jobs do `CI`. A publicação na VPS é manual, pelo [roteiro](docs/publicacao.md).

## Branches

| Branch | Uso |
| --- | --- |
| `develop` | Padrão. Integração do desenvolvimento |
| `main` | Versões publicadas, com tag |
| `feature/<número>-<código>-<assunto>` | Uma issue, saindo de `develop` |
| `release/<versão>` | Vai para `main` e volta para `develop`, com um PR para cada |
| `hotfix/<número>-<assunto>` | Sai de `main`, com PR para `main` e outro para `develop` |

`main` e `develop` só recebem PR com o CI verde, sem push direto nem force push. Não se exige aprovação, porque o Paulo trabalha sozinho. O merge é sempre com commit de merge.

Antes de cada versão, faça a lista curta de testes manuais em um PC e um celular real (parte 18 da especificação técnica).

## Commits

[Conventional Commits](https://www.conventionalcommits.org/pt-br/) em português, no infinitivo: `tipo(área): o que faz`.

- **Tipos:** `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `ci`, `build`, `chore`.
- **Áreas:** `motor`, `servidor`, `contrato`, `cliente`, `ci`.

## Issues

- **Milestone:** a fase. Sem data.
- **Labels:** um `tipo:`, uma `prioridade:` e pelo menos uma `área:`. A prioridade vem da ordem das fases: alta é a etapa atual, ou o que a destrava; média vai até o APK de teste; baixa vem depois.
- **`aguarda Paulo`:** falta resposta ou ação dele. **`bloqueada`:** impedimento que não é outra issue, explicado em comentário.
- **Regra ou número que falta** vira issue de decisão. Só o Paulo transforma proposta em decisão. Resposta dada ganha uma linha no Histórico de `docs/arquitetura.md`.
- **Critério** só muda com o Paulo. O original está em `doc_dev/`, que não se edita.

## O repositório é público

Nada de segredo, dado pessoal, endereço ou detalhe da VPS em issue, PR, commit, log ou arquivo.
