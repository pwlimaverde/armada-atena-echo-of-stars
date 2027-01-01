//! Salvar e ativar formações, pelo cliente que o app usa.

#[path = "comum/cliente.rs"]
mod cliente;
mod comum;

use api::servidor::Opcoes;
use cliente::{Cliente, com_token, conectar, conferir_recusa, criar, versionado};
use contrato::v1::{
    AtivarFormacaoPedido, Eu, Formacao, NaveMontada, SalvarFormacaoPedido, SubirModeloPedido,
    VerEuPedido,
};
use sqlx::PgPool;
use tokio::task::JoinSet;
use tonic::{Code, Status};

/// Cada nave é `peça quadrante`, com `+` no fim se leva defletor.
fn pedido(rank: i32, vaga: i32, naves: &[&str], modulos: &[&str]) -> SalvarFormacaoPedido {
    SalvarFormacaoPedido {
        rank,
        vaga,
        naves: naves.iter().map(|texto| nave(texto)).collect(),
        modulos: modulos.iter().map(|&modulo| modulo.to_owned()).collect(),
    }
}

fn nave(texto: &str) -> NaveMontada {
    let (peca, quadrante) = texto.split_once(' ').unwrap();
    NaveMontada {
        peca: peca.to_owned(),
        quadrante: quadrante.trim_end_matches('+').to_owned(),
        defletor: quadrante.ends_with('+'),
    }
}

