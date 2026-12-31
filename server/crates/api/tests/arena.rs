//! Lutar na Arena e no treino: limite, repetição, segredo e pagamento.
//!
//! O que depende do relógio chama a regra direto, com a hora por parâmetro. O
//! resto usa o cliente do app.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use api::arena::{self, Forca, Pedido, Tipo};
use api::conta::{self, Apelido, Plataforma};
use api::conteudo::Conteudo;
use api::erro::Erro;
use api::formacoes::{self, Vaga};
use api::luta::{Luta, Recursos, TipoGravado};
use api::motor_ativo::MotorAtivo;
use api::regras::{CONSTANTES, Regras};
use api::servidor::Opcoes;
use cliente::{Cliente, com_token, conectar, conferir_recusa, criar, versionado};
use contrato::v1;
use motor::batalha::Vencedor;
use motor::formacao::Codigo;
use sqlx::PgPool;
use tokio::task::JoinSet;
use tonic::codec::CompressionEncoding;
use tonic::{Code, Status};
use uuid::Uuid;

const HORA: Duration = Duration::from_secs(3600);
const DIA: Duration = Duration::from_secs(24 * 3600);

/// 31/12/2026 ao meio-dia em Brasília.
fn meio_dia() -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(1_798_686_000) + 12 * HORA
}

/// Um jogador novo e o que a regra recebe.
#[derive(Clone)]
struct Cenario {
    banco: PgPool,
    motor: Arc<MotorAtivo>,
    regras: Arc<Regras>,
    conteudo: Arc<Conteudo>,
    jogador: Uuid,
}

impl Cenario {
    async fn novo(banco: &PgPool) -> Self {
        let regras = Regras::embutidas().unwrap();
        let apelido = Apelido::ler("Cometa").unwrap();
        conta::criar(banco, &regras.conta_nova, &apelido, Plataforma::Dev)
            .await
            .unwrap();
        vencer_a_primeira_licao(banco).await;
        Self {
            banco: banco.clone(),
            motor: Arc::new(MotorAtivo::ler(CONSTANTES).unwrap()),
            regras: Arc::new(regras),
            conteudo: Arc::new(Conteudo::embutido().unwrap()),
            jogador: id_de(banco, "Cometa").await,
        }
    }

    async fn lutar(&self, tipo: Tipo, chave: Uuid, agora: SystemTime) -> Result<Luta, Erro> {
        let pedido = Pedido { chave, tipo };
        let recursos = Recursos {
            banco: &self.banco,
            motor: &self.motor,
            regras: &self.regras,
            conteudo: &self.conteudo,
        };
        arena::lutar(recursos, self.jogador, &pedido, agora).await
    }

    async fn premio(&self, agora: SystemTime) -> Result<Luta, Erro> {
        self.lutar(Tipo::Premio, Uuid::new_v4(), agora).await
    }

    async fn treino(&self, forca: Forca, agora: SystemTime) -> Result<Luta, Erro> {
        self.lutar(Tipo::Treino(forca), Uuid::new_v4(), agora).await
    }

    async fn mudar(&self, xp: i32, pontos: i32) {
        sqlx::query!(
            "UPDATE jogador SET xp = $2, pontos = $3 WHERE id = $1",
            self.jogador,
            xp,
            pontos
        )
        .execute(&self.banco)
        .await
        .unwrap();
    }

    async fn situacao(&self) -> Situacao {
        sqlx::query_as!(
            Situacao,
            r#"SELECT xp, moedas, pontos,
                      (SELECT count(*) FROM batalha WHERE atacante_id = $1) AS "lutas!",
                      (SELECT sum(valor) FROM movimento_moedas WHERE jogador_id = $1) AS "movimentos!"
               FROM jogador WHERE id = $1"#,
            self.jogador
        )
        .fetch_one(&self.banco)
        .await
        .unwrap()
    }

    /// O time do computador que a luta enfrentou.
    async fn rival(&self, luta: &Luta) -> i32 {
        sqlx::query_scalar!(
            r#"SELECT computador_id AS "id!" FROM batalha WHERE id = $1"#,
            luta.id
        )
        .fetch_one(&self.banco)
        .await
        .unwrap()
    }

