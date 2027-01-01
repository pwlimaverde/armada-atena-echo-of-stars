//! Academia (RF27), campanha (RF28), estrelas (RF29) e o Eco (RF30).
//!
//! As frotas do jogador nos testes foram achadas no motor de referência: o
//! resultado de cada luta é sempre o mesmo.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use std::sync::Arc;
use std::time::SystemTime;

use api::arena::{self, Pedido, Tipo};
use api::campanha::{self, PedidoDeLicao, PedidoDeMissao, Progresso};
use api::conta::{self, Apelido, Plataforma};
use api::conteudo::Conteudo;
use api::erro::Erro;
use api::luta::{Luta, Recursos, TipoGravado};
use api::motor_ativo::MotorAtivo;
use api::regras::{CONSTANTES, Regras};
use api::servidor::Opcoes;
use cliente::{com_token, conectar, conferir_recusa, criar, versionado};
use contrato::v1;
use motor::Peca;
use motor::batalha::Vencedor;
use motor::formacao::Codigo;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::task::JoinSet;
use tonic::Code;
use uuid::Uuid;

/// Com as peças iniciais, no nível 1, vence as missões 1 e 2.
const INICIAL: (&[&str], &[&str]) = (&["si C2M+", "fc I2F+"], &["al"]);

/// Com todas as peças no nível 3, cada uma vence as missões do rank dela com 3 estrelas.
const FROTAS: [(&[&str], &[&str]); 3] = [
    (&["sa I1T+", "sc C3T+"], &["bo", "al", "bo"]),
    (
        &["na C3T+", "fc C2M+", "fi I2T+"],
        &["ab", "ab", "bo", "ha", "bo"],
    ),
    (
        &["nc S2M+", "fc C3M+", "na I2M+", "ni C2M+", "sc C1T+"],
        &["ha", "am", "al", "bo", "am", "br"],
    ),
];

/// A do Ouro com o Interceptador Névoa em outro lugar: vence a cópia da original.
const CONTRA_O_ECO: (&[&str], &[&str]) = (
    &["nc S2M+", "fc C3M+", "na I2M+", "ni S1M+", "sc C1T+"],
    &["ha", "am", "al", "bo", "am", "br"],
);

#[derive(Clone)]
struct Cenario {
    banco: PgPool,
    motor: Arc<MotorAtivo>,
    regras: Arc<Regras>,
    conteudo: Arc<Conteudo>,
    jogador: Uuid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Situacao {
    xp: i32,
    moedas: i32,
    pontos: i32,
    lutas: i64,
    movimentos: i64,
    pagamentos: i64,
}

impl Cenario {
    async fn novo(banco: &PgPool) -> Self {
        let regras = Regras::embutidas().unwrap();
        let apelido = Apelido::ler("Cometa").unwrap();
        conta::criar(banco, &regras.conta_nova, &apelido, Plataforma::Dev)
            .await
            .unwrap();
        let jogador = sqlx::query_scalar!("SELECT id FROM jogador WHERE apelido = 'Cometa'")
            .fetch_one(banco)
            .await
            .unwrap();
        Self {
            banco: banco.clone(),
            motor: Arc::new(MotorAtivo::ler(CONSTANTES).unwrap()),
            regras: Arc::new(regras),
            conteudo: Arc::new(Conteudo::embutido().unwrap()),
            jogador,
        }
    }

    /// No nível 9, com todas as peças no nível 3 e uma frota por rank.
    async fn veterano(banco: &PgPool) -> Self {
        let cenario = Self::novo(banco).await;
        cenario.mudar_xp(1400).await;
        sqlx::query!(
            "INSERT INTO modelo_jogador (jogador_id, peca, nivel, atributos)
             SELECT $1, peca, 3, CASE WHEN nave THEN 'Bml' ELSE '' END
             FROM (SELECT UNNEST(ARRAY['fi','si','ni','fc','sc','nc','fa','sa','na']) AS peca,
                          true AS nave
                   UNION ALL
                   SELECT UNNEST(ARRAY['br','bo','bg','ha','al','am','ab','be','m']), false) AS p
             ON CONFLICT (jogador_id, peca) DO UPDATE
             SET nivel = excluded.nivel, atributos = excluded.atributos",
            cenario.jogador
        )
        .execute(banco)
        .await
        .unwrap();
        for (rank, frota) in (0_i16..).zip(FROTAS) {
            cenario.formar(rank, frota).await;
        }
        cenario
    }

    fn recursos(&self) -> Recursos<'_> {
        Recursos {
            banco: &self.banco,
            motor: &self.motor,
            regras: &self.regras,
            conteudo: &self.conteudo,
        }
    }

