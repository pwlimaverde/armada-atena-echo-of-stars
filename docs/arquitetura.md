# Arquitetura

Este arquivo manda em pilha, comunicação e estrutura. As regras do jogo continuam em `doc_dev/`; os números da batalha, na [referência viva](../server/crates/motor/referencia/).

```
app/  (Windows e Android)                       server/  (um programa em Rust)
┌─────────────────────────────┐                ┌──────────────────────────────┐
│ godot/  cenas, efeitos,     │                │ api       valida, escolhe    │
│         sons, telas         │  gRPC, HTTP/2  │           rival, paga        │
│   ▲ sinais   │ intenções    │     e TLS      │   │ chama                    │
│   │          ▼              │ ─────────────► │   ▼                          │
│ rust/ cliente_godot (gdext) │ ◄───────────── │ motor     calcula a luta     │
│       cliente_nucleo        │   eventos da   └───────┬──────────────┬───────┘
└──────────────┬──────────────┘   luta pronta          │              │
               │                                 PostgreSQL 16   Google e Steam
               └── contrato (Protobuf) ◄── o mesmo crate nos dois lados
```

O app monta e desenha. Quem valida, calcula, sorteia o rival e paga é o servidor.

## Pilha

Versões conferidas em 30/12/2026. Fixe-as na criação do projeto e atualize só de propósito.

| Parte | Escolha | Por quê |
| --- | --- | --- |
| Motor de batalha | Rust puro, `f64` | Determinístico, igual ao JavaScript de referência |
| Servidor | Rust, tokio, axum 0.8 e tonic 0.14 | gRPC e as poucas páginas HTTP no mesmo programa |
| Contrato | Protobuf, com prost e protox | Tipos iguais nos dois lados, sem instalar `protoc` |
| Banco | PostgreSQL 16, sqlx 0.9, sem ORM | SQL direto, conferido na compilação |
| Registros | tracing | Um registro por pedido, com código de rastreio |
| Cliente, lógica | Rust com gdext 0.5.6 (API 4.7) | O máximo possível em Rust |
| Cliente, imagem | Godot 4.7.2 | Editor visual e exportação para Windows e Android |
| Cliente, apresentação | GDScript | Animação, botões e a ponte com o plugin do Google |
| Entrada do servidor | Caddy | TLS, filtro dos métodos do jogo e repasse em HTTP/2 (`h2c://`) |
| Compilação e testes | GitHub Actions | Rust não é compilado no PC nem na VPS ([fluxo](../CONTRIBUTING.md)) |
| Publicação | Imagem Docker no GHCR | A VPS só baixa a imagem pronta |