    /// Luta contra o time, gravada por fora, `antes` da hora dada.
    async fn ja_enfrentou(&self, tipo: &str, time: i32, agora: SystemTime, antes: Duration) {
        let versao = self.motor.versao(&self.banco).await.unwrap();
        let quando = agora - antes;
        sqlx::query!(
            "INSERT INTO batalha (tipo, chave, atacante_id, computador_id, nivel, time_a, time_b,
                                  motor, resultado, passos, dia, criada_em)
             VALUES ($1, gen_random_uuid(), $2, $3, 1, '[]', '[]', $4, 0, 1,
                     (to_timestamp($5) AT TIME ZONE 'America/Sao_Paulo')::date, to_timestamp($5))",
            tipo,
            self.jogador,
            time,
            versao,
            api::banco::segundos(quando)
        )
        .execute(&self.banco)
        .await
        .unwrap();
    }

    /// Times do nível 1, do mais perto dos 1.000 pontos ao mais longe.
    async fn mais_proximos(&self) -> Vec<i32> {
        sqlx::query_scalar!(
            "SELECT id FROM time_computador WHERE nivel = 1 ORDER BY abs(pontos - 1000), id"
        )
        .fetch_all(&self.banco)
        .await
        .unwrap()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Situacao {
    xp: i32,
    moedas: i32,
    pontos: i32,
    lutas: i64,
    movimentos: i64,
}

async fn id_de(banco: &PgPool, apelido: &str) -> Uuid {
    sqlx::query_scalar!("SELECT id FROM jogador WHERE apelido = $1", apelido)
        .fetch_one(banco)
        .await
        .unwrap()
}

/// Abre a Arena e o treino para todas as contas, sem lutar nem pagar.
async fn vencer_a_primeira_licao(banco: &PgPool) {
    sqlx::query!(
        "INSERT INTO licao_feita (jogador_id, licao) SELECT id, 1 FROM jogador
         ON CONFLICT DO NOTHING"
    )
    .execute(banco)
    .await
    .unwrap();
}

async fn criar_com_arena(banco: &PgPool, cliente: &mut Cliente, apelido: &str) -> String {
    let token = criar(cliente, apelido).await;
    vencer_a_primeira_licao(banco).await;
    token
}

fn codigo(erro: &Erro) -> &'static str {
    match erro {
        Erro::Recusa { codigo, .. } => codigo,
        outro => panic!("esperava uma recusa, e veio {outro:?}"),
    }
}

fn pedido(chave: Uuid, tipo: v1::TipoDeLuta) -> v1::LutarPedido {
    v1::LutarPedido {
        chave: chave.to_string(),
        tipo: tipo.into(),
        forca: v1::ForcaDoTreino::NaoInformada.into(),
    }
}

/// Nenhum time do computador, por nome ou frota, aparece na recusa.
async fn conferir_segredo(banco: &PgPool, status: &Status) {
    assert!(status.details().is_empty(), "{status:?}");
    let texto = format!("{status:?}");
    let nomes = sqlx::query_scalar!("SELECT DISTINCT apelido FROM time_computador");
    for nome in nomes.fetch_all(banco).await.unwrap() {
        assert!(!texto.contains(&nome), "{nome} em {texto}");
    }
    let extras: Vec<_> = status
        .metadata()
        .keys()
        .map(|chave| format!("{chave:?}"))
        .filter(|chave| chave.contains("rival") || chave.contains("time"))
        .collect();
    assert!(extras.is_empty(), "{extras:?}");
}