    async fn licao_com(&self, chave: Uuid, licao: i32, opcao: i32) -> Result<Luta, Erro> {
        let pedido = PedidoDeLicao {
            chave,
            licao,
            opcao,
        };
        campanha::lutar_licao(self.recursos(), self.jogador, &pedido, SystemTime::now()).await
    }

    async fn licao(&self, licao: i32, opcao: i32) -> Result<Luta, Erro> {
        self.licao_com(Uuid::new_v4(), licao, opcao).await
    }

    async fn missao_com(&self, chave: Uuid, missao: i32) -> Result<Luta, Erro> {
        let pedido = PedidoDeMissao { chave, missao };
        campanha::lutar_missao(self.recursos(), self.jogador, &pedido, SystemTime::now()).await
    }

    async fn missao(&self, missao: i32) -> Result<Luta, Erro> {
        self.missao_com(Uuid::new_v4(), missao).await
    }

    async fn arena(&self, chave: Uuid) -> Result<Luta, Erro> {
        let pedido = Pedido {
            chave,
            tipo: Tipo::Premio,
        };
        arena::lutar(self.recursos(), self.jogador, &pedido, SystemTime::now()).await
    }

    async fn ver(&self) -> Progresso {
        campanha::ver(self.recursos(), self.jogador).await.unwrap()
    }

    async fn mudar_xp(&self, xp: i32) {
        sqlx::query!("UPDATE jogador SET xp = $2 WHERE id = $1", self.jogador, xp)
            .execute(&self.banco)
            .await
            .unwrap();
    }

    /// Troca a formação ativa do rank. Cada nave é `peça quadrante`, com `+` se
    /// leva defletor.
    async fn formar(&self, rank: i16, (naves, modulos): (&[&str], &[&str])) {
        let naves: Vec<Value> = naves
            .iter()
            .map(|nave| {
                let (peca, quadrante) = nave.split_once(' ').unwrap();
                json!({
                    "p": peca,
                    "q": quadrante.trim_end_matches('+'),
                    "d": quadrante.ends_with('+'),
                })
            })
            .collect();
        sqlx::query!(
            "INSERT INTO formacao (jogador_id, rank, vaga, ativa, completa, naves, modulos)
             VALUES ($1, $2, 1, true, true, $3, $4)
             ON CONFLICT (jogador_id, rank, vaga) DO UPDATE
             SET naves = excluded.naves, modulos = excluded.modulos",
            self.jogador,
            rank,
            Value::from(naves),
            json!(modulos)
        )
        .execute(&self.banco)
        .await
        .unwrap();
    }

    /// Marca como vencidas, com 1 estrela, sem lutar nem pagar.
    async fn ja_venceu_ate(&self, missao: i32) {
        sqlx::query!(
            "INSERT INTO missao_feita (jogador_id, missao, estrelas)
             SELECT $1, missao, 1 FROM generate_series(1, $2::integer) AS missao",
            self.jogador,
            missao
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
                      (SELECT sum(valor) FROM movimento_moedas WHERE jogador_id = $1) AS "movimentos!",
                      (SELECT count(*) FROM movimento_moedas
                       WHERE jogador_id = $1 AND motivo IN ('licao', 'missao')) AS "pagamentos!"
               FROM jogador WHERE id = $1"#,
            self.jogador
        )
        .fetch_one(&self.banco)
        .await
        .unwrap()
    }

    async fn eco(&self) -> Option<Value> {
        sqlx::query_scalar!("SELECT eco FROM jogador WHERE id = $1", self.jogador)
            .fetch_one(&self.banco)
            .await
            .unwrap()
    }
}

#[track_caller]
fn codigo<T: std::fmt::Debug>(resposta: Result<T, Erro>) -> &'static str {
    match resposta {
        Err(Erro::Recusa { codigo, .. }) => codigo,
        outro => panic!("esperava uma recusa, e veio {outro:?}"),
    }
}

fn premio(luta: &Luta) -> (i16, i16) {
    (luta.ganhou.xp, luta.ganhou.moedas)
}

fn venceu(luta: &Luta) -> bool {
    luta.resultado.vencedor == Vencedor::A
}

/// Peça e lugar das naves.
fn naves(time: &[Peca]) -> Vec<(&'static str, i8, u8)> {
    time.iter()
        .filter(|x| matches!(x.codigo, Codigo::Nave(_)))
        .map(|x| (api::time::codigo(x.codigo), x.setor, x.espaco))
        .collect()
}

