-- BANCO DE DADOS. PostgreSQL 16. Primeira migração do servidor (fases 4 a 8 do roteiro).
-- Explicação das regras: 4_especificacao_tecnica.md. Códigos das peças: motor_de_batalha.js, mais "m" para o Defletor.
-- Nível do jogador, rank e nível da nave-mãe não são guardados: saem da experiência.

CREATE FUNCTION nivel_por_xp(xp integer) RETURNS smallint LANGUAGE sql IMMUTABLE AS $$
  SELECT (CASE WHEN xp >= 1400 THEN 9 WHEN xp >= 1050 THEN 8 WHEN xp >= 750 THEN 7 WHEN xp >= 520 THEN 6
               WHEN xp >= 340 THEN 5 WHEN xp >= 200 THEN 4 WHEN xp >= 100 THEN 3 WHEN xp >= 40 THEN 2 ELSE 1 END)::smallint
$$;

-- JOGADOR E CONTA

CREATE TABLE jogador (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  apelido         text NOT NULL CHECK (char_length(apelido) BETWEEN 3 AND 16),
  xp              integer NOT NULL DEFAULT 0 CHECK (xp >= 0),
  moedas          integer NOT NULL DEFAULT 40 CHECK (moedas >= 0),
  pontos          integer NOT NULL DEFAULT 1000,             -- pontuação oculta, volta a 1.000 a cada nível
  tema            text NOT NULL DEFAULT 'neb',
  eco             jsonb,                                     -- frota copiada na chegada à missão 18
  situacao        text NOT NULL DEFAULT 'ativo' CHECK (situacao IN ('ativo', 'suspenso')),
  criado_em       timestamptz NOT NULL DEFAULT now(),
  visto_em        timestamptz NOT NULL DEFAULT now(),
  defesas_vistas_em timestamptz NOT NULL DEFAULT now()       -- o relatório de defesa conta a partir daqui
);
CREATE UNIQUE INDEX jogador_apelido ON jogador (lower(apelido));
CREATE INDEX jogador_busca ON jogador (nivel_por_xp(xp), pontos) WHERE situacao = 'ativo';