// Pagamento

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn cada_resultado_paga_a_regra_e_muda_a_pontuacao(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let mut resultados = BTreeSet::new();
    for i in 0..30 {
        cenario.mudar(0, 1100).await;
        let antes = cenario.situacao().await;

        let agora = meio_dia() + DIA * (i / 10);
        let luta = cenario.premio(agora).await.unwrap();

        // 20 e 30 na vitória; 10 e 10 na derrota ou no empate. Parte 04.
        let (nome, xp, moedas, pontos) = match luta.resultado.vencedor {
            Vencedor::A => ("vitória", 20, 30, 1125),
            Vencedor::B => ("derrota", 10, 10, 1075),
            Vencedor::Empate => ("empate", 10, 10, 1100),
        };
        resultados.insert(nome);
        assert_eq!((luta.ganhou.xp, luta.ganhou.moedas), (xp, moedas), "{nome}");
        let depois = cenario.situacao().await;
        assert_eq!(depois.xp, i32::from(xp), "{nome}");
        assert_eq!(depois.moedas, antes.moedas + i32::from(moedas), "{nome}");
        assert_eq!(depois.pontos, pontos, "{nome}");
        assert_eq!(depois.movimentos, i64::from(depois.moedas));
        assert_eq!((luta.eu.xp, luta.eu.moedas), (depois.xp, depois.moedas));
    }
    println!("resultados vistos: {resultados:?}");
    assert!(resultados.contains("vitória") && resultados.contains("derrota"));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn subir_de_nivel_devolve_a_pontuacao_a_1000(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.mudar(30, 1100).await;

    let luta = cenario.premio(meio_dia()).await.unwrap();

    assert_eq!(luta.eu.nivel, 2);
    // O nível da luta é o de antes do prêmio.
    assert_eq!(luta.rival.nivel, 1);
    assert_eq!(cenario.situacao().await.pontos, 1000);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn rank_novo_copia_a_formacao_e_so_luta_quando_estiver_completa(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.mudar(190, 1000).await;

    let luta = cenario.premio(meio_dia()).await.unwrap();

    assert_eq!(luta.eu.nivel, 4);
    let copias = sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM formacao b JOIN formacao p USING (jogador_id, naves, modulos)
           WHERE b.rank = 0 AND p.rank = 1 AND p.vaga = 1 AND p.ativa AND NOT p.completa"#
    );
    assert_eq!(copias.fetch_one(&banco).await.unwrap(), 1);

    let antes = cenario.situacao().await;
    let recusa = cenario.premio(meio_dia()).await.unwrap_err();
    assert_eq!(codigo(&recusa), "naves_faltando");
    let recusa = cenario.treino(Forca::Facil, meio_dia()).await.unwrap_err();
    assert_eq!(codigo(&recusa), "naves_faltando");
    assert_eq!(cenario.situacao().await, antes);
}

/// Uma luta com prêmio e um treino por nível, com o replay igual ao original.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn todo_nivel_luta_contra_time_do_mesmo_nivel_e_de_pecas_parecidas(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    sqlx::query!(
        "INSERT INTO modelo_jogador (jogador_id, peca, atributos)
         SELECT $1, peca, 'M' FROM UNNEST(ARRAY['fi', 'ni', 'sc']) AS peca",
        cenario.jogador
    )
    .execute(&banco)
    .await
    .unwrap();
    sqlx::query!(
        r#"INSERT INTO formacao (jogador_id, rank, vaga, ativa, completa, modulos, naves)
           SELECT $1, rank, 1, true, true, '["al", "br"]', naves::jsonb
           FROM (VALUES
             (1, '[{"p":"fc","q":"C1F","d":true},{"p":"sa","q":"I3T","d":false},
                   {"p":"si","q":"S1F","d":false}]'),
             (2, '[{"p":"fc","q":"C1F","d":true},{"p":"sa","q":"I3T","d":false},
                   {"p":"si","q":"S1F","d":false},{"p":"fi","q":"S2M","d":false},
                   {"p":"sc","q":"I1F","d":false}]')) AS f (rank, naves)"#,
        cenario.jogador
    )
    .execute(&banco)
    .await
    .unwrap();

    let niveis = [0, 40, 100, 200, 340, 520, 750, 1050, 1400];
    for (nivel, xp) in (1_i16..).zip(niveis) {
        for tipo in [Tipo::Premio, Tipo::Treino(Forca::Parecido)] {
            cenario.mudar(xp, 1000).await;
            let chave = Uuid::new_v4();
            let luta = cenario.lutar(tipo, chave, meio_dia()).await.unwrap();

            assert_eq!(luta.rival.nivel, nivel);
            let naves = |time: &[motor::Peca]| {
                let naves = time.iter().filter(|x| matches!(x.codigo, Codigo::Nave(_)));
                naves.count()
            };
            assert_eq!(naves(&luta.time_a), naves(&luta.time_b), "nível {nivel}");
            let medio = api::time::nivel_medio(&luta.time_a);
            let diferenca = (luta.rival.nivel_medio - medio).abs();
            assert!(diferenca <= 0.1 + 1e-9, "nível {nivel}: {diferenca}");

            let repetida = cenario.lutar(tipo, chave, meio_dia()).await.unwrap();
            assert_eq!(repetida, luta, "nível {nivel}");
        }
    }
}

