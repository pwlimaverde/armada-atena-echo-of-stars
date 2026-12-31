---
paths:
  - "server/**"
  - "app/rust/**"
---

# Regras de Rust

O geral está no `CLAUDE.md`; pilha, pastas e contrato, em `docs/arquitetura.md`.

## Todo código Rust

- Não compile no PC nem na VPS. Local, só `cargo fmt` e `cargo generate-lockfile`; o resto é o CI do PR (`CONTRIBUTING.md`).
- Erro esperado devolve `Result` com tipo próprio. Sem `unwrap`, `expect` ou `panic!` fora de teste.
- Nomes e comentários em português. Comentário só onde o motivo não é óbvio.
- Dependência nova pede motivo e licença. Versões definidas em `[workspace.dependencies]`, e `Cargo.lock` versionado nos dois workspaces.
- `tonic` e `prost` têm a mesma versão nos dois workspaces.
- Não desligue teste nem lint para passar: nada de `#[ignore]` ou `#[allow]` sem motivo escrito ao lado.

## Motor (`server/crates/motor`)

- Sem estado: não lê relógio, arquivo, rede, banco nem sorteio. As constantes entram por parâmetro.
- Só `f64`, com soma, subtração, multiplicação, divisão, mínimo, máximo e módulo, na ordem do JavaScript. Nada de `f32`, `mul_add`, seno ou potência.
- Empate segue a referência: comparação estrita, primeiro encontrado, ordenação estável. Não use `BinaryHeap` no caminho nem percorra `HashMap` onde a ordem importa.
- A ordem das peças é parte da entrada: nave-mãe, naves na ordem salva, módulos na ordem salva.
- Não depende de `contrato` nem de `api`.

## Contrato, API e banco

- Contrato só acrescenta. Código gerado não se edita e não entra em regra nem em SQL.
- Erro sai como status gRPC, com o metadado `erro` e a mensagem para o jogador.
- O cálculo da luta roda fora das threads do tokio, com poucas vagas (`MotorAtivo`). Nenhum trabalho de CPU segura thread do tokio.
- SQL com parâmetros, nunca montado com texto do jogador.
- Migração só acrescenta. Migração já aplicada não se edita.
- Não grave eventos de luta: guarde os dois times, a versão do motor e a condição do mês.
- Log com código de rastreio, sem token, chave ou formação do rival, nem texto escolhido por quem pede.

## Cliente (`app/rust`)

- Nunca dependa de `motor`. O leitor de eventos só repassa o que recebeu.
- `cliente_nucleo` não depende de `godot`. `cliente_godot` só converte e repassa.
- Objeto do Godot só na thread principal: a rede roda no tokio, e o resultado volta por canal, lido em `process`.
- Um canal gRPC por app, reaproveitado, com prazo em todo pedido e reconexão ao voltar do segundo plano.
- Pânico não atravessa para o Godot: devolva erro e emita sinal.
