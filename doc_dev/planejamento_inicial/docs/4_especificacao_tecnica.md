# Especificação técnica

Guia para construir o jogo: o que fazer, em que ordem e como saber que ficou pronto. Escrita em 30/12/2026, para as regras aprovadas até essa data.

- **Parte 13:** Escopo e requisitos.
- **Parte 14:** Arquitetura e repositório.
- **Parte 15:** Motor em Rust.
- **Parte 16:** Servidor, API e banco.
- **Parte 17:** Jogo em Godot.
- **Parte 18:** Segurança, qualidade e operação.
- **Parte 19:** Tarefas, na ordem.
- **Parte 20:** Texto inicial do CLAUDE.md do repositório.

**O que vale em caso de conflito:** as regras do jogo estão nos arquivos 1 e 5, e os números da batalha, em `motor_de_batalha.js`. Este arquivo só diz como construir. Itens marcados com **(padrão)** são escolhas técnicas feitas aqui, que Paulo pode mudar.

---

## Parte 13: Escopo e requisitos

### Versão 1

| Área | Entra | Fica de fora |
| --- | --- | --- |
| Plataformas | Windows (Steam) e Android (Google Play) | iPhone, Linux, navegador |
| Luta | Assíncrona, calculada no servidor | Ao vivo, melhor de 3 |
| Conteúdo | 9 naves, 8 módulos, Defletor, 9 níveis, 3 ranks, 6 lições e 18 missões | Novos capítulos, peças de nível 4 |
| Social | Apelido, histórico, classificação do nível 9, desafio por código | Chat, alianças, lista de amigos |
| Loja | 2 temas e o pacote apoiador | Moeda, sorteio, passe, anúncio |
| Idioma | Português, com os textos em arquivo separado | Outros idiomas, que entram sem mexer no código |