// Limite

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn decima_primeira_luta_do_dia_nao_paga_e_o_dia_seguinte_libera(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    // 23h59min59s do dia 31, em Brasília.
    let fim_do_dia = meio_dia() + 12 * HORA - Duration::from_secs(1);
    for restam in (0..10).rev() {
        cenario.mudar(0, 1000).await;
        let luta = cenario.premio(fim_do_dia).await.unwrap();
        assert_eq!(luta.eu.lutas_restantes, restam);
    }
    cenario.mudar(0, 1000).await;
    let antes = cenario.situacao().await;

    let recusa = cenario.premio(fim_do_dia).await.unwrap_err();

    assert_eq!(codigo(&recusa), "premios_do_dia_encerrados");
    assert_eq!(cenario.situacao().await, antes);

    // O treino continua livre, sem prêmio.
    let treino = cenario.treino(Forca::Parecido, fim_do_dia).await.unwrap();
    assert_eq!((treino.ganhou.xp, treino.ganhou.moedas), (0, 0));

    let meia_noite = fim_do_dia + Duration::from_secs(1);
    let luta = cenario.premio(meia_noite).await.unwrap();
    assert_eq!(luta.eu.lutas_restantes, 9);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn de_40_pedidos_simultaneos_so_10_sao_pagos(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let mut pedidos = JoinSet::new();
    for _ in 0..40 {
        let cenario = cenario.clone();
        pedidos.spawn(async move { cenario.premio(meio_dia()).await });
    }

    let (mut xp, mut moedas, mut pagas, mut recusadas) = (0, 40, 0, 0);
    while let Some(resposta) = pedidos.join_next().await {
        match resposta.unwrap() {
            Ok(luta) => {
                pagas += 1;
                xp += i32::from(luta.ganhou.xp);
                moedas += i32::from(luta.ganhou.moedas);
            }
            Err(erro) => {
                assert_eq!(codigo(&erro), "premios_do_dia_encerrados");
                recusadas += 1;
            }
        }
    }

    assert_eq!((pagas, recusadas), (10, 30));
    let depois = cenario.situacao().await;
    assert_eq!((depois.xp, depois.moedas, depois.lutas), (xp, moedas, 10));
    assert_eq!(depois.movimentos, i64::from(moedas));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn duas_lutas_no_mesmo_segundo_so_a_primeira_vale(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;
    let mut outro = cliente.clone();
    let lutar = || com_token(pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio), &token);

    let (a, b) = tokio::join!(cliente.lutar(lutar()), outro.lutar(lutar()));

    let recusas: Vec<_> = [a, b].into_iter().filter_map(Result::err).collect();
    assert_eq!(recusas.len(), 1);
    conferir_recusa(&recusas[0], Code::ResourceExhausted, "lutas_demais");
    conferir_segredo(&banco, &recusas[0]).await;
    let lutas = sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM batalha"#);
    assert_eq!(lutas.fetch_one(&banco).await.unwrap(), 1);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn treino_501_do_dia_e_recusado_sem_mexer_na_arena_nem_na_repeticao(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let chave = Uuid::new_v4();
    let tipo = Tipo::Treino(Forca::Facil);
    let primeira = cenario.lutar(tipo, chave, meio_dia()).await.unwrap();
    sqlx::query!("UPDATE jogador SET sem_premio = 499")
        .execute(&banco)
        .await
        .unwrap();
    cenario.treino(Forca::Facil, meio_dia()).await.unwrap();
    let antes = cenario.situacao().await;

    let recusa = cenario.treino(Forca::Facil, meio_dia()).await.unwrap_err();

    assert_eq!(codigo(&recusa), "lutas_do_dia_encerradas");
    assert_eq!(cenario.situacao().await, antes);
    let repetida = cenario.lutar(tipo, chave, meio_dia()).await.unwrap();
    assert_eq!(repetida, primeira);
    cenario.premio(meio_dia()).await.unwrap();

    let meia_noite = meio_dia() + 12 * HORA;
    cenario.treino(Forca::Facil, meia_noite).await.unwrap();
    let hoje = sqlx::query_scalar!("SELECT sem_premio FROM jogador");
    assert_eq!(hoje.fetch_one(&banco).await.unwrap(), 1);
}

/// As 100 mais novas sem prêmio ficam, e as que pagaram também, de qualquer idade.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn luta_sem_premio_antiga_e_apagada_e_a_paga_nunca(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let (velha, paga) = (Uuid::new_v4(), Uuid::new_v4());
    let ontem = meio_dia() - DIA;
    let premiada = cenario.lutar(Tipo::Premio, paga, ontem).await.unwrap();
    let tipo = Tipo::Treino(Forca::Facil);
    cenario.lutar(tipo, velha, ontem).await.unwrap();
    // Uma lição que pagou, uma repetida, mais velhas que tudo, e 98 treinos de hoje.
    sqlx::query!(
        "INSERT INTO batalha (tipo, chave, atacante_id, etapa, nivel, time_a, time_b, motor,
                              resultado, passos, xp_ganho, moedas_ganhas, dia, criada_em)
         SELECT tipo, gen_random_uuid(), $1, etapa, 1, '[]', '[]', 1, 0, 1, ganho, ganho,
                '2026-12-31', to_timestamp($2) - horas * interval '1 hour'
         FROM (VALUES ('licao', 1::smallint, 10::smallint, 99, 1), ('licao', 1, 0, 98, 1),
                      ('treino', NULL, 0, 1, 98)) AS l (tipo, etapa, ganho, horas, vezes),
              generate_series(1, vezes)",
        cenario.jogador,
        api::banco::segundos(meio_dia())
    )
    .execute(&banco)
    .await
    .unwrap();

    let nova = Uuid::new_v4();
    let ultima = cenario.lutar(tipo, nova, meio_dia()).await.unwrap();

    // Saiu só a lição repetida: a 101ª sem prêmio.
    let conta = async || {
        sqlx::query!(
            r#"SELECT count(*) FILTER (WHERE xp_ganho = 0) AS "sem!",
                      count(*) FILTER (WHERE xp_ganho > 0) AS "pagas!",
                      bool_or(chave = $1) AS "velha!" FROM batalha"#,
            velha
        )
        .fetch_one(&banco)
        .await
        .unwrap()
    };
    let depois = conta().await;
    assert_eq!((depois.sem, depois.pagas, depois.velha), (100, 2, true));

    cenario.treino(Forca::Facil, meio_dia()).await.unwrap();
    let depois = conta().await;
    assert_eq!((depois.sem, depois.pagas, depois.velha), (100, 2, false));

    // As chaves que restam ainda devolvem a mesma luta, sem pagar.
    let antes = cenario.situacao().await;
    let repetida = cenario.lutar(tipo, nova, meio_dia()).await.unwrap();
    assert_eq!(repetida.id, ultima.id);
    let repetida = cenario.lutar(tipo, paga, meio_dia()).await.unwrap();
    assert_eq!(
        (repetida.id, repetida.ganhou),
        (premiada.id, premiada.ganhou)
    );
    assert_eq!(cenario.situacao().await, antes);
    // O rival do treino varia pelo total de treinos, e não pelos que restam no banco.
    let treinos = sqlx::query_scalar!("SELECT treinos FROM jogador");
    assert_eq!(treinos.fetch_one(&banco).await.unwrap(), 3);
}

