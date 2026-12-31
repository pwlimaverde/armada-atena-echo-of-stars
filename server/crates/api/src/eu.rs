//! O próprio jogador: consultar, e trocar apelido ou tema.

use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::banco::segundos;
use crate::conta::{Apelido, apelido_em_uso};
use crate::erro::{Erro, Motivo};
use crate::regras::Regras;

/// Grátis para todos.
const TEMA_GRATIS: &str = "neb";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Eu {
    pub apelido: String,
    pub nivel: i16,
    pub xp: i32,
    pub moedas: i32,
    pub modelos: Vec<Modelo>,
    pub formacoes: Vec<Formacao>,
    /// Lutas com prêmio que restam no dia de Brasília.
    pub lutas_restantes: i32,
    pub tema: String,
    pub temas: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modelo {
    pub peca: String,
    pub nivel: i16,
    pub atributos: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Formacao {
    pub rank: i16,
    pub vaga: i16,
    pub ativa: bool,
    pub naves: Json<Vec<NaveSalva>>,
    pub modulos: Json<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NaveSalva {
    #[serde(rename = "p")]
    pub peca: String,
    #[serde(rename = "q")]
    pub quadrante: String,
    #[serde(rename = "d")]
    pub defletor: bool,
}

/// O que trocar. `None` fica como está.
#[derive(Debug, Clone, Default)]
pub struct Troca {
    pub apelido: Option<Apelido>,
    pub tema: Option<String>,
}

pub async fn ver(
    banco: &PgPool,
    regras: &Regras,
    jogador: Uuid,
    agora: SystemTime,
) -> Result<Eu, Erro> {
    // Todas as leituras do mesmo instante: uma compra no meio não mostra saldo
    // de antes com peça de depois.
    let mut transacao = banco.begin().await?;
    sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
        .execute(&mut *transacao)
        .await?;

    let dados = sqlx::query!(
        r#"SELECT apelido, nivel_por_xp(xp) AS "nivel!", xp, moedas, tema
           FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut *transacao)
    .await?;
    let modelos = sqlx::query_as!(
        Modelo,
        "SELECT peca, nivel, atributos FROM modelo_jogador WHERE jogador_id = $1 ORDER BY peca",
        jogador
    )
    .fetch_all(&mut *transacao)
    .await?;
    let formacoes = sqlx::query_as!(
        Formacao,
        r#"SELECT rank, vaga, ativa, naves AS "naves: Json<Vec<NaveSalva>>",
                  modulos AS "modulos: Json<Vec<String>>"
           FROM formacao WHERE jogador_id = $1 ORDER BY rank, vaga"#,
        jogador
    )
    .fetch_all(&mut *transacao)
    .await?;
    let lutas_restantes = lutas_restantes(&mut transacao, regras, jogador, agora).await?;
    let temas = temas(&mut transacao, jogador).await?;
    transacao.commit().await?;

    Ok(Eu {
        apelido: dados.apelido,
        nivel: dados.nivel,
        xp: dados.xp,
        moedas: dados.moedas,
        modelos,
        formacoes,
        lutas_restantes,
        tema: dados.tema,
        temas,
    })
}

/// Lutas com prêmio que restam no dia de Brasília.
pub(crate) async fn lutas_restantes(
    transacao: &mut PgTransaction<'_>,
    regras: &Regras,
    jogador: Uuid,
    agora: SystemTime,
) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar!(
        r#"SELECT GREATEST($3::integer - count(*), 0)::integer AS "restam!"
           FROM batalha
           WHERE atacante_id = $1 AND tipo = 'premio'
             AND dia = (to_timestamp($2) AT TIME ZONE 'America/Sao_Paulo')::date"#,
        jogador,
        segundos(agora),
        regras.lutas_com_premio_por_dia
    )
    .fetch_one(&mut **transacao)
    .await
}

/// Troca tudo o que foi pedido, ou nada.
pub async fn alterar(banco: &PgPool, jogador: Uuid, troca: &Troca) -> Result<(), Erro> {
    if troca.apelido.is_none() && troca.tema.is_none() {
        return Err(Erro::recusa(
            Motivo::PedidoMalformado,
            "nada_para_alterar",
            "Escolha um apelido ou um tema.",
        ));
    }

    let mut transacao = banco.begin().await?;
    if let Some(tema) = &troca.tema
        && !temas(&mut transacao, jogador).await?.contains(tema)
    {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "tema_nao_liberado",
            "Você ainda não tem este tema.",
        ));
    }
    sqlx::query!(
        "UPDATE jogador SET apelido = COALESCE($2, apelido), tema = COALESCE($3, tema)
         WHERE id = $1",
        jogador,
        troca.apelido.as_ref().map(Apelido::como_texto),
        troca.tema.as_deref()
    )
    .execute(&mut *transacao)
    .await
    .map_err(apelido_em_uso)?;
    transacao.commit().await?;
    Ok(())
}

/// O grátis e os das compras pagas. A loja (fase 8) grava em `compra.item` o código do tema.
async fn temas(transacao: &mut PgTransaction<'_>, jogador: Uuid) -> Result<Vec<String>, Erro> {
    let comprados = sqlx::query_scalar!(
        r#"SELECT item AS "item!" FROM item_do_jogador WHERE jogador_id = $1 ORDER BY item"#,
        jogador
    )
    .fetch_all(&mut **transacao)
    .await?;
    Ok([TEMA_GRATIS.to_owned()]
        .into_iter()
        .chain(comprados)
        .collect())
}
