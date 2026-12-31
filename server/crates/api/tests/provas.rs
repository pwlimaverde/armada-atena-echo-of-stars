//! Campo de provas, pelo cliente que o app usa.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use std::time::Duration;

use api::servidor::Opcoes;
use cliente::{Cliente, com_token, conectar, conferir_recusa, criar, versionado};
use contrato::v1::{
    self, LutarProvasPedido, NaveMontada, Provas, SalvarFormacaoPedido, VerEuPedido,
};
use sqlx::PgPool;
use tonic::{Code, Status};

/// Mais que o segundo entre lutas da conta.
const ENTRE_LUTAS: Duration = Duration::from_millis(1100);

async fn salvar(cliente: &mut Cliente, token: &str, vaga: i32, naves: &[(&str, &str)]) {
    let pedido = SalvarFormacaoPedido {
        rank: 0,
        vaga,
        naves: naves
            .iter()
            .map(|&(peca, quadrante)| NaveMontada {
                peca: peca.to_owned(),
                quadrante: quadrante.to_owned(),
                defletor: false,
            })
            .collect(),
        modulos: vec!["br".to_owned()],
    };
    let salva = cliente.salvar_formacao(com_token(pedido, token)).await;
    salva.unwrap();
}

async fn provar(
    cliente: &mut Cliente,
    token: &str,
    (rank, vaga_a, vaga_b): (i32, i32, i32),
) -> Result<Provas, Status> {
    let pedido = LutarProvasPedido {
        rank,
        vaga_a,
        vaga_b,
    };
    let resposta = cliente.lutar_provas(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

fn codigos(time: &[v1::PecaDaLuta]) -> Vec<(&str, i32)> {
    time.iter().map(|x| (x.peca.as_str(), x.nivel)).collect()
}

/// Lutas gravadas, movimentos de moeda e lutas sem prêmio contadas hoje.
async fn rastro(banco: &PgPool) -> (i64, i64, i32) {
    let linha = sqlx::query!(
        r#"SELECT (SELECT count(*) FROM batalha) AS "lutas!",
                  (SELECT count(*) FROM movimento_moedas) AS "movimentos!",
                  (SELECT sum(sem_premio)::integer FROM jogador) AS "contadas!""#
    )
    .fetch_one(banco)
    .await
    .unwrap();
    (linha.lutas, linha.movimentos, linha.contadas)
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn duas_formacoes_lutam_dos_dois_lados_com_as_pecas_de_agora_sem_deixar_rastro(
    banco: PgPool,
) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    salvar(&mut cliente, &token, 2, &[("si", "S1F"), ("fc", "C3M")]).await;
    let antes = rastro(&banco).await;
    let eu = cliente.ver_eu(com_token(VerEuPedido {}, &token)).await;
    let eu = eu.unwrap().into_inner();
    // Subiu depois de salvar: vale o nível de agora.
    sqlx::query!("UPDATE modelo_jogador SET nivel = 2 WHERE peca = 'br'")
        .execute(&banco)
        .await
        .unwrap();

    let provas = provar(&mut cliente, &token, (0, 1, 2)).await.unwrap();

    let (luta, trocada) = (provas.luta.unwrap(), provas.trocada.unwrap());
    assert_eq!(
        codigos(&luta.time_a),
        [("t", 1), ("fc", 1), ("sa", 1), ("al", 1), ("br", 2)]
    );
    assert_eq!(
        codigos(&luta.time_b),
        [("t", 1), ("si", 1), ("fc", 1), ("br", 2)]
    );
    assert_eq!(
        (&trocada.time_a, &trocada.time_b),
        (&luta.time_b, &luta.time_a)
    );
    assert_ne!(luta.id, trocada.id);
    for luta in [&luta, &trocada] {
        assert_eq!(luta.tipo(), v1::TipoDeLuta::Provas);
        assert_ne!(luta.resultado(), v1::ResultadoDaLuta::NaoInformado);
        assert!(!luta.eventos.as_ref().unwrap().passos.is_empty());
        assert_eq!(luta.vidas.len(), 6);
        assert_eq!(luta.ganhou, Some(v1::Ganho::default()));
        let rival = luta.rival.as_ref().unwrap();
        assert_eq!((rival.computador, rival.tema.as_str()), (false, "neb"));
        let placar = luta.eu.as_ref().unwrap();
        assert_eq!(
            (placar.xp, placar.moedas, placar.lutas_restantes),
            (eu.xp, eu.moedas, eu.lutas_restantes)
        );
    }
    assert_eq!(rastro(&banco).await, antes);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn recusa_nao_ocupa_o_segundo_e_diz_o_motivo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    salvar(&mut cliente, &token, 2, &[("si", "S1F"), ("fc", "C3M")]).await;
    salvar(&mut cliente, &token, 3, &[("si", "S1F")]).await;

    // Sem espera entre elas: nenhuma é "lutas_demais".
    for (vagas, codigo, erro) in [
        ((0, 1, 1), Code::InvalidArgument, "vagas_iguais"),
        ((0, 1, 4), Code::InvalidArgument, "vaga_invalida"),
        ((3, 1, 2), Code::InvalidArgument, "vaga_invalida"),
        ((1, 1, 2), Code::FailedPrecondition, "rank_futuro"),
        ((0, 1, 3), Code::FailedPrecondition, "naves_faltando"),
        ((0, 3, 1), Code::FailedPrecondition, "naves_faltando"),
    ] {
        let status = provar(&mut cliente, &token, vagas).await.unwrap_err();
        conferir_recusa(&status, codigo, erro);
    }
    provar(&mut cliente, &token, (0, 1, 2)).await.unwrap();
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn vaga_vazia_e_recusada_mesmo_se_outro_jogador_a_tem(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outro = criar(&mut cliente, "Quasar").await;
    salvar(&mut cliente, &outro, 2, &[("si", "S1F"), ("fc", "C3M")]).await;

    let status = provar(&mut cliente, &token, (0, 1, 2)).await.unwrap_err();

    conferir_recusa(&status, Code::FailedPrecondition, "vaga_vazia");
    let pedido = LutarProvasPedido {
        rank: 0,
        vaga_a: 1,
        vaga_b: 2,
    };
    let status = cliente.lutar_provas(versionado(pedido)).await.unwrap_err();
    conferir_recusa(&status, Code::Unauthenticated, "token_invalido");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn conta_uma_no_limite_de_uma_luta_por_segundo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    salvar(&mut cliente, &token, 2, &[("si", "S1F"), ("fc", "C3M")]).await;
    let (mut a, mut b) = (cliente.clone(), cliente.clone());

    let (um, outro) = tokio::join!(
        provar(&mut a, &token, (0, 1, 2)),
        provar(&mut b, &token, (0, 1, 2)),
    );

    let recusas: Vec<_> = [&um, &outro]
        .into_iter()
        .filter_map(|resposta| resposta.as_ref().err())
        .collect();
    assert_eq!(recusas.len(), 1);
    conferir_recusa(recusas[0], Code::ResourceExhausted, "lutas_demais");
    tokio::time::sleep(ENTRE_LUTAS).await;
    provar(&mut cliente, &token, (0, 2, 1)).await.unwrap();
}