// Repetição

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn repetir_a_chave_devolve_a_mesma_luta_sem_pagar_mesmo_sem_lutas_no_dia(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let chave = Uuid::new_v4();
    let primeira = cenario
        .lutar(Tipo::Premio, chave, meio_dia())
        .await
        .unwrap();
    for _ in 0..9 {
        cenario.mudar(0, 1000).await;
        cenario.premio(meio_dia()).await.unwrap();
    }
    let antes = cenario.situacao().await;

    // Outro tipo com a mesma chave também é repetição: a luta já aconteceu.
    for tipo in [Tipo::Premio, Tipo::Treino(Forca::Facil)] {
        let repetida = cenario.lutar(tipo, chave, meio_dia()).await.unwrap();

        // O placar é o de agora; o resto é idêntico.
        assert_eq!(repetida.eu.lutas_restantes, 0);
        assert_eq!(repetida.eu.moedas, antes.moedas);
        let eu = primeira.eu.clone();
        assert_eq!(Luta { eu, ..repetida }, primeira);
    }
    assert_eq!(cenario.situacao().await, antes);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedidos_simultaneos_com_a_mesma_chave_pagam_uma_vez(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;
    let chave = Uuid::new_v4();
    let mut pedidos = JoinSet::new();
    for _ in 0..20 {
        let mut cliente = cliente.clone();
        let pedido = com_token(pedido(chave, v1::TipoDeLuta::Premio), &token);
        pedidos.spawn(async move { cliente.lutar(pedido).await });
    }

    let mut lutas = Vec::new();
    while let Some(resposta) = pedidos.join_next().await {
        lutas.push(resposta.unwrap().unwrap().into_inner());
    }

    assert_eq!(lutas.len(), 20);
    assert!(lutas.iter().all(|luta| *luta == lutas[0]));
    let ganhou = lutas[0].ganhou.unwrap();
    let pagos = sqlx::query!(
        r#"SELECT count(*) AS "vezes!", sum(valor) AS "valor!" FROM movimento_moedas
           WHERE motivo = 'batalha'"#
    )
    .fetch_one(&banco)
    .await
    .unwrap();
    assert_eq!((pagos.vezes, pagos.valor), (1, i64::from(ganhou.moedas)));
    let eu = cliente.ver_eu(com_token(v1::VerEuPedido {}, &token)).await;
    let eu = eu.unwrap().into_inner();
    assert_eq!((eu.xp, eu.moedas), (ganhou.xp, 40 + ganhou.moedas));
    assert_eq!(eu.lutas_restantes, 9);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn chave_de_outro_jogador_nao_mostra_a_luta_dele(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;
    let outra = criar_com_arena(&banco, &mut cliente, "Quasar").await;
    let pedido = pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio);

    let dele = cliente.lutar(com_token(pedido.clone(), &token)).await;
    let meu = cliente.lutar(com_token(pedido, &outra)).await;

    assert_ne!(
        dele.unwrap().into_inner().id,
        meu.unwrap().into_inner().id,
        "cada jogador tem as próprias chaves"
    );
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn luta_antiga_e_refeita_com_os_numeros_da_versao_dela(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let chave = Uuid::new_v4();
    let antiga = cenario
        .lutar(Tipo::Premio, chave, meio_dia())
        .await
        .unwrap();
    assert_eq!(antiga.motor, 1);

    // O servidor reinicia com outro número. A vida da nave-mãe muda toda luta.
    let texto = CONSTANTES.replace("650", "65");
    assert_ne!(texto, CONSTANTES);
    let novo = Cenario {
        motor: Arc::new(MotorAtivo::ler(texto.leak()).unwrap()),
        ..cenario.clone()
    };
    let nova = novo.premio(meio_dia()).await.unwrap();
    assert_eq!((nova.motor, nova.vidas[0]), (2, 65.0));
    let repetida = novo.lutar(Tipo::Premio, chave, meio_dia()).await.unwrap();
    assert_eq!(repetida.motor, 1);
    assert_eq!(repetida.resultado, antiga.resultado);
    assert_eq!(antiga.vidas[0], 650.0);
    assert_eq!(repetida.vidas, antiga.vidas);
    assert_eq!(repetida.resumo, antiga.resumo);

    // Voltar aos números antigos reativa a versão, sem criar outra.
    let volta = Cenario {
        motor: Arc::new(MotorAtivo::ler(CONSTANTES).unwrap()),
        ..cenario
    };
    assert_eq!(volta.premio(meio_dia()).await.unwrap().motor, 1);
    let ativas = sqlx::query_scalar!("SELECT versao FROM motor_versao WHERE ativa");
    assert_eq!(ativas.fetch_all(&banco).await.unwrap(), [1]);
}

// Segredo

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn recusa_antes_da_luta_nao_traz_nada_do_rival(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    for _ in 0..10 {
        cenario.mudar(0, 1000).await;
        cenario.premio(SystemTime::now()).await.unwrap();
    }
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Quasar").await;
    // Passa ao Quasar as lutas do Cometa: o limite do dia dele acaba.
    let quasar = id_de(&banco, "Quasar").await;
    sqlx::query!("UPDATE batalha SET atacante_id = $1", quasar)
        .execute(&banco)
        .await
        .unwrap();
    let premio = com_token(pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio), &token);
    let limite = cliente.lutar(premio).await.unwrap_err();
    conferir_recusa(
        &limite,
        Code::FailedPrecondition,
        "premios_do_dia_encerrados",
    );
    conferir_segredo(&banco, &limite).await;

    // A recusa não ocupa o segundo: o app oferece o treino, e ele vale na hora.
    let mut treino = pedido(Uuid::new_v4(), v1::TipoDeLuta::Treino);
    treino.set_forca(v1::ForcaDoTreino::Parecido);
    let treino = cliente.lutar(com_token(treino, &token)).await.unwrap();
    assert_eq!(treino.into_inner().tipo(), v1::TipoDeLuta::Treino);

    let nova = criar_com_arena(&banco, &mut cliente, "Pulsar").await;
    let pulsar = id_de(&banco, "Pulsar").await;
    sqlx::query!(
        "UPDATE formacao SET ativa = false WHERE jogador_id = $1",
        pulsar
    )
    .execute(&banco)
    .await
    .unwrap();
    let premio = com_token(pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio), &nova);
    let sem_formacao = cliente.lutar(premio).await.unwrap_err();
    conferir_recusa(
        &sem_formacao,
        Code::FailedPrecondition,
        "sem_formacao_ativa",
    );
    conferir_segredo(&banco, &sem_formacao).await;
}