**Regra de escopo:** ideia nova vai para a lista de propostas do arquivo 3 e não entra na fase em andamento. A Supercell conta que o Clash Mini só andou quando a equipe recebeu [limites rígidos](https://www.pocketgamer.biz/supercell-opens-up-on-cancelled-projects-and-the-role-of-failure-in-creativity).

### Requisitos do jogo

| Código | Requisito | Pronto quando |
| --- | --- | --- |
| RF01 | Entrar sem cadastro | Na primeira abertura, o jogador escolhe um apelido e já joga |
| RF02 | Montar a frota | Dá para colocar, mover e tirar naves nos 26 quadrantes, acoplar módulos e defletores, e o contador de encaixes acompanha |
| RF03 | Impedir formação inválida | A tela explica o erro em uma frase, e o servidor recusa a mesma formação |
| RF04 | Evoluir peça | Liberar e subir de nível desconta a moeda uma vez só, mesmo com dois toques |
| RF05 | Trocar atributo | É grátis, a qualquer hora, sem repetir atributo, com arma no nível 1 |
| RF06 | Desafiar | Um toque leva a um rival do mesmo nível, e nenhum jogador volta antes de 3 dias, ou de 7 com 100 ou mais ativos no nível |
| RF07 | Manter o segredo da Arena | Antes da luta, a resposta do servidor não traz nave, posição, arma nem módulo do rival |
| RF08 | Assistir | Luta em 3D com 0,5x, 1x, 2x, pausar e pular |
| RF09 | Entender | O resultado mostra a frase do momento decisivo, os números e a formação rival |
| RF10 | Seguir | "Próximo rival" começa outra luta em um toque |
| RF11 | Limitar o prêmio | A 11ª luta do dia vira treino, sem moeda nem experiência |
| RF12 | Primeira luta guiada | Os três avisos aparecem na hora certa, e a luta repete até a primeira vitória |
| RF13 | Rever lutas | Ataque e defesa ficam no histórico por 30 dias **(padrão)** |
| RF14 | Classificação | No nível 9, mostra a posição, os pontos e os 100 primeiros do mês **(padrão)** |
| RF15 | Usar em dois aparelhos | Um código de uso único leva a conta do PC para o celular e vice-versa |
| RF16 | Comprar tema | O tema aparece depois que o servidor confirma a compra na loja |
| RF17 | Apagar a conta | O jogador apaga pelo app e por uma página na internet |
| RF18 | Denunciar apelido | Um toque no perfil do rival registra a denúncia |
| RF19 | Por que este rival | A tela antes da luta mostra o motivo da escolha ou "Time do computador" |
| RF20 | Campo de provas | Duas formações do jogador, do mesmo rank, lutam sem prêmio e sem gastar luta do dia |
| RF21 | Relatório de defesa | Ao abrir o jogo, mostra lutas recebidas e vencidas desde a última visita, uma vez só |
| RF22 | Desafio por código | O amigo digita 8 letras e números e luta sem prêmio. Repetir não muda moeda, experiência nem pontos |
| RF23 | Condição do mês | A tela da classificação mostra a condição atual e a próxima, e o replay usa a condição do dia da luta |
| RF24 | Compromisso público | A frase da parte 05 aparece na loja do jogo |
| RF25 | Base | Mostra um único próximo passo, na ordem da parte 23, e leva a ele em um toque |
| RF26 | Abertura | História, nome e lição 1 em menos de 1 minuto |
| RF27 | Academia | Cada lição paga uma vez, só a resposta certa vence, e errar permite tentar de novo |
| RF28 | Campanha | As missões abrem na ordem e no nível certo, usam a formação do rank do capítulo e pagam uma vez |
| RF29 | Estrelas | Fica guardada a melhor marca, e ela não muda moeda nem experiência |
| RF30 | O Eco | A missão 18 guarda a frota do jogador na chegada e usa sempre a mesma cópia |
| RF31 | Treino | Fácil, Parecido e Difícil, com formação secreta e sem prêmio |

### Requisitos de qualidade **(padrão)**

Metas iniciais, a confirmar em aparelho real:

| Código | Meta |
| --- | --- |
| RQ01 | Batalha a pelo menos 30 quadros por segundo em um Android intermediário de 2022 |
| RQ02 | Pedido de luta respondido em até 500 ms em 95% das vezes, fora o tempo da rede |
| RQ03 | Instalação de até 150 MB no Android |
| RQ04 | Perder a internet no meio da luta não perde o prêmio: ao voltar, o jogo busca o mesmo resultado |
| RQ05 | Toda informação dada por cor também tem símbolo ou texto |
| RQ06 | Botões com pelo menos 48 dp e opção de reduzir clarões e tremor de câmera |
| RQ07 | O motor em Rust repete o JavaScript em 5.000 batalhas, evento por evento |

---

## Parte 14: Arquitetura e repositório

```
Jogo (Godot 4)  --HTTPS e JSON-->  Servidor (Rust)  -->  PostgreSQL 16
 monta e desenha                    valida, sorteia rival,     guarda contas,
 não calcula luta                   calcula luta e paga        lutas e compras
                                        |
                                        +--> Google Play e Steam (confirmar compra)
```

### Repositório único

```
armada-atena/
  CLAUDE.md                 regras para os agentes (parte 20)
  docs/                     os arquivos 1 a 5 deste projeto
  referencia/               motor_de_batalha.js, simulador, gerador de casos e protótipo 12
  motor/                    biblioteca Rust, sem rede nem banco
    constantes.json         gerado por: node gerar_casos_de_teste.js constantes
  servidor/                 API, usa a biblioteca motor/
    migracoes/0001.sql      é o banco_de_dados.sql
    dados/                  campanha_e_academia.json
  jogo/                     projeto Godot
  .github/workflows/        testes automáticos
```

### Tecnologias

| Peça | Escolha | Por quê |
| --- | --- | --- |
| API | axum e tokio **(padrão)** | Combinação comum em Rust, com boa documentação |
| Banco | sqlx, sem ORM **(padrão)** | SQL direto, que Paulo já conhece, conferido na compilação |
| JSON | serde e serde_json | Padrão em Rust |
| Registros | tracing | Um registro por pedido, com código de rastreio |
| Jogo | Godot 4, versão estável do dia em que a fase 5 começar, em GDScript **(padrão)** | Editor e exportação gratuitos. O GDScript é exportado para Android sem etapa extra |
| Arte 3D | Blender, com modelos em `.glb` **(padrão)** | Gratuito, e o Godot importa o formato direto |
| Compra no Android | Plugin [GodotGooglePlayBilling](https://docs.godotengine.org/en/4.6/tutorials/platform/android/android_in_app_purchases.html) | É mantido pelo projeto Godot |
| Steam | Extensão GodotSteam | Confirmar versão e licença no início da fase 8 |

### Ambientes

- **Local:** servidor e banco no computador de Paulo. O PostgreSQL pode subir com Docker Compose **(padrão)**. O jogo aponta para `http://localhost`.
- **Produção:** uma VPS gratuita a partir da fase 6, com HTTPS. O endereço fica em arquivo de configuração, nunca no código.

---

## Parte 15: Motor em Rust

É a primeira peça a construir, porque tudo depende dela. O JavaScript é a referência: se os dois discordam, o Rust está errado.

### Interface

```rust
pub fn simular(k: &Constantes, a: &[Peca], b: &[Peca]) -> Resultado;
pub fn validar(k: &Constantes, nivel: u8, f: &Formacao, m: &Modelos) -> Result<(), ErroMontagem>;
```

- **Sem estado:** não lê relógio, arquivo, rede nem sorteio.
- **Números fora do código:** `Constantes` vem de `constantes.json`. Mudar equilíbrio não exige mexer na lógica. Isso permite começar o motor antes de o teste com pessoas terminar.

### Do quadrante para o motor

| Na tela | No motor |
| --- | --- |
| Setor S, C, I | `z` = 0, 1, 2 |
| Linha F, M, T e coluna 1 a 3 | `s` = linha × 3 + coluna − 1, com F = 0, M = 1, T = 2 |
| C2T, a nave-mãe | `z` = 1, `s` = 7 |
| Módulo | `z` = −1, `s` = 0 |

**A ordem das peças faz parte da entrada**, porque desempata algumas situações. Use sempre: nave-mãe, naves na ordem salva, módulos na ordem salva.

### Eventos

Cada evento é uma lista `[passo, tipo, ...]`. Um passo vale 0,1 segundo. As peças são numeradas a partir de 0: nave-mãe e naves do lado A, depois as do lado B. Módulos não entram na conta.

| Tipo | Campos | Significa |
| --- | --- | --- |
| `m` | peça, célula | Avançou |
| `s` | peça, alvo, arma | Atirou. Arma: L, M, B ou T (pulso) |
| `d` | peça, vida | Perdeu vida, e este é o valor que restou |
| `e` | peça, carga | Defletor segurou, e esta é a carga que restou |
| `h` | peça, vida | Oficina consertou |
| `q` | peça | Caiu, mas volta pelo Hangar |
| `r` | peça, vida, célula | Voltou pelo Hangar |
| `x` | peça | Destruída |

### Cuidados ao traduzir

Pontos em que uma tradução "parecida" dá resultado diferente:

1. **Use `f64` em tudo** e mantenha a ordem das multiplicações. Não use `f32`, `mul_add` nem otimização de ponto flutuante. O motor só usa soma, subtração, multiplicação, divisão, mínimo, máximo e módulo. As quatro operações dão [o mesmo resultado em qualquer máquina](https://docs.rs/alice-det-math). Seno e potência não dão, então nunca entram no motor.
2. **Ordem de leitura das peças:** inverte a cada 2 passos, conforme `(t >> 1) % 2`.
3. **Intervalo das armas é número quebrado,** por causa do bônus da Névoa. A sobra passa para o tiro seguinte.
4. **Alvo em empate:** fica o primeiro encontrado, com comparação estrita de vida.
5. **Caminho:** a fila escolhe o primeiro menor custo, por busca simples. Não troque por `BinaryHeap`, que desempata de outro jeito. A ordenação dos vizinhos é estável, e no lado B usa o mapa espelhado.
6. **Tiros do mesmo passo saem juntos:** uma nave que caiu ainda causa e recebe o dano desse passo. A vida fica negativa por dentro, e o evento mostra 0.
7. **Avanços saem no fim da decisão,** antes do dano.
8. **Bomba:** o dano nos vizinhos entra na lista logo depois do tiro principal, na ordem das peças.
9. **Módulo repetido:** ordene do maior para o menor nível. O primeiro vale inteiro, o segundo, metade.
10. **Impressão digital dos eventos:** se usar o campo `soma`, escreva os números como o JavaScript, com a biblioteca `ryu-js`. Para o aceite, basta comparar `ev` já lido como número.

### Teste de aceite

```
node gerar_casos_de_teste.js 5000 > casos.jsonl      # cerca de 70 MB, 10 segundos
cargo test --release motor_igual_ao_javascript
```

- **Comparar:** `win`, `how`, `t` e cada item de `ev`, sem margem de erro.
- **Os 6 primeiros casos** são escritos à mão e cobrem espelho, naves-mãe sozinhas, Hangar dos dois lados, Superdefletor duplo e facções completas.
- **Quando falhar,** o teste mostra o primeiro evento diferente, com o passo e a peça.
- **No repositório** ficam 200 casos. Os 5.000 são gerados na hora e não são guardados.

### Medidas do motor atual

Em JavaScript, no computador de teste, com todas as peças no nível 3:

| Nível do jogador | Eventos por luta | Tamanho em JSON | Comprimido | Tempo de cálculo |
| --- | --- | --- | --- | --- |
| 1 | 397 | 9 KB | 2,2 KB | 1,0 ms |
| 5 | 663 | 15 KB | 3,9 KB | 1,5 ms |
| 9 | 1.038 | 23 KB | 6,4 KB | 2,3 ms |

O cálculo não é gargalo, nem numa VPS pequena. Ative compressão nas respostas.

---

## Parte 16: Servidor, API e banco

### Banco

O arquivo `banco_de_dados.sql` é a primeira migração. Foi executado em PostgreSQL 16. As regras que o próprio banco garante:

- Moeda e experiência nunca negativas.
- Atributo sem repetir, com arma no primeiro lugar, e nunca mais atributos que o nível da peça.
- Treino e amistoso nunca pagam prêmio.
- Só uma formação ativa por rank.
- A mesma compra não é registrada duas vezes.
- Só uma versão do motor ativa.

### Convenções da API **(padrão)**

- **Endereço:** `/v1/...`, em JSON e HTTPS.
- **Identificação:** `Authorization: Bearer <token>`, em tudo, menos criar conta e usar código.
- **Versão do jogo:** cabeçalho `X-Versao`. Versão antiga demais recebe 426, e a tela pede para atualizar.
- **Erro:** `{ "erro": "encaixes_demais", "mensagem": "Sua nave-mãe tem 5 encaixes, e a formação usa 6." }`

| Código HTTP | Quando |
| --- | --- |
| 400 | Pedido malformado |
| 401 | Token inválido |
| 409 | Conflito: apelido em uso ou moedas insuficientes |
| 422 | Formação que quebra uma regra |
| 429 | Pedidos demais |

### Rotas

| Rota | O que faz | Fase |
| --- | --- | --- |
| `POST /v1/contas` | Cria a conta com apelido e devolve o token, uma única vez | 4 |
| `GET /v1/eu` | Nível, experiência, moedas, modelos, formações, lutas com prêmio que restam e temas | 4 |
| `PATCH /v1/eu` | Troca apelido ou tema | 4 |
| `GET /v1/regras` | Constantes do motor ativo, custos e limites por nível | 4 |
| `POST /v1/modelos/{peca}/liberar` | Gasta 30 moedas | 4 |
| `POST /v1/modelos/{peca}/subir` | Gasta 100 ou 250 moedas. O pedido traz o nível desejado | 4 |
| `PUT /v1/modelos/{peca}/atributos` | Troca os atributos | 4 |
| `PUT /v1/formacoes/{rank}/{vaga}` | Valida e salva a formação. Vaga de 1 a 3 | 4 |
| `POST /v1/formacoes/{rank}/{vaga}/ativar` | Escolhe a formação que ataca e defende. Só aceita formação completa | 4 |
| `GET /v1/campanha` | Lições e missões, com textos, frota inimiga das que estão abertas, prêmio e estrelas | 4 |
| `POST /v1/licoes/{n}/lutar` | Recebe a opção escolhida, calcula e paga na primeira vitória | 4 |
| `POST /v1/missoes/{n}/lutar` | Usa a formação ativa do rank do capítulo, calcula e paga na primeira vitória | 4 |
| `POST /v1/provas` | Campo de provas: recebe rank e duas vagas, e devolve a luta sem gravar | 5 |
| `POST /v1/batalhas` | Escolhe o rival, calcula, paga e devolve a luta | 4 |
| `GET /v1/batalhas` | Histórico, com filtro de ataque ou defesa | 6 |
| `GET /v1/batalhas/{id}` | Uma luta com os eventos, só para quem participou | 6 |
| `GET /v1/defesas` | Lutas recebidas e vencidas desde a última visita | 6 |
| `POST /v1/defesas/vistas` | Marca o relatório como visto | 6 |
| `POST /v1/desafios` | Cria ou troca o código de desafio do jogador | 6 |
| `POST /v1/desafios/{codigo}/lutar` | Luta amistosa contra o dono do código | 6 |
| `GET /v1/classificacao` | Os primeiros do mês, a posição do jogador e a condição | 6 |
| `POST /v1/contas/codigo` | Cria o código de uso único, válido por 10 minutos | 5 |
| `POST /v1/contas/entrar` | Troca o código por um token no outro aparelho | 5 |
| `POST /v1/contas/ligar` | Liga a conta ao Google ou à Steam, para recuperar o progresso se o aparelho for perdido | 7 |
| `POST /v1/denuncias` | Denuncia um apelido | 6 |
| `DELETE /v1/eu` | Apaga a conta e os dados | 7 |
| `POST /v1/compras/google` | Confere e entrega a compra do Android | 8 |
| `POST /v1/compras/steam` e `.../{id}/concluir` | Inicia e conclui a compra na Steam | 8 |
| `GET /saude` | Diz se servidor e banco respondem | 4 |

#### Salvar formação

```json
PUT /v1/formacoes/0/1
{ "naves": [ { "p": "fc", "q": "C1F", "d": true }, { "p": "sa", "q": "I3T", "d": false } ],
  "modulos": ["al", "br"] }
```

Atributos e níveis não vão na formação: pertencem ao modelo e valem em todas.

#### Lutar

```json
POST /v1/batalhas
{ "chave": "8d2c...", "tipo": "premio" }

200
{ "id": "...", "motor": 1, "tipo": "premio",
  "rival": { "apelido": "Bia Cometa", "nivel": 2, "nivel_medio": 1.0, "computador": true, "motivo": "computador", "tema": "cin" },
  "time_a": [ ... ], "time_b": [ ... ],
  "resultado": 0, "como": "n", "passos": 274, "eventos": [ ... ],
  "ganhou": { "xp": 20, "moedas": 30 },
  "eu": { "nivel": 2, "xp": 60, "moedas": 70, "lutas_restantes": 7 } }
```

- **`tipo`:** `premio` ou `treino`. O treino leva também `forca`: 0, 1 ou 2. Lição, missão e amistoso têm rotas próprias, com a mesma resposta.
- **`motivo`:** `parecido` ou `computador`. O texto fica no jogo.
- **A formação do rival só existe nesta resposta,** com a luta já decidida. A tela de luta mostra apelido, nível e nível médio antes de começar a animação.
- **`chave`:** o jogo cria uma por luta. Repetir o pedido devolve a mesma luta, sem pagar de novo.

### Regras do servidor

#### Validar a formação

1. Nave-mãe em C2T, colocada pelo servidor. O jogo não a envia.
2. No máximo as naves do nível: 2, 3 ou 5. Para lutar, precisam estar todas.
3. Um de cada modelo de nave e um por quadrante, nunca em C2T.
4. Módulos: até 2 de cada tipo, e 1 Hangar.
5. Módulos mais defletores não passam dos encaixes do nível. Encaixe vazio é permitido.
6. Só modelos que o jogador liberou.
7. Toda nave com todos os atributos do seu nível escolhidos.

#### Escolher o rival

1. Mesmo nível de jogador, com formação ativa e completa no rank atual.
2. Diferença de nível médio das peças de até 0,25.
3. Fora quem o jogador já enfrentou, com prêmio, dentro do prazo:
   - **3 dias,** com menos de 100 jogadores ativos no nível.
   - **7 dias,** com 100 ou mais. Ativo é quem lutou nos últimos 30 dias. O servidor conta uma vez por dia e guarda o número.
4. Entre os que sobram, a pontuação mais próxima, em uma faixa de 150 pontos **(padrão, não testado)**.
5. Se ninguém atender, um time do computador, com peças de nível médio a até 0,1. Entre os que não apareceram nos últimos 3 dias, o de pontuação mais próxima. Se todos apareceram, o mais antigo.

O time do computador sempre aparece identificado como tal. Assim, a faixa de 0,25 nunca precisa ser ampliada.

**Quantidade de times do computador:** 60 por nível, como no protótipo. Em 3 dias são no máximo 30 lutas com prêmio, então não falta rival.

**Os números 100, 3 e 7** ficam na configuração do servidor, para ajustar com dados reais.

#### Academia e campanha

- **Conteúdo:** vem de `campanha_e_academia.json`, lido quando o servidor inicia. Mudar texto ou frota não exige mexer no código.
- **Ordem:** a lição ou missão anterior precisa estar vencida. A missão pede também o nível mínimo do arquivo.
- **Formação da missão:** a ativa do rank do capítulo, com até os encaixes do último nível desse rank que o jogador já alcançou.
- **Prêmio:** só na primeira vitória. A chave primária de `licao_feita` e `missao_feita` impede pagar duas vezes. O pagamento segue a mesma transação da Arena, sem contar no limite do dia.
- **Estrelas:** naves do jogador que não estão vivas no fim. Nenhuma dá 3, uma dá 2, e mais dão 1. Guarde a maior marca.
- **Missão 18:** na primeira visita com a formação completa, copie o time para `jogador.eco`. As tentativas seguintes usam a mesma cópia.
- **Segredo:** aqui não existe. A frota inimiga pode ir antes da luta.

#### Treino contra o computador

| Força | Time | Nível médio das peças |
| --- | --- | --- |
| 0, Fácil | Entre os de menor pontuação | 0,3 abaixo do jogador |
| 1, Parecido | Do meio da lista | Igual |
| 2, Difícil | Entre os de maior pontuação | 0,3 acima, até 3 |

#### Lutas sem prêmio

- **Campo de provas:** as duas formações precisam ser completas e do mesmo rank. Usa os níveis atuais das peças. Não grava em `batalha`.
- **Desafio por código:** os dois lutam com a formação ativa do rank mais baixo entre eles, com a nave-mãe desse rank. Cada um mantém o nível das próprias peças, e a tela avisa quando a diferença média passa de 0,25. Grava como `amistoso`, aparece no histórico dos dois e fica fora do relatório de defesa e do prazo sem repetir.
- **Código próprio:** ninguém enfrenta o próprio código. Para isso existe o campo de provas.

#### Relatório de defesa

Conta as lutas do tipo `premio` em que o jogador foi o defensor, desde `defesas_vistas_em`. A vitória da defesa é `resultado = 1`.

#### Condição do mês

- **Onde vale:** lutas com prêmio e treino do nível 9. No campo de provas do Ouro, o jogador do nível 9 escolhe se liga a condição. Nunca vale no amistoso.
- **Como aplicar:** o servidor troca as constantes antes de chamar o motor. A lógica do motor não muda.

| Condição | Troca |
| --- | --- |
| `tempestade` | `df` e `be` pela metade |
| `vazio` | `AL` = 3 |
| `radiacao` | `ofi` em dobro |

- **Replay:** cada luta guarda a condição usada.
- **Temporada:** uma tarefa cria a linha do mês em `temporada`, com a próxima condição da fila. Enquanto a tarefa R7 não estiver pronta, a condição fica vazia.

#### Pagar a luta

Uma transação só, na ordem:

1. Travar a linha do jogador (`SELECT ... FOR UPDATE`).
2. Se a `chave` já existe, devolver a luta guardada.
3. Contar as lutas `premio` do dia. Com 10, responder que o prêmio acabou.
4. Escolher o rival, montar os dois times com os níveis de agora e simular.
5. Gravar a batalha, somar experiência e moedas, registrar em `movimento_moedas` e ajustar a pontuação.

Testado no PostgreSQL com 40 pedidos ao mesmo tempo para um jogador: 10 foram pagos, os outros recusados ou repetidos, e a soma dos movimentos bateu com o saldo.

#### Pontuação

- **Níveis 1 a 8:** +25 na vitória, −25 na derrota e 0 no empate. Volta a 1.000 ao subir de nível.
- **Nível 9:** `novo = atual + 32 × (resultado − esperado)`, com `esperado = 1 / (1 + 10^((rival − atual) / 400))`. Resultado é 1, 0,5 ou 0. O valor 32 não foi testado com pessoas.
- **Onde fica:** nos níveis 1 a 8, em `jogador.pontos`. No nível 9, em `classificacao`, e a escolha do rival usa esse valor.
- **Quem defende não muda de pontuação,** nem para cima nem para baixo.

#### Detalhes que faltavam nas regras **(padrão)**

- **O dia vira** à meia-noite de Brasília. O mês da classificação também.
- **A primeira luta guiada** é a lição 1. Só o prêmio da lição vale, e ela não conta no limite do dia.
- **Ao mudar de rank,** a primeira formação começa com a cópia da ativa anterior e só entra no sorteio de rivais quando estiver completa.
- **Ao subir uma peça,** o servidor refaz o nível médio de todas as formações que a usam.
- **Nível da peça na defesa:** vale o nível atual do modelo, e não o do dia em que a formação foi salva.

### Versões do motor e replay

- **Mudou número:** nova linha em `motor_versao`. As lutas antigas continuam corretas, porque usam as constantes da versão delas.
- **Mudou a lógica:** as lutas antigas deixam de ter replay, mas o resultado continua no histórico.
- **Não guarde os eventos.** Guarde os dois times e a versão, e refaça a luta quando alguém pedir.

### Compras

O tema só é entregue depois que o servidor confirma na loja.

**Google Play**
1. O jogo compra pelo plugin e envia o `purchaseToken`.
2. O servidor [confere na API do Google e verifica se o token é novo](https://developer.android.com/google/play/billing/billing_best_practices).
3. Grava a compra, libera o tema e confirma a entrega (*acknowledge*) pelo servidor. Sem essa confirmação, o Google devolve o dinheiro após alguns dias. Confirme o prazo atual na fase 8.
4. Compra pendente não libera nada.
5. Uma tarefa diária consulta as compras anuladas e retira o tema.

**Steam**
1. O servidor chama `InitTxn`, e o jogador aprova na janela da Steam.
2. O servidor chama `FinalizeTxn` e só então libera o tema.
3. A chave da Steam [só pode ser usada no servidor](https://partner.steamgames.com/doc/webapi/ISteamMicroTxn).

---

## Parte 17: Jogo em Godot

O protótipo 12 é a referência de tela e de comportamento. O que cada tela mostra está na parte 24.

### Estrutura

```
jogo/
  autoload/   Api.gd (pedidos e repetição), Sessao.gd (token e dados), Regras.gd (constantes do servidor), Sons.gd
  telas/      Abertura, Base, Frota, Campanha, Missao, Treinar, Licao, Batalha, Resultado, Perfil, Loja, Ajustes
  batalha/    LeitorEventos.gd, Nave.tscn, NaveMae.tscn, Tiro.tscn, Camera.gd
  montagem/   Cubo.tscn, PainelPeca.tscn
  temas/      um arquivo de recurso por tema: modelos, cores e fundo
  textos/     pt_BR.csv
```

### Telas

| Tela | O que tem | Vai para |
| --- | --- | --- |
| Abertura | História em três frases e nome de comandante | Lição 1 |
| Base | Próximo passo, frota em 3D, relatório de defesa, Faróis e Arena | Todas as abas, Batalha |
| Frota | Cubo por setor, 3 formações, lista de peças, encaixes usados e painel de evolução | Batalha |
| Campanha | Capítulos, Faróis, missões e estrelas | Missão |
| Missão | História, dica, prêmio e frota inimiga | Batalha, Frota |
| Treinar | Academia, campo de provas, computador e desafio por código | Lição, Batalha |
| Lição | Situação, três respostas e frota rival | Batalha |
| Batalha | Motivo da escolha do rival, luta 3D, tempo, vida das naves-mãe, velocidade e pular | Resultado |
| Resultado | Vitória ou derrota, frase, prêmio, números, formação rival, "Próximo rival" e "Ajustar frota" | Batalha, Frota |
| Perfil | Nome, classificação do nível 9 com a condição do mês, ataques e defesas dos últimos 30 dias, com replay | Batalha, Loja, Ajustes |
| Loja | Temas com prévia girando, preço da loja e o compromisso público | |
| Ajustes | Som, reduzir clarões, código para outro aparelho, apagar conta | |

A barra de navegação tem cinco abas: Base, Frota, Campanha, Treinar e Perfil. Ela some durante a luta. A tela de montagem se chama Frota, para não confundir com o módulo Hangar.

### Do evento para a animação

O leitor avança um relógio em passos (`tempo × velocidade × 10`) e dispara cada evento quando chega a hora. Ele nunca calcula dano nem decide nada.

| Evento | Na tela |
| --- | --- |
| `m` | Desliza até a célula, por até 0,5 s |
| `s` | Laser: feixe curto. Míssil: rastro. Bomba: esfera e onda. Pulso: anel |
| `d` | Barra de vida cai e o casco pisca |
| `e` | Bolha azul acende. Com carga 0, ela estilhaça |
| `h` | Brilho verde discreto |
| `q` | Explode, com o ícone do Hangar aceso |
| `r` | Sai da nave-mãe até a célula, com bolha roxa |
| `x` | Explosão e destroços |

**Nave-mãe exposta:** quando a última nave de um lado cai com `x`, mostrar o aviso e mudar a cor da nave-mãe.

### Posição no espaço

- **Célula para coordenada:** `coluna = c % 5`, `linha = (c % 35) / 5`, `setor = c / 35`, com divisão inteira. Centralize em coluna 2, linha 3 e setor 2.
- **Setor 0 é o de cima.** O cubo de montagem usa os setores de voo 1 a 3 e as colunas 1 a 3.
- **Espaço entre quadrantes:** copie as medidas do protótipo 12.
- **Câmera:** enquadra as naves vivas. Com o celular em pé, mostra a luta mais de cima.

### Sem internet

- Montar funciona sem conexão. A formação fica no aparelho e é enviada quando a internet volta.
- "Desafiar" fica desligado, com o motivo escrito.
- Se a resposta da luta se perder, o jogo repete o pedido com a mesma `chave`.

### Desempenho

- Um material por tema, com malhas repetidas em `MultiMeshInstance3D` para tiros e estrelas.
- Até 12 peças em campo no Ouro. O custo está nas partículas: limite o total e reduza no Android.
- Renderizador Mobile no Android, com o Compatibility como opção para aparelhos antigos.
- Texturas comprimidas em ASTC, com ETC2 como alternativa **(padrão)**.

### Visual e arte **(padrão)**

- **Fundo:** céu procedural, feito por shader, com estrelas e nebulosa em camadas.
- **Escudo:** brilho nas bordas e onda no ponto do impacto.
- **Propulsores:** rastro de luz atrás das naves.
- **Ordem:** formas simples primeiro. A arte final só entra depois de a tarefa G2 atingir a meta RQ01 em um celular real.
- **Modelos feitos por IA:** guarde a origem e a licença de cada um. O plano grátis do Meshy [exige crédito no uso comercial](https://intercom.help/meshy/en/articles/15696428-what-is-included-on-the-free-plan). No Tripo, as páginas se contradizem, então não use o plano grátis sem confirmação. A Steam exige declarar arte de IA vista pelo jogador.

---

## Parte 18: Segurança, qualidade e operação

### Segurança

| Ameaça | Defesa |
| --- | --- |
| Ler a formação do rival antes da luta | Ela não sai do servidor antes de a luta estar decidida e paga |
| Inventar moeda, nível ou vitória | O jogo só envia intenções. O servidor calcula tudo |
| Repetir pedido para ganhar duas vezes | `chave` única e linha travada |
| Muitas contas do mesmo aparelho | Limite de 5 contas novas por dia por endereço **(padrão)**. Conta extra não ajuda a principal, porque não há troca |
| Roubar conta pelo banco | Só o hash SHA-256 do token fica guardado. O token tem 32 bytes sorteados |
| Adivinhar o código de vínculo | 8 letras e números, 10 minutos, 5 tentativas |
| Apelido ofensivo | Lista de palavras, denúncia e troca forçada |
| Excesso de pedidos | 60 por minuto por conta e 1 luta por segundo **(padrão)** |

Senhas do banco e chaves das lojas ficam em variáveis de ambiente, fora do repositório.

### Dados pessoais

- **O jogo guarda:** apelido, progresso, lutas, compras e, se o jogador ligar a conta, o número dela no Google ou na Steam. Não pede nome, e-mail nem telefone.
- **Apagar a conta** remove tudo, menos o comprovante de compra, que fica sem ligação com o jogador. O Google [exige o caminho no app e uma página na internet](https://support.google.com/googleplay/android-developer/answer/13327111?hl=en-GB).
- **Conferir com advogado** o prazo de guarda das compras e as regras do ECA Digital (parte 07).

### Testes

| Camada | O que testa |
| --- | --- |
| Motor | 200 casos a cada mudança, 5.000 antes de cada versão |
| Validação | Um teste para cada uma das 7 regras de montagem |
| Servidor | Limite de 10 lutas, pedido repetido, moeda insuficiente, prazo sem repetir com 99 e com 100 ativos, amistoso sem prêmio, lição e missão pagas uma vez, e segredo da formação na Arena |
| Conteúdo | Em cada lição, só a primeira opção do arquivo vence. As 17 frotas fixas passam na validação |
| Equilíbrio | `simulador_de_equilibrio.js 2000`, contra as metas da parte 09, sempre que um número mudar |
| Jogo | Ler 20 lutas gravadas e conferir se a vida final desenhada é igual à do resultado |
| Manual | Lista curta em um PC e um celular real antes de cada versão |

A cada envio ao GitHub, rodam: formatação, `cargo clippy`, testes do motor e testes do servidor com um PostgreSQL temporário.

### Operação

- **Cópia do banco:** diária, com `pg_dump`, enviada para fora da VPS. Uma restauração testada por mês.
- **Publicar versão:** o servidor novo aceita o jogo antigo por pelo menos 14 dias, por causa do prazo de revisão das lojas.
- **Migração:** só acrescenta. Remover coluna espera a versão seguinte.
- **Aviso de queda:** um verificador gratuito consulta `/saude` a cada 5 minutos.

### O que medir

Tudo sai do banco, sem ferramenta de terceiros nem dado extra do jogador.

| Medida | Referência |
| --- | --- |
| Voltam no dia seguinte | [Mediana do mercado: 22%. Entre os 10% melhores: 40%](https://gameindustrylibrary.com/documents/gameanalytics-mobile-retention-benchmarks-2026) |
| Voltam no 7º dia | Mediana: 4% |
| Voltam no 30º dia | Mediana: 0,7% |
| Lutam de novo depois de perder | Medir na fase 7 e comparar com a versão seguinte |
| Onde param: lição e missão mais avançadas | Uma parada concentrada mostra a missão a corrigir |
| Vitórias por nave, módulo e estilo | Entre 45% e 55% |
| Lutas contra pessoas, e não contra o computador | Quanto maior, melhor |

---

## Parte 19: Tarefas, na ordem

Cada tarefa cabe em uma conversa com o agente. **Pronta** significa: critério cumprido, testes passando e documento atualizado.

### Fase 3: motor

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| M1 | Criar o repositório com a estrutura da parte 14 e os testes automáticos | Um teste vazio passa no GitHub | |
| M2 | Ler `constantes.json` e montar mapa, distâncias e vizinhos | As distâncias entre os 175 quadrantes são iguais às do JavaScript | M1 |
| M3 | Movimento e caminho | O primeiro passo é igual ao do JavaScript em 10.000 situações sorteadas | M2 |
| M4 | Laço da batalha: alvo, tiro, dano, defletor, módulos, Hangar e fim | Os 6 casos escritos à mão passam | M3 |
| M5 | Aceite | 5.000 batalhas idênticas | M4 |
| M6 | Validação da montagem | Os 7 testes de regra passam | M2 |

### Fase 4: servidor

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| S1 | API com `/saude`, banco e migração | Sobe com um comando no PC de Paulo | M1 |
| S2 | Conta, token e `/v1/eu` | Criar conta e consultar funcionam por linha de comando | S1 |
| S3 | Liberar, subir e trocar atributos | Dois pedidos simultâneos cobram uma vez | S2 |
| S4 | Formações: 3 por rank, com uma ativa | Formação inválida recebe 422 com a mensagem certa | S2, M6 |
| S5 | Times do computador: 60 por nível, com pontuação medida | Todos passam na validação | M5, M6 |
| S6 | Lutar e pagar na Arena, e treino com três forças | Passa nos testes de limite, repetição e segredo. RF31 | S3, S4, S5 |
| S7 | Academia e campanha | RF27, RF28, RF29 e RF30 | S6 |

### Fase 5: jogo

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| G1 | Projeto Godot que abre no PC e em um Android real | O mesmo projeto roda nos dois | |
| G2 | Leitor de eventos com formas simples | Desenha uma luta gravada, com a vida final correta | G1, M5 |
| G3 | Câmera, velocidade e pular | Paulo acompanha uma luta de Ouro no celular em pé | G2 |
| G4 | Tela de montagem do cubo | RF02 e RF03 | G1, S4 |
| G5 | Evolução de peças | RF04 e RF05 | G4, S3 |
| G6 | Desafio e resultado, com a frase | RF06, RF07, RF09, RF10 e RF19 | G2, S6 |
| G7 | Abertura e Academia, com a luta guiada | RF12, RF26 e RF27 | G6, S7 |
| G8 | Tema Nebulosa e sons | Paulo aprova o visual | G3 |
| G9 | Código para outro aparelho | RF15 | G5 |
| G10 | Campo de provas e treino | RF20 e RF31 | G4, G6 |
| G11 | Campanha. Até a tarefa L5, usa só o tema Nebulosa | RF28, RF29 e RF30 | G7 |
| G12 | Base e barra de navegação | RF25 | G7, G11 |

### Fase 6: ranking real

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| R1 | Publicar o servidor na VPS, com HTTPS e cópia diária | Uma restauração de teste funciona | S6 |
| R2 | Rivais de verdade no sorteio | Duas pessoas se enfrentam, e o prazo muda de 3 para 7 dias com 100 ativos | R1 |
| R3 | Histórico e replay | RF13 | R2 |
| R4 | Classificação do nível 9 | RF14, com virada de mês testada | R2 |
| R5 | Filtro e denúncia de apelido | RF18 | R1 |
| R6 | Relatório de defesa e desafio por código | RF21 e RF22 | R2 |
| R7 | Condição do mês. Pode ficar para depois do lançamento | RF23, com virada de mês testada | R4 |

### Fases 7 e 8: teste e lançamento

| Código | Tarefa | Pronta quando | Depende de |
| --- | --- | --- | --- |
| L1 | Apagar conta, política de privacidade e página na internet | RF17 | R1 |
| L9 | Ligar a conta ao Google e à Steam | Reinstalar o jogo recupera o progresso | R1 |
| L2 | Teste fechado do Google | 12 pessoas por 14 dias seguidos | G8, G12, L1 |
| L3 | Correções do teste | Nenhum erro que impeça de jogar | L2 |
| L4 | Confirmar o nome Armada Atena: Eco das Estrelas e criar a identidade | Pesquisado no INPI e nas lojas | |
| L5 | Temas Cinturão e Ruínas e pacote apoiador | As peças são reconhecidas na hora, nos três temas | G8 |
| L6 | Compras no Google e na Steam | RF16 e RF24, com devolução testada | L5 |
| L7 | Página da Steam, demonstração e vídeos | Página no ar antes do lançamento | L4 |
| L8 | Lançar | O jogo está público | L3, L6, L7 |

### Riscos técnicos

| Risco | Sinal | O que fazer |
| --- | --- | --- |
| O Rust não repetir o JavaScript | M5 falha em poucos casos | Comparar o primeiro evento diferente e conferir a lista da parte 15 |
| 3D pesado no celular | G2 abaixo de 30 quadros | Testar no aparelho já em G2, com formas simples, antes da arte |
| VPS gratuita sair do ar ou ser cortada | Queda ou aviso do provedor | Cópia fora da VPS e instalação por roteiro, para mudar de provedor |
| Regra mudar depois do teste com pessoas | Resultado da fase 2 | Números ficam em `constantes.json`. Só mudança de lógica refaz trabalho |

---

## Parte 20: Texto inicial do CLAUDE.md

Copie para a raiz do repositório:

```
# Armada Atena: Eco das Estrelas

Em inglês, Armada Atena: Echo of Stars. "Atena" se escreve sem H em todos os idiomas.

Jogo de estratégia espacial, com batalha automática. Servidor em Rust, jogo em Godot 4, PostgreSQL.

## Onde está cada coisa
- docs/1_jogo_e_regras.md: regras do jogo. Manda sobre tudo.
- docs/5_historia_modos_e_lobby.md: modos, história, avanço e telas.
- docs/4_especificacao_tecnica.md: como construir, e a lista de tarefas.
- referencia/motor_de_batalha.js: motor de referência. Se o Rust discorda, o Rust está errado.

## Regras
- Faça uma tarefa por conversa, pelo código (M1, S3, G2). Leia o critério antes de começar.
- Não invente regra nem número do jogo. Faltou algo, pergunte ao Paulo.
- Números do jogo ficam em motor/constantes.json, gerado da referência. Nunca à mão no código.
- O jogo nunca calcula resultado, e o servidor nunca envia a formação do rival da Arena antes da luta.
- Dinheiro real só compra aparência. Recuse código que venda moeda, experiência, peça ou tempo.
- Toda mudança de moeda passa por movimento_moedas, na mesma transação.
- No motor: f64, sem relógio, sem sorteio, sem seno ou potência.
- Não acrescente GDExtension, gRPC, WebSocket, Redis nem serviço em Python. O motivo está na parte 10 do arquivo 3.
- Nomes e textos em português. Textos de tela ficam em jogo/textos.

## Antes de dizer que terminou
- cargo fmt --check && cargo clippy -- -D warnings && cargo test
- Mudou o motor: rode os 5.000 casos.
- Mudou um número: rode o simulador com 2000 e compare com a parte 09.
- Diga o que não foi testado.
```