-- Um aparelho conectado. Guarda só o hash do token: quem ler o banco não consegue entrar em conta alheia.
CREATE TABLE sessao (
  token_hash  bytea PRIMARY KEY CHECK (octet_length(token_hash) = 32),
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  plataforma  text NOT NULL CHECK (plataforma IN ('android', 'steam', 'dev')),
  criada_em   timestamptz NOT NULL DEFAULT now(),
  usada_em    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX sessao_jogador ON sessao (jogador_id);

-- Conta da loja ligada ao jogador, para recuperar o progresso se o aparelho for perdido.
CREATE TABLE identidade (
  provedor    text NOT NULL CHECK (provedor IN ('google', 'steam')),
  externo_id  text NOT NULL,
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  ligada_em   timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (provedor, externo_id),
  UNIQUE (jogador_id, provedor)
);

-- Código de uso único, válido por 10 minutos, para usar a mesma conta em outro aparelho.
CREATE TABLE codigo_vinculo (
  codigo_hash  bytea PRIMARY KEY CHECK (octet_length(codigo_hash) = 32),
  jogador_id   uuid NOT NULL UNIQUE REFERENCES jogador ON DELETE CASCADE,
  expira_em    timestamptz NOT NULL
);

-- PEÇAS E FORMAÇÃO

CREATE TABLE modelo_jogador (
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  peca        text NOT NULL CHECK (peca IN ('fi','si','ni','fc','sc','nc','fa','sa','na',
                                            'br','bo','bg','ha','al','am','ab','be','m')),
  nivel       smallint NOT NULL DEFAULT 1 CHECK (nivel BETWEEN 1 AND 3),
  atributos   text NOT NULL DEFAULT '',   -- só naves: uma letra por nível, a primeira é a arma principal. Ex.: 'Lmb'
  PRIMARY KEY (jogador_id, peca),
  CHECK (CASE WHEN peca IN ('fi','si','ni','fc','sc','nc','fa','sa','na')
              THEN atributos ~ '^[LMB][LMBlmb]{0,2}$' AND atributos !~ '(.).*\1' AND length(atributos) <= nivel
              ELSE atributos = '' END)
);

-- Até 3 formações por rank: 0 Bronze, 1 Prata, 2 Ouro. Só a ativa ataca e defende. O servidor valida as regras de montagem antes de gravar.
-- naves: [{"p":"fc","q":"C1F","d":true}]   modulos: ["al","br"]
CREATE TABLE formacao (
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  rank        smallint NOT NULL CHECK (rank BETWEEN 0 AND 2),
  vaga        smallint NOT NULL DEFAULT 1 CHECK (vaga BETWEEN 1 AND 3),
  ativa       boolean NOT NULL DEFAULT false,
  naves       jsonb NOT NULL CHECK (jsonb_typeof(naves) = 'array'),
  modulos     jsonb NOT NULL CHECK (jsonb_typeof(modulos) = 'array'),
  completa    boolean NOT NULL DEFAULT false,   -- só formação completa e válida pode ser sorteada como rival
  nivel_medio numeric(4,3) NOT NULL DEFAULT 1,  -- média dos modelos usados. Refazer ao salvar e ao subir uma peça
  salva_em    timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (jogador_id, rank, vaga)
);
CREATE UNIQUE INDEX formacao_uma_ativa ON formacao (jogador_id, rank) WHERE ativa;

-- Desafio por código: um código por jogador. Gerar outro troca o anterior.
CREATE TABLE codigo_desafio (
  codigo      text PRIMARY KEY CHECK (codigo ~ '^[A-Z0-9]{8}$'),
  jogador_id  uuid NOT NULL UNIQUE REFERENCES jogador ON DELETE CASCADE,
  criado_em   timestamptz NOT NULL DEFAULT now()
);

-- PROGRESSO. A primeira vitória paga o prêmio. Textos e frotas: campanha_e_academia.json.

CREATE TABLE licao_feita (
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  licao       smallint NOT NULL CHECK (licao BETWEEN 1 AND 6),
  feita_em    timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (jogador_id, licao)
);

CREATE TABLE missao_feita (
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  missao      smallint NOT NULL CHECK (missao BETWEEN 1 AND 18),
  estrelas    smallint NOT NULL CHECK (estrelas BETWEEN 1 AND 3),   -- a melhor marca
  feita_em    timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (jogador_id, missao)
);

-- BATALHA

-- Cada mudança de número ou regra do motor cria uma versão. As antigas continuam no servidor para os replays.
CREATE TABLE motor_versao (
  versao      integer PRIMARY KEY,
  constantes  jsonb NOT NULL,
  ativa       boolean NOT NULL DEFAULT false,
  criada_em   timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX motor_uma_ativa ON motor_versao (ativa) WHERE ativa;

-- Rivais do computador: uma semente e a pontuação dela, medida no simulador.
CREATE TABLE time_computador (
  id      integer PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
  nivel   smallint NOT NULL CHECK (nivel BETWEEN 1 AND 9),
  semente bigint NOT NULL,
  pontos  integer NOT NULL,
  UNIQUE (nivel, semente)
);

CREATE TABLE batalha (
  id             uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  tipo           text NOT NULL CHECK (tipo IN ('premio', 'treino', 'amistoso', 'licao', 'missao')),
  chave          uuid NOT NULL,                                  -- enviada pelo jogo: repetir o pedido não repete a luta
  atacante_id    uuid REFERENCES jogador ON DELETE CASCADE,
  defensor_id    uuid REFERENCES jogador ON DELETE SET NULL,     -- quem apaga a conta some do histórico alheio
  computador_id  integer REFERENCES time_computador,
  nivel          smallint NOT NULL CHECK (nivel BETWEEN 1 AND 9),
  time_a         jsonb NOT NULL,                                 -- entrada exata do motor, na ordem usada
  time_b         jsonb NOT NULL,
  motor          integer NOT NULL REFERENCES motor_versao,
  condicao       text CHECK (condicao IN ('tempestade', 'vazio', 'radiacao')), -- só no nível 9. Vazio: sem condição
  resultado      smallint NOT NULL CHECK (resultado IN (0, 1, 2)), -- 0 atacante, 1 defensor, 2 empate
  passos         smallint NOT NULL CHECK (passos BETWEEN 1 AND 600),
  xp_ganho       smallint NOT NULL DEFAULT 0,
  moedas_ganhas  smallint NOT NULL DEFAULT 0,
  dia            date NOT NULL,                                  -- dia no horário de Brasília
  criada_em      timestamptz NOT NULL DEFAULT now(),
  UNIQUE (atacante_id, chave),
  CHECK (NOT (defensor_id IS NOT NULL AND computador_id IS NOT NULL)),
  CHECK (atacante_id IS DISTINCT FROM defensor_id OR atacante_id IS NULL),
  CHECK (tipo NOT IN ('treino', 'amistoso') OR (xp_ganho = 0 AND moedas_ganhas = 0))
);
CREATE INDEX batalha_dia ON batalha (atacante_id, dia) WHERE tipo = 'premio';
CREATE INDEX batalha_recente ON batalha (atacante_id, criada_em DESC);
CREATE INDEX batalha_defesa ON batalha (defensor_id, criada_em DESC) WHERE defensor_id IS NOT NULL;

-- Toda entrada e saída de moeda. A soma precisa bater com jogador.moedas.
CREATE TABLE movimento_moedas (
  id          bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  valor       integer NOT NULL CHECK (valor <> 0),
  motivo      text NOT NULL CHECK (motivo IN ('inicio', 'batalha', 'licao', 'missao', 'liberar', 'subir', 'correcao')),
  referencia  text NOT NULL,                                     -- id da batalha, número da lição ou missão, ou peça e nível
  criado_em   timestamptz NOT NULL DEFAULT now(),
  UNIQUE (jogador_id, motivo, referencia)
);

-- CLASSIFICAÇÃO MENSAL, só para o nível 9

CREATE TABLE temporada (
  inicio    date PRIMARY KEY CHECK (extract(day FROM inicio) = 1),
  condicao  text CHECK (condicao IN ('tempestade', 'vazio', 'radiacao'))
);

CREATE TABLE classificacao (
  temporada   date NOT NULL REFERENCES temporada,
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  pontos      integer NOT NULL DEFAULT 1000,
  lutas       integer NOT NULL DEFAULT 0,
  PRIMARY KEY (temporada, jogador_id)
);
CREATE INDEX classificacao_ordem ON classificacao (temporada, pontos DESC);

CREATE TABLE emblema_jogador (
  jogador_id  uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  emblema     text NOT NULL,
  ganho_em    timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (jogador_id, emblema)
);

-- LOJA. Só aparência: nada aqui muda moeda, experiência ou peça.

CREATE TABLE compra (
  id            uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  jogador_id    uuid REFERENCES jogador ON DELETE SET NULL,
  loja          text NOT NULL CHECK (loja IN ('google', 'steam')),
  comprovante   text NOT NULL,                                   -- purchaseToken do Google ou orderid da Steam
  item          text NOT NULL,
  estado        text NOT NULL CHECK (estado IN ('iniciada', 'pendente', 'paga', 'devolvida', 'cancelada')),
  criada_em     timestamptz NOT NULL DEFAULT now(),
  atualizada_em timestamptz NOT NULL DEFAULT now(),
  UNIQUE (loja, comprovante)
);
CREATE INDEX compra_jogador ON compra (jogador_id);

-- O que o jogador pode usar sai das compras pagas. Devolveu, perdeu o acesso.
CREATE VIEW item_do_jogador AS
  SELECT DISTINCT jogador_id, item FROM compra WHERE estado = 'paga' AND jogador_id IS NOT NULL;

-- MODERAÇÃO DE APELIDO

CREATE TABLE denuncia (
  id            bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
  autor_id      uuid REFERENCES jogador ON DELETE SET NULL,
  alvo_id       uuid NOT NULL REFERENCES jogador ON DELETE CASCADE,
  apelido       text NOT NULL,
  situacao      text NOT NULL DEFAULT 'aberta' CHECK (situacao IN ('aberta', 'aceita', 'recusada')),
  criada_em     timestamptz NOT NULL DEFAULT now(),
  UNIQUE (autor_id, alvo_id, apelido)
);