/// O rival já foi escolhido e a luta, calculada, mas o pagamento falha.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn falha_ao_pagar_desfaz_a_luta_e_nao_mostra_o_rival(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;
    sqlx::query("ALTER TABLE movimento_moedas ADD CONSTRAINT falha CHECK (motivo <> 'batalha')")
        .execute(&banco)
        .await
        .unwrap();
    let pedido = pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio);

    let falha = cliente.lutar(com_token(pedido.clone(), &token)).await;

    let falha = falha.unwrap_err();
    conferir_recusa(&falha, Code::Internal, "interno");
    conferir_segredo(&banco, &falha).await;
    let eu = cliente.ver_eu(com_token(v1::VerEuPedido {}, &token)).await;
    let eu = eu.unwrap().into_inner();
    assert_eq!((eu.xp, eu.moedas, eu.lutas_restantes), (0, 40, 10));

    // O app repete com a mesma chave, e a luta acontece uma vez.
    sqlx::query("ALTER TABLE movimento_moedas DROP CONSTRAINT falha")
        .execute(&banco)
        .await
        .unwrap();
    let luta = cliente.lutar(com_token(pedido, &token)).await.unwrap();
    assert_eq!(luta.into_inner().eu.unwrap().lutas_restantes, 9);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn resposta_da_luta_traz_rival_identificado_times_e_eventos(banco: PgPool) {
    let cliente = conectar(&banco, Opcoes::default()).await;
    let mut cliente = cliente.accept_compressed(CompressionEncoding::Gzip);
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;

    let pedido = pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio);
    let resposta = cliente.lutar(com_token(pedido, &token)).await.unwrap();

    let compressao = resposta.metadata().get("grpc-encoding").unwrap();
    assert_eq!(compressao, "gzip");
    let luta = resposta.into_inner();
    let rival = luta.rival.as_ref().unwrap();
    assert!(rival.computador);
    assert_eq!(rival.motivo(), v1::MotivoDoRival::Computador);
    assert_eq!((rival.nivel, rival.nivel_medio), (1, 1.0));
    assert!(["neb", "cin", "rui"].contains(&rival.tema.as_str()));
    assert_eq!(luta.tipo(), v1::TipoDeLuta::Premio);
    assert_ne!(luta.resultado(), v1::ResultadoDaLuta::NaoInformado);
    assert_ne!(luta.como(), v1::FimDaLuta::NaoInformado);

    let pecas = |time: &[v1::PecaDaLuta]| -> Vec<_> {
        time.iter()
            .map(|x| (x.peca.clone(), x.setor, x.espaco, x.defletor))
            .collect()
    };
    let peca = |codigo: &str, setor, espaco, defletor| (codigo.to_owned(), setor, espaco, defletor);
    assert_eq!(
        pecas(&luta.time_a),
        [
            peca("t", 1, 7, 0),
            peca("fc", 1, 6, 1),
            peca("sa", 2, 8, 0),
            peca("al", 0, 0, 0),
            peca("br", 0, 0, 0),
        ]
    );
    assert_eq!(luta.time_a[2].atributos, "B");
    assert_eq!(pecas(&luta.time_b)[0], peca("t", 1, 7, 0));
    // "t", "fc" e "sa" do jogador, sem os módulos; depois, a nave-mãe do rival.
    assert_eq!(luta.vidas[..4], [650.0, 760.0, 450.0, 650.0]);

    let numeros = [luta.numeros_a.unwrap(), luta.numeros_b.unwrap()];
    assert!(
        numeros
            .iter()
            .all(|n| (0.0..=1.0).contains(&n.vida_da_nave_mae))
    );
    assert!(numeros.iter().any(|n| n.laser + n.missil + n.bomba > 0.0));
    assert_ne!(
        luta.momento.unwrap().tipo(),
        v1::TipoDeMomento::NaoInformado
    );

    let eventos = luta.eventos.unwrap();
    let total = eventos.passos.len();
    assert!(total > 0);
    let tamanhos = [
        eventos.tipos.len(),
        eventos.pecas.len(),
        eventos.alvos.len(),
        eventos.celulas.len(),
        eventos.disparos.len(),
        eventos.valores.len(),
    ];
    assert_eq!(tamanhos, [total; 6]);
    assert!(eventos.passos.is_sorted());
    assert!(eventos.passos.iter().all(|passo| *passo <= luta.passos));
}