async fn salvar(
    cliente: &mut Cliente,
    token: &str,
    pedido: SalvarFormacaoPedido,
) -> Result<Eu, Status> {
    let resposta = cliente.salvar_formacao(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

async fn ativar(cliente: &mut Cliente, token: &str, rank: i32, vaga: i32) -> Result<Eu, Status> {
    let pedido = AtivarFormacaoPedido { rank, vaga };
    let resposta = cliente.ativar_formacao(com_token(pedido, token)).await?;
    Ok(resposta.into_inner())
}

async fn ver(cliente: &mut Cliente, token: &str) -> Eu {
    let resposta = cliente.ver_eu(com_token(VerEuPedido {}, token)).await;
    resposta.unwrap().into_inner()
}

/// Rank e vaga das ativas.
fn ativas(eu: &Eu) -> Vec<(i32, i32)> {
    let ativas = eu.formacoes.iter().filter(|formacao| formacao.ativa);
    ativas
        .map(|formacao| (formacao.rank, formacao.vaga))
        .collect()
}

async fn mudar_xp(banco: &PgPool, xp: i32) {
    sqlx::query!("UPDATE jogador SET xp = $1", xp)
        .execute(banco)
        .await
        .unwrap();
}

/// Rank, naves, encaixes e vagas.
fn limites(eu: &Eu) -> Vec<(i32, i32, i32, i32)> {
    let limites = eu.limites.iter();
    limites
        .map(|x| (x.rank, x.naves, x.encaixes, x.vagas))
        .collect()
}

/// Peças no nível 1, por fora da compra.
async fn dar_pecas(banco: &PgPool, naves: &[&str], modulos: &[&str]) {
    for (pecas, atributos) in [(naves, "L"), (modulos, "")] {
        let pecas: Vec<_> = pecas.iter().map(|&peca| peca.to_owned()).collect();
        sqlx::query!(
            "INSERT INTO modelo_jogador (jogador_id, peca, atributos)
             SELECT id, peca, $2 FROM jogador, UNNEST($1::text[]) AS peca",
            &pecas,
            atributos
        )
        .execute(banco)
        .await
        .unwrap();
    }
}

/// `completa` e nível médio da vaga do Bronze.
async fn situacao(banco: &PgPool, vaga: i16) -> (bool, String) {
    let linha = sqlx::query!(
        r#"SELECT completa, nivel_medio::text AS "medio!" FROM formacao
           WHERE rank = 0 AND vaga = $1"#,
        vaga
    )
    .fetch_one(banco)
    .await
    .unwrap();
    (linha.completa, linha.medio)
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn formacao_salva_volta_igual_e_so_ataca_depois_de_ativada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let nova = pedido(0, 2, &["si S1F+", "fc C3M"], &["br", "al"]);

    let eu = salvar(&mut cliente, &token, nova.clone()).await.unwrap();

    assert_eq!(
        eu.formacoes[1],
        Formacao {
            rank: 0,
            vaga: 2,
            ativa: false,
            naves: nova.naves,
            modulos: nova.modulos,
        }
    );
    assert_eq!(ativas(&eu), [(0, 1)]);
    assert_eq!(situacao(&banco, 2).await, (true, "1.000".to_owned()));

    let eu = ativar(&mut cliente, &token, 0, 2).await.unwrap();
    assert_eq!(ativas(&eu), [(0, 2)]);
    // Repetir não muda nada.
    assert_eq!(ativar(&mut cliente, &token, 0, 2).await.unwrap(), eu);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn formacao_invalida_recebe_a_mensagem_da_regra_e_nao_e_gravada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_pecas(&banco, &[], &["ha"]).await;
    let antes = ver(&mut cliente, &token).await;

    let casos: [(&[&str], &[&str], &str, &str); 9] = [
        (
            &["fc C1F", "si C1M", "sa C1T"],
            &[],
            "naves_demais",
            "Seu nível permite 2 naves, e a formação usa 3.",
        ),
        (
            &["fc C1F", "fc C1M"],
            &[],
            "nave_repetida",
            "A formação só aceita uma nave de cada modelo.",
        ),
        (
            &["fc C2T"],
            &[],
            "quadrante_da_nave_mae",
            "O quadrante C2T é da nave-mãe.",
        ),
        (
            &["fc C1F", "si C1F"],
            &[],
            "quadrante_repetido",
            "Cada quadrante só aceita uma nave.",
        ),
        (
            &["fc C1F"],
            &["al", "al", "al"],
            "modulos_demais",
            "O limite deste módulo é 2, e a formação usa 3.",
        ),
        (
            &["fc C1F"],
            &["ha", "ha"],
            "modulos_demais",
            "O limite deste módulo é 1, e a formação usa 2.",
        ),
        (
            &["fc C1F+", "si C1M+"],
            &["al", "br"],
            "encaixes_demais",
            "Sua nave-mãe tem 3 encaixes, e a formação usa 4.",
        ),
        (
            &["fi C1F"],
            &[],
            "peca_nao_liberada",
            "A formação usa uma peça que você ainda não liberou.",
        ),
        (
            &["fc C1F"],
            &["bo"],
            "peca_nao_liberada",
            "A formação usa uma peça que você ainda não liberou.",
        ),
    ];
    for (naves, modulos, erro, mensagem) in casos {
        let recusa = salvar(&mut cliente, &token, pedido(0, 1, naves, modulos)).await;
        let status = recusa.unwrap_err();
        conferir_recusa(&status, Code::FailedPrecondition, erro);
        assert_eq!(status.message(), mensagem);
    }

    assert_eq!(ver(&mut cliente, &token).await, antes);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedido_malformado_e_recusado(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    for (pedido, erro) in [
        (pedido(0, 0, &[], &[]), "vaga_invalida"),
        (pedido(0, 4, &[], &[]), "vaga_invalida"),
        (pedido(3, 1, &[], &[]), "vaga_invalida"),
        (pedido(0, 1, &["xx C1F"], &[]), "peca_invalida"),
        (pedido(0, 1, &["fc C4F"], &[]), "quadrante_invalido"),
        (pedido(0, 1, &["al C1F"], &[]), "peca_fora_do_lugar"),
        (pedido(0, 1, &[], &["fc"]), "peca_fora_do_lugar"),
        (pedido(0, 1, &[], &["m"]), "peca_fora_do_lugar"),
        (pedido(0, 1, &[], &["al"; 33]), "formacao_grande_demais"),
        (pedido(0, 1, &["fc C1F"; 33], &[]), "formacao_grande_demais"),
    ] {
        let status = salvar(&mut cliente, &token, pedido).await.unwrap_err();
        conferir_recusa(&status, Code::InvalidArgument, erro);
    }
    let status = ativar(&mut cliente, &token, 0, 4).await.unwrap_err();
    conferir_recusa(&status, Code::InvalidArgument, "vaga_invalida");
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn incompleta_e_salva_e_continua_ativa_mas_nao_pode_ser_ativada(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    assert!(situacao(&banco, 1).await.0);

    let so_uma = pedido(0, 1, &["fc C1F"], &[]);
    let eu = salvar(&mut cliente, &token, so_uma).await.unwrap();
    assert_eq!(ativas(&eu), [(0, 1)]);
    assert!(!situacao(&banco, 1).await.0);

    let vazia = pedido(0, 2, &[], &[]);
    salvar(&mut cliente, &token, vazia).await.unwrap();
    let status = ativar(&mut cliente, &token, 0, 2).await.unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "naves_faltando");
    assert_eq!(
        status.message(),
        "Para lutar, a formação precisa de 2 naves, e tem 0."
    );
    let status = ativar(&mut cliente, &token, 0, 3).await.unwrap_err();
    conferir_recusa(&status, Code::FailedPrecondition, "vaga_vazia");
    assert_eq!(ativas(&ver(&mut cliente, &token).await), [(0, 1)]);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn rank_futuro_e_recusado_e_o_antigo_usa_os_limites_dele(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    dar_pecas(&banco, &[], &["bo", "bg"]).await;
    let tres = ["fc C1F", "si C1M", "sa C1T"];

    // Nível 3, o último do Bronze.
    mudar_xp(&banco, 199).await;
    let futura = salvar(&mut cliente, &token, pedido(1, 1, &tres, &[])).await;
    conferir_recusa(
        &futura.unwrap_err(),
        Code::FailedPrecondition,
        "rank_futuro",
    );
    let futura = ativar(&mut cliente, &token, 1, 1).await;
    conferir_recusa(
        &futura.unwrap_err(),
        Code::FailedPrecondition,
        "rank_futuro",
    );

    // Nível 4: 3 naves e 6 encaixes na Prata, e ainda 2 e 5 no Bronze.
    mudar_xp(&banco, 200).await;
    let seis = ["al", "al", "br", "br", "bo", "bo"];
    salvar(&mut cliente, &token, pedido(1, 1, &tres, &seis))
        .await
        .unwrap();
    let eu = ativar(&mut cliente, &token, 1, 1).await.unwrap();
    assert_eq!(ativas(&eu), [(0, 1), (1, 1)], "uma ativa por rank");

    salvar(&mut cliente, &token, pedido(0, 1, &tres[..2], &seis[..5]))
        .await
        .unwrap();
    for (naves, modulos, erro) in [
        (&tres[..], &seis[..5], "naves_demais"),
        (&tres[..2], &seis[..], "encaixes_demais"),
    ] {
        let status = salvar(&mut cliente, &token, pedido(0, 1, naves, modulos)).await;
        conferir_recusa(&status.unwrap_err(), Code::FailedPrecondition, erro);
    }
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn modulo_e_defletor_repetidos_pesam_uma_vez_no_nivel_medio(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    mudar_xp(&banco, 40).await;
    sqlx::query!("UPDATE modelo_jogador SET nivel = 2 WHERE peca = 'al'")
        .execute(&banco)
        .await
        .unwrap();
    sqlx::query!("UPDATE jogador SET moedas = 100")
        .execute(&banco)
        .await
        .unwrap();

    // Modelos usados: fc 1, sa 1, al 2 e defletor 1. Contando repetidos, daria 1,333.
    let repetida = pedido(0, 1, &["fc C1F+", "sa C1T+"], &["al", "al"]);
    salvar(&mut cliente, &token, repetida).await.unwrap();
    assert_eq!(situacao(&banco, 1).await, (true, "1.250".to_owned()));

    // Com o defletor no 2: 6 em 4. Contando repetidos, daria 1,667.
    let defletor = SubirModeloPedido {
        peca: "m".to_owned(),
        nivel: 2,
        atributo: String::new(),
    };
    cliente
        .subir_modelo(com_token(defletor, &token))
        .await
        .unwrap();
    assert_eq!(situacao(&banco, 1).await, (true, "1.500".to_owned()));
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn pedidos_simultaneos_deixam_uma_ativa(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let naves = ["fc C1F", "si C1M"];

    let mut pedidos = JoinSet::new();
    for i in 0..12 {
        let (mut cliente, token) = (cliente.clone(), token.clone());
        let vaga = i % 3 + 1;
        let formacao = pedido(0, vaga, &naves, &[]);
        pedidos.spawn(async move {
            salvar(&mut cliente, &token, formacao).await?;
            ativar(&mut cliente, &token, 0, vaga).await
        });
    }
    for resposta in pedidos.join_all().await {
        assert_eq!(ativas(&resposta.unwrap()).len(), 1);
    }

    assert_eq!(ver(&mut cliente, &token).await.formacoes.len(), 3);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn formacao_de_outro_jogador_nao_muda_e_sem_token_e_recusado(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;
    let outro = criar(&mut cliente, "Quasar").await;
    let antes = ver(&mut cliente, &outro).await;
    let nova = pedido(0, 2, &["si S1F", "fc C3M"], &[]);

    salvar(&mut cliente, &token, nova.clone()).await.unwrap();
    ativar(&mut cliente, &token, 0, 2).await.unwrap();
    assert_eq!(ver(&mut cliente, &outro).await, antes);

    let ativacao = AtivarFormacaoPedido { rank: 0, vaga: 1 };
    for status in [
        cliente.salvar_formacao(versionado(nova)).await.unwrap_err(),
        cliente
            .ativar_formacao(versionado(ativacao))
            .await
            .unwrap_err(),
    ] {
        conferir_recusa(&status, Code::Unauthenticated, "token_invalido");
    }
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn eu_traz_os_limites_de_cada_rank_alcancado_e_de_cada_modulo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    let eu = ver(&mut cliente, &token).await;
    assert_eq!(limites(&eu), [(0, 2, 3, 3)]);
    let modulos = eu.limites_dos_modulos.iter();
    let modulos: Vec<_> = modulos.map(|x| (x.peca.as_str(), x.maximo)).collect();
    let esperados = [
        ("br", 2),
        ("bo", 2),
        ("bg", 2),
        ("al", 2),
        ("am", 2),
        ("ab", 2),
        ("be", 2),
        ("ha", 1),
    ];
    assert_eq!(modulos, esperados);

    // Nível 8: o rank antigo para no último nível dele.
    mudar_xp(&banco, 1050).await;
    let eu = ver(&mut cliente, &token).await;
    assert_eq!(limites(&eu), [(0, 2, 5, 3), (1, 3, 8, 3), (2, 5, 10, 3)]);
}

#[sqlx::test(migrator = "api::banco::MIGRADOR")]
async fn eu_traz_onde_o_nivel_comeca_e_onde_comeca_o_proximo(banco: PgPool) {
    let mut cliente = conectar(&banco, Opcoes::default()).await;
    let token = criar(&mut cliente, "Cometa").await;

    for (xp, nivel, do_nivel, do_proximo) in [
        (0, 1, 0, 40),
        (39, 1, 0, 40),
        (40, 2, 40, 100),
        (1399, 8, 1050, 1400),
        (1400, 9, 1400, 0),
    ] {
        mudar_xp(&banco, xp).await;
        let eu = ver(&mut cliente, &token).await;
        assert_eq!(
            (eu.nivel, eu.xp_do_nivel, eu.xp_do_proximo_nivel),
            (nivel, do_nivel, do_proximo),
            "{xp}"
        );
    }
}