// Academia (RF27)

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn cada_licao_so_vence_com_a_resposta_certa_e_paga_uma_vez(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    for licao in 1..=6 {
        let antes = cenario.situacao().await;
        let opcoes = if licao == 1 { 1 } else { 3 };
        for errada in 2..=opcoes {
            let luta = cenario.licao(licao, errada).await.unwrap();
            assert!(!venceu(&luta), "lição {licao}, opção {errada}");
            assert_eq!(premio(&luta), (0, 0));
        }
        assert!(!cenario.ver().await.fez_a_licao(licao as i16));

        // Errar não impede tentar de novo.
        let luta = cenario.licao(licao, 1).await.unwrap();
        assert!(venceu(&luta), "lição {licao}");
        assert_eq!(luta.tipo, TipoGravado::Licao);
        assert_eq!(premio(&luta), (10, 10));
        assert_eq!(luta.estrelas, 0);

        let de_novo = cenario.licao(licao, 1).await.unwrap();
        assert!(venceu(&de_novo));
        assert_eq!(premio(&de_novo), (0, 0));

        let depois = cenario.situacao().await;
        assert_eq!(depois.xp, antes.xp + 10);
        assert_eq!(depois.moedas, antes.moedas + 10);
        assert_eq!(depois.pagamentos, antes.pagamentos + 1);
        assert_eq!(depois.movimentos, i64::from(depois.moedas));
        assert!(cenario.ver().await.fez_a_licao(licao as i16));
    }
    let fim = cenario.licao(6, 1).await.unwrap().eu;
    assert_eq!((fim.nivel, fim.xp, fim.moedas), (2, 60, 100));
    // Lição não gasta luta com prêmio.
    assert_eq!(fim.lutas_restantes, 10);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn licao_abre_na_ordem_e_recusa_o_que_nao_existe(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let antes = cenario.situacao().await;

    assert_eq!(codigo(cenario.licao(2, 1).await), "licao_fechada");
    for licao in [-1, 0, 7, 65_537] {
        assert_eq!(codigo(cenario.licao(licao, 1).await), "licao_invalida");
    }
    for opcao in [-1, 0, 2] {
        assert_eq!(codigo(cenario.licao(1, opcao).await), "opcao_invalida");
    }
    assert_eq!(cenario.situacao().await, antes);

    cenario.licao(1, 1).await.unwrap();
    cenario.licao(2, 1).await.unwrap();
    assert_eq!(codigo(cenario.licao(4, 1).await), "licao_fechada");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn licao_e_missao_contam_no_teto_do_dia(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.licao(1, 1).await.unwrap();
    cenario.missao_com(Uuid::new_v4(), 1).await.unwrap();
    let contadas = sqlx::query_scalar!("SELECT sem_premio FROM jogador");
    assert_eq!(contadas.fetch_one(&banco).await.unwrap(), 2);
    sqlx::query!("UPDATE jogador SET sem_premio = 500")
        .execute(&banco)
        .await
        .unwrap();
    let antes = cenario.situacao().await;

    let licao = cenario.licao(2, 1).await;
    let missao = cenario.missao_com(Uuid::new_v4(), 2).await;

    assert_eq!(codigo(licao), "lutas_do_dia_encerradas");
    assert_eq!(codigo(missao), "lutas_do_dia_encerradas");
    assert_eq!(cenario.situacao().await, antes);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn primeira_licao_abre_a_arena_e_o_treino(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let antes = cenario.situacao().await;

    assert_eq!(codigo(cenario.arena(Uuid::new_v4()).await), "arena_fechada");
    let treino = Pedido {
        chave: Uuid::new_v4(),
        tipo: Tipo::Treino(arena::Forca::Facil),
    };
    let (recursos, agora) = (cenario.recursos(), SystemTime::now());
    let fechado = arena::lutar(recursos, cenario.jogador, &treino, agora).await;
    assert_eq!(codigo(fechado), "arena_fechada");
    assert_eq!(cenario.situacao().await, antes);

    cenario.licao(1, 1).await.unwrap();

    cenario.arena(Uuid::new_v4()).await.unwrap();
    arena::lutar(recursos, cenario.jogador, &treino, agora)
        .await
        .unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn vitorias_simultaneas_na_licao_e_na_missao_pagam_uma_vez(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.formar(0, INICIAL).await;
    let mut pedidos = JoinSet::new();
    for i in 0..40 {
        let cenario = cenario.clone();
        pedidos.spawn(async move {
            if i % 2 == 0 {
                cenario.licao(1, 1).await
            } else {
                cenario.missao(1).await
            }
        });
    }

    let mut pagas = Vec::new();
    while let Some(resposta) = pedidos.join_next().await {
        let luta = resposta.unwrap().unwrap();
        assert!(venceu(&luta));
        if premio(&luta) != (0, 0) {
            pagas.push(premio(&luta));
        }
    }

    pagas.sort_unstable();
    assert_eq!(pagas, [(10, 10), (10, 20)]);
    let depois = cenario.situacao().await;
    assert_eq!((depois.xp, depois.moedas), (20, 70));
    assert_eq!((depois.lutas, depois.pagamentos), (40, 2));
    assert_eq!(depois.movimentos, 70);
}

// Repetição

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn repetir_a_chave_devolve_a_mesma_luta_em_qualquer_metodo(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.formar(0, INICIAL).await;
    let chaves = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let originais = [
        cenario.licao_com(chaves[0], 1, 1).await.unwrap(),
        cenario.missao_com(chaves[1], 1).await.unwrap(),
        cenario.arena(chaves[2]).await.unwrap(),
    ];
    assert_eq!(originais[0].rival.apelido, "Piloto de treino");
    assert_eq!(originais[1].rival.apelido, "Patrulha do Eco");
    assert!(originais[1].estrelas > 0);
    let antes = cenario.situacao().await;

    for (chave, original) in chaves.into_iter().zip(originais) {
        for repetida in [
            cenario.licao_com(chave, 1, 1).await,
            cenario.missao_com(chave, 1).await,
            cenario.arena(chave).await,
        ] {
            let repetida = repetida.unwrap();
            // O placar é o de agora; o resto é idêntico.
            assert_eq!(repetida.eu.moedas, antes.moedas);
            let eu = original.eu.clone();
            assert_eq!(Luta { eu, ..repetida }, original);
        }
    }
    assert_eq!(cenario.situacao().await, antes);
}

/// A luta foi calculada, mas o pagamento falha: nada fica gravado.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn falha_ao_pagar_desfaz_a_licao_e_a_missao(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.formar(0, INICIAL).await;
    let antes = cenario.situacao().await;
    sqlx::query("ALTER TABLE movimento_moedas ADD CONSTRAINT falha CHECK (motivo = 'inicio')")
        .execute(&banco)
        .await
        .unwrap();

    assert!(matches!(cenario.licao(1, 1).await, Err(Erro::Banco(_))));
    assert!(matches!(cenario.missao(1).await, Err(Erro::Banco(_))));

    assert_eq!(cenario.situacao().await, antes);
    let progresso = cenario.ver().await;
    assert!(!progresso.fez_a_licao(1));
    assert_eq!(progresso.estrelas(1), 0);
}

// Campanha (RF28)

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn missao_abre_na_ordem_e_no_nivel_do_farol(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.formar(0, INICIAL).await;
    for missao in [-1, 0, 19, 65_537] {
        assert_eq!(codigo(cenario.missao(missao).await), "missao_invalida");
    }
    assert_eq!(codigo(cenario.missao(2).await), "missao_fechada");

    assert!(venceu(&cenario.missao(1).await.unwrap()));
    assert!(venceu(&cenario.missao(2).await.unwrap()));

    // A anterior está vencida, mas a missão 3 é do nível 2.
    cenario.mudar_xp(39).await;
    assert_eq!(codigo(cenario.missao(3).await), "nivel_insuficiente");
    cenario.mudar_xp(40).await;
    cenario.missao(3).await.unwrap();

    // Nível não pula a ordem.
    cenario.mudar_xp(1400).await;
    assert_eq!(codigo(cenario.missao(18).await), "missao_fechada");
    assert_eq!(codigo(cenario.missao(5).await), "missao_fechada");
}

/// As 17 missões de frota fixa, com a frota de cada rank, por um jogador do nível 9.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn campanha_usa_a_formacao_do_rank_do_capitulo_e_paga_uma_vez(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    let premios = [(10, 20), (20, 30), (30, 50)];
    for missao in 1..=17 {
        let rank = (missao - 1) / 6;
        let antes = cenario.situacao().await;

        let luta = cenario.missao(missao as i32).await.unwrap();

        assert!(venceu(&luta), "missão {missao}");
        assert_eq!(luta.tipo, TipoGravado::Missao);
        let (frota, modulos) = FROTAS[rank];
        let usadas: Vec<_> = naves(&luta.time_a).into_iter().map(|x| x.0).collect();
        let esperadas: Vec<_> = frota.iter().map(|x| &x[..2]).collect();
        assert_eq!(usadas, esperadas, "missão {missao}");
        assert_eq!(luta.time_a.len(), 1 + frota.len() + modulos.len());
        // A nave-mãe também é a do rank do capítulo.
        assert_eq!(usize::from(luta.time_a[0].nivel), rank + 1);
        let inimiga = &cenario.conteudo.missoes[missao - 1];
        assert_eq!(Some(&luta.time_b), inimiga.frota.as_ref());
        assert_eq!(luta.rival.nivel, i16::from(inimiga.nivel_minimo));
        assert_eq!(premio(&luta), premios[rank], "missão {missao}");
        assert_eq!(luta.estrelas, 3, "missão {missao}");

        let de_novo = cenario.missao(missao as i32).await.unwrap();
        assert_eq!(premio(&de_novo), (0, 0));
        let depois = cenario.situacao().await;
        let (xp, moedas) = premios[rank];
        assert_eq!(depois.xp, antes.xp + i32::from(xp));
        assert_eq!(depois.moedas, antes.moedas + i32::from(moedas));
        assert_eq!(depois.movimentos, i64::from(depois.moedas));
        // Fora da Arena, a pontuação não muda, e a luta do dia não é gasta.
        assert_eq!(depois.pontos, 1000);
        assert_eq!(de_novo.eu.lutas_restantes, 10);
    }
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn missao_exige_formacao_completa_no_rank_do_capitulo(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(6).await;
    cenario.formar(1, (&["na C3T"], &[])).await;

    assert_eq!(codigo(cenario.missao(7).await), "naves_faltando");
    // A do Bronze continua valendo para o capítulo 1.
    cenario.missao(1).await.unwrap();

    sqlx::query!("UPDATE formacao SET ativa = false WHERE rank = 1")
        .execute(&banco)
        .await
        .unwrap();
    assert_eq!(codigo(cenario.missao(7).await), "sem_formacao_ativa");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn perder_a_missao_nao_paga_nem_abre_a_seguinte(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario
        .formar(0, (&["sa C1M", "si C3M"], &["al", "br"]))
        .await;
    let antes = cenario.situacao().await;

    let luta = cenario.missao(1).await.unwrap();

    assert!(!venceu(&luta));
    assert_eq!((premio(&luta), luta.estrelas), ((0, 0), 0));
    let depois = cenario.situacao().await;
    assert_eq!(depois, Situacao { lutas: 1, ..antes });
    assert_eq!(codigo(cenario.missao(2).await), "missao_fechada");
}

/// Subir de nível por missão vale como na Arena: pontuação de volta e formação do rank novo.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn missao_que_sobe_de_nivel_abre_o_rank_novo(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    cenario.formar(0, INICIAL).await;
    sqlx::query!("UPDATE jogador SET xp = 195, pontos = 1100")
        .execute(&banco)
        .await
        .unwrap();

    let luta = cenario.missao(1).await.unwrap();

    assert_eq!(luta.eu.nivel, 4);
    assert_eq!(cenario.situacao().await.pontos, 1000);
    let prata = sqlx::query_scalar!(
        r#"SELECT count(*) AS "total!" FROM formacao WHERE rank = 1 AND ativa AND NOT completa"#
    );
    assert_eq!(prata.fetch_one(&banco).await.unwrap(), 1);
}

// Estrelas (RF29)

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn fica_a_melhor_marca_e_estrela_nao_paga(banco: PgPool) {
    let cenario = Cenario::novo(&banco).await;
    let modulos: &[&str] = &["al", "br"];
    let uma: &[&str] = &["si C3F", "fc C3T"];
    let duas: &[&str] = &["fc S3F", "sa I2F"];
    let tres: &[&str] = &["fc I3T", "si C1F"];
    for (naves, estrelas, melhor) in [(uma, 1, 1), (duas, 2, 2), (tres, 3, 3), (uma, 1, 3)] {
        cenario.formar(0, (naves, modulos)).await;

        let luta = cenario.missao(1).await.unwrap();

        assert_eq!(luta.estrelas, estrelas);
        let vivas = luta.resultado.naves_vivas[0];
        assert_eq!(vivas, estrelas as usize - 1, "de 2 naves");
        assert_eq!(cenario.ver().await.estrelas(1), melhor);
        // Só a primeira vitória muda moeda e experiência, com qualquer marca.
        let Situacao { xp, moedas, .. } = cenario.situacao().await;
        assert_eq!((xp, moedas), (10, 60));
    }
}

// O Eco (RF30)

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn eco_copia_a_frota_na_chegada_e_nao_muda_mais(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(16).await;
    assert_eq!(
        cenario.ver().await.eco,
        None,
        "a missão 18 ainda está fechada"
    );
    assert_eq!(cenario.eco().await, None);
    cenario.missao(17).await.unwrap();

    let chegada = cenario.ver().await.eco.unwrap();

    let esperada: Vec<_> = FROTAS[2].0.iter().map(|x| &x[..2]).collect();
    let copiadas: Vec<_> = naves(&chegada).into_iter().map(|x| x.0).collect();
    assert_eq!(copiadas, esperada);

    // Contra a própria cópia, a mesma frota perde.
    let espelho = cenario.missao(18).await.unwrap();
    assert_eq!(espelho.time_a, chegada);
    assert_eq!(espelho.time_b, chegada);
    assert_eq!(espelho.rival.apelido, "Eco");
    assert!(!venceu(&espelho));

    // Mudar a frota e o nível das peças não muda a cópia.
    cenario.formar(2, CONTRA_O_ECO).await;
    assert_eq!(cenario.ver().await.eco.as_ref(), Some(&chegada));
    let vitoria = cenario.missao(18).await.unwrap();
    assert_eq!(vitoria.time_b, chegada);
    assert_ne!(vitoria.time_a, chegada);
    assert!(venceu(&vitoria));
    assert_eq!((premio(&vitoria), vitoria.estrelas), ((30, 50), 3));

    sqlx::query!("UPDATE modelo_jogador SET nivel = 1, atributos = left(atributos, 1)")
        .execute(&banco)
        .await
        .unwrap();
    let depois = cenario.missao(18).await.unwrap();
    assert_eq!(depois.time_b, chegada);
    assert_eq!(premio(&depois), (0, 0));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn academia_com_a_missao_18_aberta_nao_copia_a_frota(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(17).await;

    let academia = campanha::ver_sem_copiar(cenario.recursos(), cenario.jogador).await;

    assert_eq!(academia.unwrap().eco, None);
    assert_eq!(cenario.eco().await, None);
    assert!(cenario.ver().await.eco.is_some(), "a campanha copia");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn base_com_a_missao_18_aberta_ve_as_missoes_sem_copiar_a_frota(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(17).await;
    let token = "0".repeat(64);
    sqlx::query!(
        "INSERT INTO sessao (token_hash, jogador_id, plataforma)
         VALUES (sha256(decode($1, 'hex')), $2, 'dev')",
        token,
        cenario.jogador
    )
    .execute(&banco)
    .await
    .unwrap();
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let mut ver = async |sem_copiar| {
        let pedido = v1::VerCampanhaPedido {
            sem_copiar,
            ..Default::default()
        };
        let vista = cliente.ver_campanha(com_token(pedido, &token)).await;
        vista.unwrap().into_inner()
    };

    let base = ver(true).await;

    assert_eq!((base.licoes.len(), base.farois.len()), (6, 9));
    assert_eq!((base.capitulos.len(), base.missoes.len()), (3, 18));
    assert!(base.missoes[16].estrelas > 0);
    assert!(base.missoes[17].aberta && base.missoes[17].frota.is_empty());
    assert_eq!(cenario.eco().await, None);

    // Depois da cópia, feita ao abrir a campanha, a Base também a mostra.
    let campanha = ver(false).await;
    assert!(!campanha.missoes[17].frota.is_empty());
    assert!(cenario.eco().await.is_some());
    assert_eq!(ver(true).await, campanha);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn eco_espera_a_formacao_completa_do_ouro(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(17).await;
    cenario.formar(2, (&["nc S2M", "fc C3M"], &[])).await;

    assert_eq!(cenario.ver().await.eco, None);
    assert_eq!(codigo(cenario.missao(18).await), "naves_faltando");
    assert_eq!(cenario.eco().await, None);

    cenario.formar(2, FROTAS[2]).await;
    // Quem luta sem abrir a campanha chega nesta hora.
    let luta = cenario.missao(18).await.unwrap();
    assert_eq!(luta.time_b, luta.time_a);
    assert_eq!(cenario.ver().await.eco, Some(luta.time_b));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn chegadas_simultaneas_guardam_uma_copia_so(banco: PgPool) {
    let cenario = Cenario::veterano(&banco).await;
    cenario.ja_venceu_ate(17).await;
    let mut pedidos = JoinSet::new();
    for i in 0..20 {
        let cenario = cenario.clone();
        pedidos.spawn(async move {
            if i % 2 == 0 {
                return cenario.ver().await.eco.unwrap();
            }
            // Outra frota disputa a chegada.
            cenario.formar(2, CONTRA_O_ECO).await;
            cenario.missao(18).await.unwrap().time_b
        });
    }

    let mut copias = Vec::new();
    while let Some(eco) = pedidos.join_next().await {
        copias.push(eco.unwrap());
    }

    assert_eq!(copias.len(), 20);
    assert!(copias.iter().all(|eco| *eco == copias[0]));
}

// Pelo cliente do app

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn so_academia_traz_as_mesmas_licoes_sem_as_missoes(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let mut ver = async |so_academia| {
        let pedido = com_token(
            v1::VerCampanhaPedido {
                so_academia,
                ..Default::default()
            },
            &token,
        );
        cliente.ver_campanha(pedido).await.unwrap().into_inner()
    };

    let (academia, campanha) = (ver(true).await, ver(false).await);

    assert_eq!(academia.licoes, campanha.licoes);
    assert_eq!((academia.missoes.len(), campanha.missoes.len()), (0, 18));
    assert!(academia.capitulos.is_empty());
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn campanha_pelo_app_mostra_textos_e_so_a_frota_do_que_esta_aberto(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    let resposta = cliente
        .ver_campanha(com_token(v1::VerCampanhaPedido::default(), &token))
        .await;

    let vista = resposta.unwrap().into_inner();
    assert_eq!((vista.prologo.len(), vista.farois.len()), (3, 9));
    assert_eq!((vista.licoes.len(), vista.missoes.len()), (6, 18));
    let ranks: Vec<_> = vista.capitulos.iter().map(|x| x.rank).collect();
    assert_eq!(ranks, [0, 1, 2]);

    for licao in &vista.licoes {
        assert_eq!(licao.aberta, licao.numero == 1);
        assert_eq!(licao.rival.is_empty(), !licao.aberta);
        assert!(
            licao
                .opcoes
                .iter()
                .all(|x| x.frota.is_empty() != licao.aberta)
        );
        assert!(!licao.feita && !licao.titulo.is_empty() && !licao.situacao.is_empty());
        assert_eq!(licao.premio, Some(v1::Ganho { xp: 10, moedas: 10 }));
    }
    let numeros: Vec<_> = vista.licoes[1].opcoes.iter().map(|x| x.numero).collect();
    assert_eq!(numeros, [1, 2, 3]);
    for missao in &vista.missoes {
        assert_eq!(missao.aberta, missao.numero == 1);
        assert_eq!(missao.frota.is_empty(), !missao.aberta);
        assert_eq!(missao.farol, (missao.numero + 1) / 2);
        assert_eq!(missao.nivel_minimo, missao.farol);
        assert_eq!(missao.rank, (missao.numero - 1) / 6);
        assert!(!missao.historia.is_empty() && !missao.dica.is_empty());
        assert_eq!(missao.estrelas, 0);
    }
    let ultimo = vista.missoes[17].premio;
    assert_eq!(ultimo, Some(v1::Ganho { xp: 30, moedas: 50 }));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn licao_e_missao_pelo_app(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let licao = |licao, opcao| {
        let chave = Uuid::new_v4().to_string();
        com_token(
            v1::LutarLicaoPedido {
                chave,
                licao,
                opcao,
            },
            &token,
        )
    };
    let missao = v1::LutarMissaoPedido {
        chave: Uuid::new_v4().to_string(),
        missao: 1,
    };

    // As recusas não ocupam o segundo da conta.
    let status = cliente.lutar_licao(licao(2, 1)).await.unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "licao_fechada");
    let status = cliente.lutar_licao(licao(1, 0)).await.unwrap_err();
    conferir_recusa(&status, Code::InvalidArgument, "opcao_invalida");

    let luta = cliente.lutar_licao(licao(1, 1)).await.unwrap().into_inner();
    assert_eq!(luta.tipo(), v1::TipoDeLuta::Licao);
    assert_eq!(luta.resultado(), v1::ResultadoDaLuta::Vitoria);
    assert_eq!(luta.ganhou, Some(v1::Ganho { xp: 10, moedas: 10 }));
    let rival = luta.rival.unwrap();
    assert!(rival.computador);
    assert_eq!(rival.motivo(), v1::MotivoDoRival::NaoInformado);
    assert!(!luta.eventos.unwrap().passos.is_empty());

    // Vale para todos os modos: uma luta por segundo.
    let status = cliente
        .lutar_missao(com_token(missao.clone(), &token))
        .await
        .unwrap_err();
    conferir_recusa(&status, Code::ResourceExhausted, "lutas_demais");

    // Outra conta não espera, e não vê o progresso desta.
    let outra = criar(&mut cliente, "Quasar").await;
    let luta = cliente.lutar_missao(com_token(missao, &outra)).await;
    let luta = luta.unwrap().into_inner();
    assert_eq!(luta.tipo(), v1::TipoDeLuta::Missao);
    assert_eq!(luta.estrelas, 2);
    let vista = cliente.ver_campanha(com_token(v1::VerCampanhaPedido::default(), &outra));
    let vista = vista.await.unwrap().into_inner();
    assert!(!vista.licoes[0].feita);
    assert_eq!(vista.missoes[0].estrelas, 2);
    assert!(vista.missoes[1].aberta && !vista.missoes[1].frota.is_empty());
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_malformado_ou_sem_token_nao_luta(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let licao = v1::LutarLicaoPedido {
        chave: "luta".to_owned(),
        licao: 1,
        opcao: 1,
    };
    let missao = v1::LutarMissaoPedido {
        chave: String::new(),
        missao: 1,
    };

    let status = cliente.lutar_licao(com_token(licao.clone(), &token)).await;
    conferir_recusa(
        &status.unwrap_err(),
        Code::InvalidArgument,
        "chave_invalida",
    );
    let status = cliente
        .lutar_missao(com_token(missao.clone(), &token))
        .await;
    conferir_recusa(
        &status.unwrap_err(),
        Code::InvalidArgument,
        "chave_invalida",
    );
    for status in [
        cliente.lutar_licao(versionado(licao)).await.unwrap_err(),
        cliente.lutar_missao(versionado(missao)).await.unwrap_err(),
        cliente
            .ver_campanha(versionado(v1::VerCampanhaPedido::default()))
            .await
            .unwrap_err(),
    ] {
        assert_eq!(status.code(), Code::Unauthenticated);
    }
    let lutas = sqlx::query_scalar!(r#"SELECT count(*) AS "total!" FROM batalha"#);
    assert_eq!(lutas.fetch_one(&banco).await.unwrap(), 0);
}

fn pedir_licao(chave: Uuid, licao: i32, token: &str) -> tonic::Request<v1::LutarLicaoPedido> {
    let pedido = v1::LutarLicaoPedido {
        chave: chave.to_string(),
        licao,
        opcao: 1,
    };
    com_token(pedido, token)
}

fn pedir_missao(chave: Uuid, token: &str) -> tonic::Request<v1::LutarMissaoPedido> {
    let pedido = v1::LutarMissaoPedido {
        chave: chave.to_string(),
        missao: 1,
    };
    com_token(pedido, token)
}

/// Um pedido inválido com a chave da luta que valeu não abre vaga para outra.
#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn recusa_com_a_chave_de_quem_lutou_nao_libera_o_segundo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let chave = Uuid::new_v4();
    cliente
        .lutar_licao(pedir_licao(chave, 1, &token))
        .await
        .unwrap();

    let invalido = cliente.lutar_licao(pedir_licao(chave, 99, &token)).await;
    let segunda = cliente
        .lutar_missao(pedir_missao(Uuid::new_v4(), &token))
        .await;

    conferir_recusa(
        &invalido.unwrap_err(),
        Code::InvalidArgument,
        "licao_invalida",
    );
    conferir_recusa(
        &segunda.unwrap_err(),
        Code::ResourceExhausted,
        "lutas_demais",
    );
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn recusa_com_a_chave_de_uma_luta_em_andamento_nao_libera_o_segundo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let chave = Uuid::new_v4();
    // Segura a primeira luta no meio: ela espera a linha do jogador.
    let mut trava = banco.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM jogador FOR UPDATE")
        .execute(&mut *trava)
        .await
        .unwrap();
    let mut outro = cliente.clone();
    let pedido = pedir_licao(chave, 1, &token);
    let primeira = tokio::spawn(async move { outro.lutar_licao(pedido).await });
    // Só este banco: os outros testes rodam no mesmo PostgreSQL.
    while !sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                        WHERE datname = current_database() AND wait_event_type = 'Lock')",
    )
    .fetch_one(&banco)
    .await
    .unwrap()
    {
        tokio::task::yield_now().await;
    }

    let invalido = cliente.lutar_licao(pedir_licao(chave, 99, &token)).await;
    let segunda = cliente
        .lutar_missao(pedir_missao(Uuid::new_v4(), &token))
        .await;
    trava.commit().await.unwrap();

    conferir_recusa(
        &invalido.unwrap_err(),
        Code::InvalidArgument,
        "licao_invalida",
    );
    conferir_recusa(
        &segunda.unwrap_err(),
        Code::ResourceExhausted,
        "lutas_demais",
    );
    primeira.await.unwrap().unwrap();
}