// Escolha do rival

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn rival_e_o_mais_proximo_e_nao_volta_antes_de_3_dias(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let proximos = cenario.mais_proximos().await;
    // Treino não conta no prazo: o segundo mais próximo ainda vem na segunda luta.
    cenario
        .ja_enfrentou("treino", proximos[1], meio_dia(), HORA)
        .await;
    let mut enfrentados = Vec::new();
    for i in 0..30 {
        cenario.mudar(0, 1000).await;
        let agora = meio_dia() + DIA * (i / 10) + Duration::from_secs(i.into());
        let luta = cenario.premio(agora).await.unwrap();
        enfrentados.push(cenario.rival(&luta).await);
    }
    assert_eq!(enfrentados, proximos[..30]);

    // Um segundo antes e um depois de o primeiro completar 3 dias.
    let prazo = meio_dia() + 3 * DIA;
    let segundo = Duration::from_secs(1);
    for (agora, esperado) in [
        (prazo - segundo, proximos[30]),
        (prazo + segundo, proximos[0]),
    ] {
        cenario.mudar(0, 1000).await;
        let luta = cenario.premio(agora).await.unwrap();
        assert_eq!(cenario.rival(&luta).await, esperado);
    }
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn se_todos_apareceram_volta_o_mais_antigo(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let proximos = cenario.mais_proximos().await;
    let antigo = proximos[59];
    for &time in &proximos {
        let antes = if time == antigo { 60 } else { 48 };
        cenario
            .ja_enfrentou("premio", time, meio_dia(), antes * HORA)
            .await;
    }

    let luta = cenario.premio(meio_dia()).await.unwrap();

    assert_eq!(cenario.rival(&luta).await, antigo);
}

// Treino (RF31)

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn treino_tem_tres_forcas_por_pontuacao_e_nivel_das_pecas(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    sqlx::query!(
        "UPDATE modelo_jogador
         SET nivel = 2, atributos = CASE WHEN atributos = '' THEN '' ELSE atributos || 'l' END"
    )
    .execute(&banco)
    .await
    .unwrap();

    let mut pontos = Vec::new();
    // O arredondamento por peça tira até 0,125 em um time do nível 1.
    for (forca, medio) in [
        (Forca::Facil, 1.7),
        (Forca::Parecido, 2.0),
        (Forca::Dificil, 2.3),
    ] {
        for _ in 0..11 {
            let luta = cenario.treino(forca, meio_dia()).await.unwrap();

            assert_eq!(luta.tipo, TipoGravado::Treino);
            let achado = luta.rival.nivel_medio;
            assert!((achado - medio).abs() <= 0.13, "{forca:?}: {achado}");
            let time = cenario.rival(&luta).await;
            let do_time = sqlx::query_scalar!(
                "SELECT pontos FROM time_computador WHERE id = $1 AND nivel = 1",
                time
            );
            pontos.push(do_time.fetch_one(&banco).await.unwrap());
        }
    }

    let faixa = |de: usize| {
        let da_forca = &pontos[de..de + 11];
        (
            *da_forca.iter().min().unwrap(),
            *da_forca.iter().max().unwrap(),
        )
    };
    let (facil, parecido, dificil) = (faixa(0), faixa(11), faixa(22));
    println!("pontos: {facil:?}, {parecido:?}, {dificil:?}");
    assert!(facil.1 < parecido.0 && parecido.1 < dificil.0);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn treino_nao_paga_nem_gasta_luta_do_dia(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let antes = cenario.situacao().await;
    let mut vitorias = 0;
    for forca in [Forca::Facil, Forca::Parecido, Forca::Dificil] {
        for _ in 0..5 {
            let luta = cenario.treino(forca, meio_dia()).await.unwrap();
            vitorias += u32::from(luta.resultado.vencedor == Vencedor::A);
            assert_eq!((luta.ganhou.xp, luta.ganhou.moedas), (0, 0));
            assert_eq!(luta.eu.lutas_restantes, 10);
        }
    }

    assert!(vitorias > 0, "sem vitória, o teste não provaria nada");
    let depois = cenario.situacao().await;
    assert_eq!(depois, Situacao { lutas: 15, ..antes });
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn treino_pelo_app_aceita_as_tres_forcas(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    // Um jogador por força: a mesma conta espera um segundo entre lutas.
    for (apelido, forca) in [
        ("Cometa", v1::ForcaDoTreino::Facil),
        ("Quasar", v1::ForcaDoTreino::Parecido),
        ("Pulsar", v1::ForcaDoTreino::Dificil),
    ] {
        let token = criar_com_arena(&banco, &mut cliente, apelido).await;
        let mut treino = pedido(Uuid::new_v4(), v1::TipoDeLuta::Treino);
        treino.set_forca(forca);

        let luta = cliente.lutar(com_token(treino, &token)).await.unwrap();

        let luta = luta.into_inner();
        assert_eq!(luta.tipo(), v1::TipoDeLuta::Treino);
        assert_eq!(luta.ganhou, Some(v1::Ganho { xp: 0, moedas: 0 }));
        assert!(luta.time_b.len() > 2);
        assert_eq!(luta.eu.unwrap().moedas, 40);
    }
}

// Pedido

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_malformado_sem_token_ou_de_conta_suspensa_nao_luta(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar_com_arena(&banco, &mut cliente, "Cometa").await;
    let certo = pedido(Uuid::new_v4(), v1::TipoDeLuta::Premio);
    let sem_chave = v1::LutarPedido {
        chave: String::new(),
        ..certo.clone()
    };
    for (pedido, erro) in [
        (sem_chave, "chave_invalida"),
        (
            pedido(Uuid::new_v4(), v1::TipoDeLuta::NaoInformado),
            "tipo_invalido",
        ),
        // Tem método próprio.
        (
            pedido(Uuid::new_v4(), v1::TipoDeLuta::Licao),
            "tipo_invalido",
        ),
        (
            pedido(Uuid::new_v4(), v1::TipoDeLuta::Treino),
            "forca_invalida",
        ),
    ] {
        let status = cliente.lutar(com_token(pedido, &token)).await.unwrap_err();
        conferir_recusa(&status, Code::InvalidArgument, erro);
    }

    let status = cliente.lutar(versionado(certo.clone())).await.unwrap_err();
    assert_eq!(status.code(), Code::Unauthenticated);

    sqlx::query!("UPDATE jogador SET situacao = 'suspenso'")
        .execute(&banco)
        .await
        .unwrap();
    let status = cliente.lutar(com_token(certo, &token)).await.unwrap_err();
    conferir_recusa(&status, Code::PermissionDenied, "conta_suspensa");

    let lutas = sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM batalha"#);
    assert_eq!(lutas.fetch_one(&banco).await.unwrap(), 0);
}

/// A formação que luta é a ativa de agora, com os níveis de agora.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn luta_usa_a_formacao_ativa(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    sqlx::query!(
        r#"INSERT INTO formacao (jogador_id, rank, vaga, completa, modulos, naves)
           VALUES ($1, 0, 2, true, '[]',
                   '[{"p":"si","q":"S1F","d":false},{"p":"fc","q":"C3M","d":false}]')"#,
        cenario.jogador
    )
    .execute(&banco)
    .await
    .unwrap();
    let vaga = Vaga::ler(0, 2).unwrap();
    formacoes::ativar(&banco, cenario.motor.constantes(), cenario.jogador, vaga)
        .await
        .unwrap();

    let luta = cenario.premio(meio_dia()).await.unwrap();

    let codigos: Vec<_> = luta
        .time_a
        .iter()
        .map(|x| api::time::codigo(x.codigo))
        .collect();
    assert_eq!(codigos, ["t", "si", "fc"]);
}