- **Godot 4.7.2, e não 4.8:** a 4.7 é a API mais nova que o gdext 0.5.6 cobre. Uma extensão costuma rodar em Godot [igual ou mais novo que a API dela](https://godot-rust.github.io/book/toolchain/compatibility.html), mas a 4.8 não foi testada.
- **O cliente com gdext é uma escolha condicionada.** O suporte a Android é [experimental](https://github.com/godot-rust/gdext), e as tarefas P1 a P3 decidem se ele fica ([critérios](tarefas.md#protótipo-de-validação)).
- **Fora da pilha:** Redis e serviço em Python.

## Pastas

Estrutura de destino. Cada parte nasce na sua tarefa. Em `app/godot/`, falta `montagem/`, da G4.

```
server/
  Cargo.toml              workspace do servidor
  crates/motor/           calcula a luta. Sem rede, banco ou Protobuf
    constantes.json       gerado da referência
    referencia/           motor em JavaScript, simulador e gerador: a referência viva
    testes/               dados de teste gerados da referência
  crates/contrato/        .proto e código gerado. Recursos "servidor" e "cliente"
    proto/armada/v1/
  crates/api/             gRPC, regras do servidor, banco, lojas
    migracoes/            0001_inicial.sql é a 0001.sql da referência. 0002 e 0003: times do computador e nomes deles, geradas. 0004: lição ou missão da luta. 0005: contagens e índices dos limites que protegem o disco
    testes/               gerador e dados de teste dos times, e conferência de regras.json e da campanha com o protótipo
    dados/                campanha_e_academia.json, cópia do de doc_dev/ embutida no programa
  crates/servidor_minimo/ da P1: entrega uma luta gravada, só nesta máquina. Fora da imagem; será descartado
app/
  rust/
    Cargo.toml            workspace do cliente, separado do servidor
    crates/cliente_nucleo/   rede, sessão, leitor de eventos. Testável sem Godot
    crates/cliente_godot/    camada fina em gdext
  godot/
    project.godot
    autoload/             a ligação única com o servidor
    telas/                uma cena por tela. principal.tscn abre o jogo e troca as telas
    batalha/ montagem/    as peças de cada tela grande
    temas/                interface.tres, a aparência dos controles; depois, os temas visuais
    textos/
    testes/               conferência da luta pelo CI, fora do pacote do jogo
    bin/                  bibliotecas compiladas, fora do Git
publicacao/             Compose, Caddy e publicar.sh. Sem código do jogo
```

- **`contrato` fica em `server/`** porque o servidor é o dono dele. O app o usa por caminho (`path`), e um campo mudado quebra a compilação dos dois lados.
- **São dois workspaces** para que o servidor compile e seja testado sem baixar nem compilar o Godot.
- **O app nunca depende de `motor`.** Assim, não há como calcular resultado no cliente.
- **`app/rust` fica ao lado de `app/godot`,** como o [guia do gdext](https://godot-rust.github.io/book/intro/hello-world.html) recomenda. Para exportar, a biblioteca precisa estar dentro do projeto Godot: o roteiro de compilação a copia para `app/godot/bin/`.

## Comunicação

**gRPC sobre HTTP/2, com TLS e Protobuf.** Uma conexão só, reaproveitada, atende vários pedidos ao mesmo tempo.

| Opção | Decisão | Motivo |
| --- | --- | --- |
| gRPC com tonic | **Escolhida** | Os dois lados são Rust, então não há a limitação do Godot, que só fala HTTP/1.1. |
| ConnectRPC | Plano B | Aceita JSON em HTTP/1.1, o que só interessa se o cliente voltar a ser GDScript |
| WebSocket | Não | Não acelera pedido e resposta, e obriga a refazer reconexão e correlação à mão |
| HTTP/3, QUIC, WebTransport | Não agora | Suporte ainda experimental em Rust, sem ganho para um pedido por luta |

- **Tempo real:** nada na versão 1 precisa. Se o PvP ao vivo virar decisão, a primeira opção é o fluxo bidirecional do próprio gRPC, na mesma conexão e no mesmo contrato.
- **Onde está a espera:** na distância até o servidor e na abertura da conexão, não no formato. O motor de referência leva de 1 a 2,3 ms por luta. Servidor próximo e conexão aberta rendem mais que trocar de protocolo.

### Regras do contrato

- **Pacote `armada.v1`.** Só se acrescentam campos: número de campo não muda nem é reaproveitado. O servidor aceita o app antigo por pelo menos 14 dias.
- **Eventos da luta em colunas:** um `repeated` por campo, e não uma mensagem por evento. Comprimidos, ficam em cerca de 2,9 KB, contra 3,3 KB em JSON e 4,0 KB com uma mensagem por evento (mediana de 200 lutas, em simulação). A ordem dos eventos se preserva.
- **Vida e carga em `double`.** A maioria desses valores é quebrada, e `float` os arredondaria para economizar cerca de 0,9 KB por luta.
- **Vida cheia na `Luta`:** a lista `vidas` segue a numeração dos eventos e usa os números da versão do motor da luta. Os eventos só trazem a vida depois de cada mudança.
- **Resumo na `Luta`:** `numeros_a`, `numeros_b`, `momento` e `criterio_do_tempo` saem prontos do servidor, com os números da versão do motor da luta. O app só escolhe o texto: não decide qual foi o momento decisivo.
- **Compressão gzip** na resposta da luta.
- **Identificação:** metadado `authorization: Bearer <token>`, em tudo, menos criar conta e usar código. **Versão do app:** metadado `x-versao`.
- **`chave` por luta:** repetir o pedido devolve a mesma luta, sem pagar de novo. Vale entre `Lutar`, `LutarLicao` e `LutarMissao`: chave já usada devolve a luta dela.
- **Prazo em todo pedido.** Só se repete sozinho o que é leitura ou tem `chave`.

### Das rotas da parte 16 para métodos

A parte 16 de `4_especificacao_tecnica.md` continua valendo em conteúdo: campos, regras e fases. Cada rota vira um método com nome em português, criado na tarefa dela. Exemplo: `POST /v1/batalhas` vira `Lutar`.

| Código da parte 16 | Status gRPC | Caso |
| --- | --- | --- |
| 400 | `INVALID_ARGUMENT` | Pedido malformado |
| 401 | `UNAUTHENTICATED` | Token inválido |
| — | `PERMISSION_DENIED` | Conta suspensa (`conta_suspensa`), em todo método autenticado, menos apagar a conta |
| 409 | `ALREADY_EXISTS` | Apelido em uso |
| 409 | `FAILED_PRECONDITION` | Moedas insuficientes |
| 422 | `FAILED_PRECONDITION` | Formação ou evolução de peça que quebra uma regra |
| — | `FAILED_PRECONDITION` | Acabaram as 10 lutas com prêmio do dia (`premios_do_dia_encerrados`): o app oferece o treino |
| — | `FAILED_PRECONDITION` | Ainda fechado: Arena e treino antes da lição 1 (`arena_fechada`), lição ou missão antes da anterior (`licao_fechada`, `missao_fechada`) e missão acima do nível (`nivel_insuficiente`) |
| — | `FAILED_PRECONDITION` | Luta repetida que o motor novo não refaz igual (`luta_sem_replay`). O prêmio já foi pago |
| 426 | `FAILED_PRECONDITION` | App antigo demais |
| 429 | `RESOURCE_EXHAUSTED` | Pedidos demais (`pedidos_demais`, `lutas_demais`, `contas_demais`) e o teto do dia sem prêmio (`lutas_do_dia_encerradas`) |

O código curto (`encaixes_demais`) vai no metadado `erro`, e a frase para o jogador, na mensagem do status. O app decide pelo `erro`, nunca pelo texto.

**Continuam em HTTP comum,** no mesmo programa: `GET /saude` e a página de apagar a conta, exigida pelo Google.

## Servidor

- **Motor:** `server/crates/motor/referencia/motor_de_batalha.js` é a especificação executável. A original, em `doc_dev/`, só fica guardada. Se o Rust discorda, o Rust está errado.
- **Método fino:** o código gRPC só converte e chama a regra. Regra e SQL não conhecem Protobuf. É isso que permite trocar o transporte sem refazer o resto.
- **Um serviço gRPC só,** `armada.v1.Jogo`. Cada rota da parte 16 vira um método dele.
- **Migrações:** embutidas no programa e aplicadas ao iniciar. O sqlx exige o nome `<versão>_<descrição>.sql` e recusa iniciar se uma migração aplicada mudar, até na quebra de linha: por isso o `.gitattributes` fixa LF nelas.
- **SQL conferido na compilação:** o `query!` lê as tabelas no PostgreSQL temporário do CI, criado pelas migrações. A pasta `.sqlx` não é versionada. O Dockerfile compila sem banco: antes dele, o workflow `Imagem do servidor` roda `cargo check` com `SQLX_OFFLINE_DIR` definida e o banco no ar, e a própria compilação grava a pasta.
- **Imagem:** `ghcr.io/pwlimaverde/armada-atena-servidor`, `linux/amd64`, com as etiquetas `develop`, `sha-<commit>` e, nas versões, o número. Usuário 65532, sem shell: verificação de saúde é um `GET /saude` feito de fora do contêiner. Só é publicada a imagem que subiu com um banco vazio no mesmo job.
- **Publicação:** Compose próprio, com entrada (Caddy), servidor e banco, preso a digest. A versão anterior volta por `publicar.sh voltar`; se a nova mudou as tabelas, ela só inicia com a cópia do banco tirada antes. [Roteiro](publicacao.md).
- **Token:** opaco, de 32 bytes, com só o SHA-256 no banco. Sem JWT: revogar é apagar a linha.
- **Replay:** o banco guarda os dois times, a versão do motor e a condição do mês, não os eventos.

### Configuração

Só por variável de ambiente.

| Variável | Uso |
| --- | --- |
| `DATABASE_URL` | Obrigatória. `postgres://usuario:senha@endereco:porta/banco` |
| `ENDERECO` | Onde escutar. Padrão: `127.0.0.1:8080`, só a própria máquina. A imagem já define `0.0.0.0:8080` |
| `VERSAO_MINIMA` | App mais antigo recebe `versao_antiga`. Três números, como `1.2.3`. Padrão: `0.1.0` |
| `ATRAS_DE_PROXY` | `sim` atrás do Caddy: o endereço do jogador vem do último `x-forwarded-for`. Padrão: `nao`. Sem proxy, `sim` deixa o jogador inventar o endereço |
| `RUST_LOG` | Nível dos registros. Padrão: `info` |

### Limites

| Limite | Valor | Fonte |
| --- | --- | --- |
| Pedidos por conta | 60 por minuto | Parte 18 |
| Lutas por conta | 1 por segundo, somados Arena, treino, lições, missões e campo de provas, que conta uma pelas duas. Repetir a última `chave` é livre, e pedido recusado não ocupa o segundo, a não ser que outro com a mesma `chave` tenha lutado ou esteja em andamento | Parte 18; as exceções são escolha técnica |
| Contas novas por endereço | 5 por dia de Brasília. Em IPv6, por bloco /64 | Parte 18; o bloco é escolha técnica |
| Códigos de outro aparelho errados, por endereço | 5 em 10 minutos. Código certo não conta | Parte 18; contar por endereço é escolha técnica: o código errado não diz de que conta é |
| Aparelhos por conta | 20. Passou, sai o que está parado há mais tempo. Protege o disco | Escolha técnica |
| Contas novas no servidor inteiro | 1.000 por dia de Brasília, contadas no banco | Escolha técnica |
| Pedidos sem conta provada, por endereço | 120 por minuto, somados token desconhecido e conta nova, antes de tocar no banco. Token que já valeu não entra na conta. Aviso no registro, sem o endereço, a cada 30 tokens inválidos | Escolha técnica; substitui em parte a decisão de só avisar |
| Lutas sem prêmio por conta | 500 por dia de Brasília, somados treinos, lições e missões. Protege o disco; não é regra do jogo | Escolha técnica |
| Lutas sem prêmio guardadas | As 100 mais novas de cada conta. As que pagaram ficam para sempre. Chave de luta apagada não é mais reconhecida, e repeti-la seria outra luta sem prêmio | Escolha técnica |
| Lutas calculadas ao mesmo tempo | 2, fora das threads da rede | Escolha técnica |
| Tamanho do pedido | 16 KiB | Escolha técnica |
| Listas de uma formação | 32 naves e 32 módulos, antes das regras do jogo | Escolha técnica |
| Prazo do pedido | 10 s, e a transação é desfeita. Na entrada: 5 s para os cabeçalhos, 10 s para o corpo, 30 s para a resposta e 2 min parada | Escolha técnica |
| Registro | 300 linhas de pedido por minuto; o que passar é só contado. Nome de método que não existe vira `desconhecido` | Escolha técnica |

As contagens por minuto e por endereço ficam na memória: o endereço do jogador não vai para o banco, e reiniciar o servidor zera tudo.

### Pela linha de comando

Com o [grpcurl](https://github.com/fullstorydev/grpcurl) e o servidor no ar, a partir da raiz, em Bash:

```sh
pedir() { grpcurl -plaintext -import-path server/crates/contrato/proto -proto armada/v1/jogo.proto \
  -H 'x-versao: 0.1.0' "${@:2}" 127.0.0.1:8080 "armada.v1.Jogo/$1"; }

pedir CriarConta -d '{"apelido": "Bia Cometa", "plataforma": "PLATAFORMA_DEV"}'
pedir VerEu -H 'authorization: Bearer <token>'
pedir LiberarModelo -H 'authorization: Bearer <token>' -d '{"peca": "fi"}'
pedir VerCampanha -H 'authorization: Bearer <token>'
pedir LutarLicao -H 'authorization: Bearer <token>' \
  -d '{"chave": "<UUID novo>", "licao": 1, "opcao": 1}'     # abre a Arena e o treino
pedir LutarMissao -H 'authorization: Bearer <token>' \
  -d '{"chave": "<UUID novo>", "missao": 1}'
pedir Lutar -H 'authorization: Bearer <token>' \
  -d '{"chave": "<UUID novo>", "tipo": "TIPO_DE_LUTA_PREMIO"}'
pedir Lutar -H 'authorization: Bearer <token>' \
  -d '{"chave": "<UUID novo>", "tipo": "TIPO_DE_LUTA_TREINO", "forca": "FORCA_DO_TREINO_FACIL"}'
```

## Cliente

- **`cliente_nucleo`:** rede, sessão, repetição com a mesma `chave`, leitor de eventos e estado das telas. Não conhece o Godot e é testado com `cargo test`.
- **`cliente_godot`:** expõe o núcleo ao Godot com funções e sinais. A rede roda em threads do tokio, e o resultado volta por canal: objeto do Godot só é tocado na thread principal.
- **GDScript:** recebe sinais e anima. Não fala com o servidor nem guarda regra.
- **Troca de telas:** toda tela herda de `Tela` e pede a troca por sinal; só `Principal` troca, guarda o caminho e atende ao voltar (Esc, botão do Android). O topo e as cinco abas ficam em `principal.tscn`, e a aba recomeça o caminho de volta.
- **Resposta na troca:** `Principal` desliga do `Servidor` a tela que sai. Sem isso, a resposta que chega no mesmo quadro tira o foco da tela nova.
- **Dados no aparelho:** `user://` é a pasta `Armada Atena`, em `%APPDATA%` no Windows. Mudar o nome depois perde o que o jogador guardou.
- **Endereço do servidor:** embutido na compilação. Um `override.cfg` ao lado do executável o troca, para testes ([como](../app/README.md#servidor-e-conta)).
- **Conta:** o token fica em um arquivo de `user://`, só do dono, e nunca vai para o registro.
- **Renderizador:** Mobile também no Windows, para o PC mostrar o mesmo que o celular.
- **Certificados:** o app só confia na autoridade própria do jogo, embutida na compilação, sem as raízes públicas nem as do sistema ([HTTPS](publicacao.md#https-público)).

### Plano B

Se o protótipo reprovar o gdext, o cliente passa a ser Godot só com GDScript, e o servidor troca tonic por ConnectRPC, com os mesmos `.proto`. **Ficam:** motor, regras, banco, contrato, cenas e arte. **Refaz-se:** a borda gRPC e o que existir de `app/rust`. A prova no Android entra no teste 2, depois das tarefas S e de parte das G, e esse custo cresce ([ordem](tarefas.md#ordem)). Bevy foi descartado: seu ponto fraco também é o Android, e não há plugin pronto de compras do Google.

## Lojas

A Steam fica para quando o jogo estiver totalmente desenvolvido; o piloto do Windows é um instalador manual, sem ela. Dinheiro real só compra aparência, e o tema só é entregue depois que o servidor confirma. As chaves ficam no servidor, em variável de ambiente.

| | Steam (Windows) | Google Play (Android) |
| --- | --- | --- |
| No app | Crate `steamworks` 0.13, em Rust | [Plugin oficial do Godot](https://github.com/godot-sdk-integrations/godot-google-play-billing), chamado por GDScript |
| Conta | Ticket do app, validado com [`AuthenticateUserTicket`](https://partner.steamgames.com/doc/features/auth) | A conferir na L9 |
| Compra | O servidor chama `InitTxn`, o jogador aprova na Steam, e o servidor chama `FinalizeTxn` | O app envia o `purchaseToken`, e o servidor confere na API do Google e confirma a entrega |

**A conferir na P3, quando o jogo for para a Steam:** a janela da Steam sobre o jogo com o `steamworks` iniciado pelo gdext. Se não abrir, a alternativa é o GodotSteam.

## O que já foi testado

Em 30/12/2026, em um projeto descartável fora do repositório, com Rust 1.96 no Windows:

- Servidor (tonic, axum e `/saude` na mesma porta) e cliente se falaram em gRPC, sem `protoc` instalado, com gzip, `double` sem perda e erro com acento e metadado `erro`.
- 50 pedidos simultâneos em uma só conexão, com 1.000 eventos cada, terminaram em 7 ms, em release, no mesmo computador.
- Os dois workspaces separados usaram o mesmo `contrato`, e trocar o nome de um campo quebrou a compilação dos dois.
- A biblioteca com gdext, tokio, tonic e TLS compilou para Windows e para Android arm64, onde ficou com 9 MB.

Na P1, no CI: a biblioteca carregou no Godot 4.7.2 do Linux e do Windows, recebeu lutas do servidor mínimo e desenhou a vida final do arquivo. Na G1, o mesmo no Windows com janela, em Vulkan por software (Mesa).

Na G13, no CI: o cliente passou pela entrada publicada, com certificado do `certificado.sh`, e recusou outra autoridade e outro nome.

**Não testado:** a biblioteca em celular. Também faltam servidor ARM, lojas e carga.

## Onde estão os detalhes

| Assunto | Onde, em `doc_dev/planejamento_inicial/docs/` |
| --- | --- |
| Regras do jogo | `1_jogo_e_regras.md` |
| História, modos e telas | `5_historia_modos_e_lobby.md` |
| Motor, servidor, banco, telas, segurança e tarefas | `4_especificacao_tecnica.md` |
| Decisões e equilíbrio | `3_desenvolvimento_e_decisoes.md` |
| Negócio, leis e lojas | `2_negocio_e_mercado.md` |

## Histórico de decisões

| Data | O que mudou |
| --- | --- |
| 30/12/2026 | Paulo definiu o monólito com duas pastas, `server/` (Rust, com o motor) e `app/` (Godot 4). `doc_dev/` passa a ser só referência |
| 30/12/2026 | Paulo fixou servidor único em Rust, o máximo possível em Rust, Steam e Android primeiro, e delegou a escolha da pilha. Definidos: gRPC com tonic, contrato Protobuf compartilhado, e cliente Godot com lógica em Rust (gdext). Caem as recusas de GDExtension e gRPC da parte 10 de `3_desenvolvimento_e_decisoes.md`; Redis e serviço em Python continuam recusados. WebSocket fica fora |
| 30/12/2026 | O cliente com gdext depende do protótipo P1 a P3. Se reprovar, vale o plano B |
| 31/12/2026 | Paulo decidiu que os registros do roteador são de cada máquina. Em `.claude/roteador/`, vão para o Git só a configuração e as regras |
| 31/12/2026 | Paulo definiu a ordem: motor, servidor, Docker na VPS, piloto Windows compatível com a Steam, ajustes e APK Android. As tarefas S e G deixam de esperar a P3. Antecipar só a P2 é recomendação sem resposta |
| 31/12/2026 | Paulo mudou a ordem para três testes: motor e servidor em página web, depois o APK no celular e por último o Windows (#101). O aparelho de teste é um Galaxy S24 Ultra |
| 31/12/2026 | Paulo aprovou a norma de trabalho (`doc_dev/padrao_de_desenvolvimento.md`): `doc_dev/` guarda padrões e planejamento, `docs/` o que foi implementado, e o agente mescla com critério provado, CI verde e revisor onde exigido; tag, versão e publicação continuam só com ele |
| 31/12/2026 | Paulo decidiu que o Rust não é compilado no PC nem na VPS, só no GitHub Actions, e que o trabalho é organizado em issues e PRs, igual em qualquer máquina |
| 31/12/2026 | Por delegação do Paulo (DEC5), a referência viva do motor fica em server/crates/motor/referencia/, com os números do jogo exportados para constantes.json; dimensões do mapa e folga 1e-9 são constantes técnicas, no código; doc_dev/ guarda a original |
| 31/12/2026 | Na S1, por delegação do Paulo: um serviço gRPC só, `armada.v1.Jogo`; migração aplicada ao iniciar o servidor; e o `query!` conferido no PostgreSQL do CI, sem versionar `.sqlx` |
| 31/12/2026 | Na S2, por delegação do Paulo: números que o motor não usa ficam em `server/crates/api/regras.json`; a arma inicial das naves e a primeira formação seguem o protótipo 12, porque os textos não dizem; e os limites de pedidos e contas ficam na memória do servidor |
| 31/12/2026 | Por delegação do Paulo, conta suspensa recebe `conta_suspensa` em todo método autenticado, menos apagar a conta; token inválido gera aviso no registro, sem bloqueio; `visto_em` e `usada_em` são gravados no máximo 1 vez por hora; e `VERSAO_MINIMA` começa em 0.1.0 |
| 31/12/2026 | Por delegação do Paulo, o apelido tem de 3 a 16 caracteres, só com A–Z, a–z, 0–9, letras de U+00C0 a U+00FF (sem × e ÷), espaço, `-`, `_` e `'`, e ao menos 3 letras ou números |
| 31/12/2026 | Por delegação do Paulo, as regras de conta que não saem do motor ficam em `server/crates/api/regras.json`, como exceção a `constantes.json`. Armas e formação iniciais confirmadas como no protótipo 12 |
| 31/12/2026 | Na S3, por delegação do Paulo: a nave liberada vem com laser; subir uma nave exige o atributo novo no mesmo pedido, para não invalidar formação; repetir liberar ou subir não cobra de novo; e pular nível é recusado |
| 31/12/2026 | Na S4, por delegação do Paulo: a formação segue os limites do menor entre o nível do jogador e o último nível do rank dela (rank × 3 + 3); incompleta pode ser salva e continuar ativa, mas não luta; rank futuro é recusado; e, no nível médio, peça repetida pesa uma vez |
| 31/12/2026 | Na S5, por delegação do Paulo: os 540 times do computador são as sementes e os pontos do protótipo 12 (`SEM`), gravados por migração gerada, e a frota é montada na hora pela regra dele (`frota`), com um nível por modelo, e não pelo simulador |
| 31/12/2026 | Na S6, por delegação do Paulo: a 11ª luta com prêmio do dia é recusada, e o app pede treino; repetir a `chave` devolve a luta guardada, mesmo com outro tipo no pedido, e repetir a última é livre na regra de 1 luta por segundo; o time do treino varia em volta da posição da força, e o nome e o tema dos times vêm do protótipo 12 (`sparring` e `robo`); e a versão do motor é gravada na primeira luta depois de o servidor iniciar |
| 31/12/2026 | Na S6, por delegação do Paulo: até a R4 criar a classificação, a pontuação do nível 9 fica em `jogador.pontos`, já com a conta do nível 9. Jogador real como rival, com a faixa de 0,25 e o prazo de 7 dias, fica para a R2, como na parte 19 |
| 31/12/2026 | Na S7, por delegação do Paulo: a lição 1 abre a Arena e o treino também no servidor (`arena_fechada`); lição e missão ficam em `batalha`, com o número em `etapa`; a chegada à missão 18 é a primeira `VerCampanha` com ela aberta e a formação do Ouro completa, ou a primeira luta, se vier antes; e luta recusada deixa de ocupar o segundo da conta |
| 31/12/2026 | Na S7, por delegação do Paulo: `Luta` ganha `estrelas`; nome e tema do rival das lições e missões vêm do protótipo 12, e o nível dele é o mínimo da missão, ou 1 na lição; e a campanha é embutida no programa, com a resposta certa sempre em primeiro lugar, para o app embaralhar |
| 31/12/2026 | Na D2, por delegação do Paulo: a imagem final é a distroless `cc-debian12`, sem root e sem shell; `.sqlx` é gerada no CI a cada imagem e continua fora do Git; e a imagem é construída em todo PR que mexe em `server/` |
| 31/12/2026 | Na D3, por delegação do Paulo: os arquivos de publicação ficam em `publicacao/`; o jogo escuta só em `127.0.0.1` até o Paulo autorizar uma porta pública; o certificado será por DNS, com o módulo do DuckDNS no Caddy, sem depender das portas 80 e 443; e o jogo é o primeiro a cair se faltar memória |
| 31/12/2026 | Na P1, por delegação do Paulo: `Luta` ganha `vidas`, a vida cheia de cada peça, para o app desenhar sem guardar número do jogo; e o servidor mínimo é um crate à parte, com o mesmo método `Lutar`, preso a `127.0.0.1` e fora da imagem publicada |
| 31/12/2026 | Na P1, por delegação do Paulo: o endereço do servidor fica nas configurações do projeto Godot, trocável por `override.cfg`; o renderizador é o Mobile também no Windows; o TLS do app usa o `ring`; e o pedido com `chave` é repetido sozinho até 3 vezes, com 12 s cada, quando a rede falha |
| 31/12/2026 | Na G1, por delegação do Paulo: as telas trocam por sinal, em uma cena principal, sem autoload novo; a aparência comum dos controles fica em um tema do Godot; os dados do jogador ficam na pasta própria `Armada Atena`, para o instalador e as versões seguintes acharem; e a tela de início é provisória, até a G7 e a G12 |
| 31/12/2026 | Na G2, por delegação do Paulo: "o ícone do Hangar aceso" é um anel com o nome na nave-mãe, da queda até a volta; e quem diz que a nave-mãe ficou exposta é o `cliente_nucleo`, ao ler a destruição da última nave, sem mudar o contrato |
| 31/12/2026 | Paulo decidiu usar por enquanto um domínio que já tem, até criar o definitivo, e aprovou o plano (ainda não implementado): o piloto usa um subdomínio dele, na porta 8443, atendida só pela entrada do jogo; HTTPS com certificado de autoridade própria, com a chave só na máquina que publica, que o app fixa; o proxy e o DNS que já existem não são tocados; o endereço e o certificado entram na compilação por secret do GitHub Actions; e o DuckDNS e o certificado por DNS foram descartados (DEC2) |
| 31/12/2026 | Paulo decidiu que o piloto é um executável para instalar à mão no Windows, sem Steam por agora. A Steam fica para quando o jogo estiver totalmente desenvolvido: deixa de ser exigida na W1, e o critério 7 da P3, a PRO3, a L6 e a L7 ficam para depois |
| 31/12/2026 | Na R1, por delegação do Paulo: no lugar do DuckDNS, o HTTPS usa uma autoridade própria, criada na VPS e restrita ao nome do jogo, com certificado de 90 dias, na porta 8443 e só em IPv4. O domínio não entra no repositório nem no registro do CI |
| 31/12/2026 | Na R1, por delegação do Paulo, tetos técnicos para o jogo não encher o disco que divide com outros sistemas: 500 lutas sem prêmio por conta por dia, 100 delas guardadas, 1.000 contas novas por dia no servidor e 15 GB livres para copiar ou publicar. Pedido sem conta provada passa a ter limite por endereço |
| 31/12/2026 | Na R1, por delegação do Paulo: o servidor usa o banco sem superpoder (`armada_api`), e a luta é calculada fora das threads da rede. Paulo autorizou regras de firewall só para a rede do jogo: a entrada não abre conexão com ninguém |
| 31/12/2026 | Na R1, por delegação do Paulo: o piloto não tem autoridade reserva, e trocar a autoridade exige um instalador novo; a manutenção diária, com cópia do banco, roda por um arquivo próprio em `/etc/cron.d`; e o endereço e o certificado público da autoridade vão para o app pelos secrets `ENDERECO_DO_SERVIDOR` e `CERTIFICADO_DA_AUTORIDADE` |
| 31/12/2026 | Na G13, por delegação do Paulo: em HTTPS, o app só aceita a autoridade embutida, e as raízes públicas saem dele; o endereço local, para testes, vale mais que o embutido e usa outro arquivo de conta; o token fica em arquivo só do dono, em `user://`; e token recusado leva a criar outra conta, sem apagar a antiga antes |
| 31/12/2026 | Na G4, por delegação do Paulo: `Eu` ganha `limites`, um por rank alcançado, e `limites_dos_modulos`, para o app não guardar número do jogo; a montagem recusa na hora o que não cabe, com o código que o servidor daria; e a mudança por salvar fica na memória do app, por vaga |
| 31/12/2026 | Na G5, por delegação do Paulo: `Eu` ganha `pecas`, com as 18 peças, o custo de cada nível e os atributos possíveis, para o app não guardar custo; a evolução é uma tela própria, aberta pela Frota; e tocar em uma arma que a nave já usa em outro nível troca as duas de lugar, como no protótipo |
| 31/12/2026 | Na G6, por delegação do Paulo: `Luta` ganha os números de cada lado, o momento decisivo e o critério do tempo, para o app montar a frase do protótipo sem guardar número do jogo. Repetir a `chave` refaz tudo com os números da versão da luta |
| 31/12/2026 | Na G7, por delegação do Paulo: a história da abertura fica nos textos do app, porque o servidor só a envia a quem já tem conta, e um teste confere que é a mesma; o app sabe que falta a lição 1 pela conta de nível 1 sem experiência, sem chamar `VerCampanha` ao abrir; a luta da lição começa sem apresentar o rival; e as respostas são embaralhadas uma vez por abertura do jogo |
| 31/12/2026 | Na G8, por delegação do Paulo: o tema Nebulosa é todo feito por código (céu por shader, malhas e sons), sem arquivo de terceiro e sem custo. Ele entra antes da medida da RQ01 em celular, porque o Android ficou por último: modelos de arte final continuam esperando a A1. Som e clarões reduzidos (RQ06) são botões da primeira tela até existir a tela de Ajustes, e a escolha fica no aparelho |
| 31/12/2026 | Na G9, por delegação do Paulo: as 5 tentativas do código contam por endereço, em 10 minutos, porque o código errado não aponta a conta; o código não usa I, O, 0 e 1, que se confundem; entrar em outro aparelho não desconecta os demais; e a conta guarda até 20 aparelhos |
| 31/12/2026 | Na G9, por delegação do Paulo: trazer uma conta por código passa por cima da que está no aparelho, e por isso o app pergunta antes, com "Manter a conta" já escolhido. O token antigo não fica guardado: para não perder a conta, o jogador a leva antes a outro aparelho |
| 31/12/2026 | Na G10, por delegação do Paulo: `LutarProvas` devolve a luta pedida e a de lados trocados em uma resposta só; não tem `chave`, porque nada fica gravado; e a condição do mês fica de fora até existir no servidor |
| 31/12/2026 | Na G11, por delegação do Paulo: `VerCampanhaPedido` ganha `so_academia`, que traz as lições sem copiar a frota do jogador para o Eco. A cópia acontece só ao abrir a campanha ou lutar a missão 18 |
| 01/01/2027 | Na G12, por delegação do Paulo: `VerCampanhaPedido` ganha `sem_copiar`, para a Base achar o próximo passo sem copiar a frota para o Eco; e `Eu` ganha `xp_do_nivel` e `xp_do_proximo_nivel`, para a barra de experiência não guardar número do jogo |
| 01/01/2027 | Na G12, por delegação do Paulo: com as 18 missões vencidas, o próximo passo é a Arena ou, sem lutas com prêmio, o treino, porque a parte 23 não cobre esse caso; e a barra de abas fica à esquerda com a tela deitada, para não tirar altura das telas |
| 01/01/2027 | Na D5, por delegação do Paulo: o instalador do Windows é feito com o Inno Setup, gratuito, e instala só para o usuário, sem pedir administrador; não é assinado, porque o certificado é pago; o artefato do CI sai cifrado com a senha do secret `SENHA_DO_INSTALADOR`, porque leva o endereço do servidor; e o runtime do Visual C++ vai dentro da biblioteca, para abrir em um PC limpo |
| 01/01/2027 | Na D7, por delegação do Paulo: quem consulta a porta 8443 a cada 5 minutos é o UptimeRobot, no plano gratuito, que aceita uso comercial; falta o Paulo criar a conta. O GitHub Actions consulta de hora em hora, como rede de segurança, e avisa por issue. Uma consulta contínua nele foi recusada, pelo risco com os termos de uso. `/saude` continua só local |
