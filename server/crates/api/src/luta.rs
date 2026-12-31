//! O que a Arena, o treino, a Academia e a campanha têm em comum: gravar a
//! luta e devolver a guardada quando a chave se repete.

use std::time::SystemTime;

use motor::Peca;
use motor::batalha::{Resultado, Vencedor};
use motor::formacao::Codigo;
use sqlx::types::Json;
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::banco::segundos;
use crate::conteudo::Conteudo;
use crate::erro::{Erro, Motivo};
use crate::limites::{LUTAS_SEM_PREMIO_GUARDADAS, LUTAS_SEM_PREMIO_POR_DIA};
use crate::motor_ativo::{Calculo, MotorAtivo};
use crate::regras::{Premio, Regras};
use crate::resumo::Resumo;
use crate::{eu, time};

/// O que toda luta usa do servidor.
#[derive(Clone, Copy)]
pub struct Recursos<'a> {
    pub banco: &'a PgPool,
    pub motor: &'a MotorAtivo,
    pub regras: &'a Regras,
    pub conteudo: &'a Conteudo,
}

/// O banco não guarda a força do treino.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoGravado {
    Premio,
    Treino,
    Licao,
    Missao,
}

impl TipoGravado {
    pub(crate) fn como_texto(self) -> &'static str {
        match self {
            Self::Premio => "premio",
            Self::Treino => "treino",
            Self::Licao => "licao",
            Self::Missao => "missao",
        }
    }

    fn ler(texto: &str) -> Option<Self> {
        [Self::Premio, Self::Treino, Self::Licao, Self::Missao]
            .into_iter()
            .find(|tipo| tipo.como_texto() == texto)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Luta {
    pub id: Uuid,
    /// Versão do motor que calculou.
    pub motor: i32,
    pub tipo: TipoGravado,
    pub rival: Rival,
    pub time_a: Vec<Peca>,
    pub time_b: Vec<Peca>,
    pub resultado: Resultado,
    /// Vida cheia de cada peça, na numeração dos eventos.
    pub vidas: Vec<f64>,
    pub resumo: Resumo,
    pub ganhou: Premio,
    /// Desta luta, de 1 a 3. Zero fora da campanha e sem vitória.
    pub estrelas: i16,
    pub eu: Placar,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rival {
    pub apelido: String,
    pub nivel: i16,
    pub nivel_medio: f64,
    pub tema: String,
}

/// O jogador agora.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placar {
    pub nivel: i16,
    pub xp: i32,
    pub moedas: i32,
    pub lutas_restantes: i32,
}

/// Luta já calculada, antes de ir para o banco.
pub(crate) struct Nova {
    pub chave: Uuid,
    pub motor: i32,
    pub tipo: TipoGravado,
    /// Time do computador, na Arena e no treino.
    pub computador: Option<i32>,
    /// Número da lição ou da missão.
    pub etapa: Option<i16>,
    pub rival: Rival,
    pub time_a: Vec<Peca>,
    pub time_b: Vec<Peca>,
    pub calculo: Calculo,
    pub ganhou: Premio,
}

impl Nova {
    pub fn concluida(self, id: Uuid, eu: Placar) -> Luta {
        let Calculo {
            resultado,
            vidas,
            resumo,
        } = self.calculo;
        Luta {
            id,
            motor: self.motor,
            tipo: self.tipo,
            rival: self.rival,
            estrelas: estrelas(self.tipo, &self.time_a, &resultado),
            time_a: self.time_a,
            time_b: self.time_b,
            resultado,
            vidas,
            resumo,
            ganhou: self.ganhou,
            eu,
        }
    }
}

/// Pelas naves do jogador que não estão vivas no fim: nenhuma dá 3, uma dá 2, e
/// mais dão 1. A que voltou pelo Hangar está viva.
pub(crate) fn estrelas(tipo: TipoGravado, time: &[Peca], resultado: &Resultado) -> i16 {
    if tipo != TipoGravado::Missao || resultado.vencedor != Vencedor::A {
        return 0;
    }
    let naves = time
        .iter()
        .filter(|peca| matches!(peca.codigo, Codigo::Nave(_)))
        .count();
    match naves.saturating_sub(resultado.naves_vivas[0]) {
        0 => 3,
        1 => 2,
        _ => 1,
    }
}

/// Como em `batalha.resultado`.
fn numero(vencedor: Vencedor) -> i16 {
    match vencedor {
        Vencedor::A => 0,
        Vencedor::B => 1,
        Vencedor::Empate => 2,
    }
}

pub(crate) async fn gravar(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    nova: &Nova,
    agora: SystemTime,
) -> Result<Uuid, Erro> {
    let passos =
        i16::try_from(nova.calculo.resultado.passos).map_err(|e| Erro::Interno(e.to_string()))?;
    let id = sqlx::query_scalar!(
        "INSERT INTO batalha (tipo, chave, atacante_id, computador_id, etapa, nivel, time_a, time_b,
                              motor, resultado, passos, xp_ganho, moedas_ganhas, dia, criada_em)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13,
                 (to_timestamp($14) AT TIME ZONE 'America/Sao_Paulo')::date, to_timestamp($14))
         RETURNING id",
        nova.tipo.como_texto(),
        nova.chave,
        jogador,
        nova.computador,
        nova.etapa,
        nova.rival.nivel,
        time::para_json(&nova.time_a),
        time::para_json(&nova.time_b),
        nova.motor,
        numero(nova.calculo.resultado.vencedor),
        passos,
        nova.ganhou.xp,
        nova.ganhou.moedas,
        segundos(agora)
    )
    .fetch_one(&mut **transacao)
    .await?;
    if nova.ganhou == Premio::default() {
        apagar_antigas(transacao, jogador).await?;
    }
    Ok(id)
}

/// Conta mais um treino, lição ou missão no dia de Brasília e recusa o que passar
/// do teto. Só vale se a luta for gravada: a recusa desfaz a transação.
pub(crate) async fn contar_sem_premio(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    agora: SystemTime,
) -> Result<(), Erro> {
    let hoje = sqlx::query_scalar!(
        "UPDATE jogador
         SET sem_premio = CASE WHEN sem_premio_dia = agora.dia THEN sem_premio + 1 ELSE 1 END,
             sem_premio_dia = agora.dia
         FROM (SELECT (to_timestamp($2) AT TIME ZONE 'America/Sao_Paulo')::date AS dia) AS agora
         WHERE id = $1 RETURNING sem_premio",
        jogador,
        segundos(agora)
    )
    .fetch_one(&mut **transacao)
    .await?;
    if hoje > LUTAS_SEM_PREMIO_POR_DIA {
        return Err(Erro::recusa(
            Motivo::PedidosDemais,
            "lutas_do_dia_encerradas",
            "Você já lutou demais hoje. Volte amanhã.",
        ));
    }
    Ok(())
}

/// Guarda só as mais novas entre as que não pagaram. As pagas ficam: o limite do
/// dia, o rival que não se repete e as moedas dependem delas. A chave de uma apagada
/// já não se repete: o app desiste em menos de um minuto, e chegar a tantas lutas
/// novas leva mais que isso. Se repetisse, seria outra luta, também sem prêmio.
async fn apagar_antigas(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "DELETE FROM batalha WHERE id IN (
           SELECT id FROM batalha
           WHERE atacante_id = $1 AND tipo IN ('treino', 'licao', 'missao')
             AND xp_ganho = 0 AND moedas_ganhas = 0
           ORDER BY criada_em DESC, id OFFSET $2)",
        jogador,
        LUTAS_SEM_PREMIO_GUARDADAS
    )
    .execute(&mut **transacao)
    .await?;
    Ok(())
}

struct Guardada {
    id: Uuid,
    tipo: String,
    etapa: Option<i16>,
    nivel: i16,
    time_a: Json<Vec<Peca>>,
    time_b: Json<Vec<Peca>>,
    motor: i32,
    resultado: i16,
    passos: i16,
    xp_ganho: i16,
    moedas_ganhas: i16,
    apelido: Option<String>,
    tema: Option<String>,
}

/// A luta que já tem esta chave, de qualquer tipo, sem pagar de novo. Os
/// eventos não são guardados: o motor refaz.
pub(crate) async fn repetir(
    transacao: &mut PgTransaction<'_>,
    recursos: Recursos<'_>,
    jogador: Uuid,
    chave: Uuid,
    agora: SystemTime,
) -> Result<Option<Luta>, Erro> {
    let guardada = sqlx::query_as!(
        Guardada,
        r#"SELECT b.id, b.tipo, b.etapa, b.nivel,
                  b.time_a AS "time_a: Json<Vec<Peca>>", b.time_b AS "time_b: Json<Vec<Peca>>",
                  b.motor, b.resultado, b.passos, b.xp_ganho, b.moedas_ganhas,
                  t.apelido AS "apelido?", t.tema AS "tema?"
           FROM batalha b LEFT JOIN time_computador t ON t.id = b.computador_id
           WHERE b.atacante_id = $1 AND b.chave = $2"#,
        jogador,
        chave
    )
    .fetch_optional(&mut **transacao)
    .await?;
    let Some(guardada) = guardada else {
        return Ok(None);
    };
    let sem_rival = || Erro::Interno(format!("a luta {} não diz contra quem foi", guardada.id));
    let tipo = TipoGravado::ler(&guardada.tipo).ok_or_else(sem_rival)?;
    let (apelido, tema) = match (guardada.apelido, guardada.tema, guardada.etapa) {
        (Some(apelido), Some(tema), _) => (apelido, tema),
        (_, _, Some(etapa)) => {
            let nomes = &recursos.regras.rivais_do_conteudo;
            let nome = match tipo {
                TipoGravado::Licao => recursos.conteudo.rival_da_licao(nomes, etapa),
                _ => recursos.conteudo.rival_da_missao(nomes, etapa),
            };
            nome.ok_or_else(sem_rival)?
        }
        _ => return Err(sem_rival()),
    };

    let (time_a, time_b) = (guardada.time_a.0, guardada.time_b.0);
    let Calculo {
        resultado,
        vidas,
        resumo,
    } = recursos
        .motor
        .refazer(transacao, guardada.motor, &time_a, &time_b)
        .await?;
    // Só acontece se a lógica do motor mudou depois da luta.
    if (numero(resultado.vencedor), resultado.passos)
        != (guardada.resultado, guardada.passos.into())
    {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "luta_sem_replay",
            "Esta luta já foi paga, mas não pode mais ser exibida.",
        ));
    }
    Ok(Some(Luta {
        id: guardada.id,
        motor: guardada.motor,
        tipo,
        rival: Rival {
            apelido,
            nivel: guardada.nivel,
            nivel_medio: time::nivel_medio(&time_b),
            tema,
        },
        estrelas: estrelas(tipo, &time_a, &resultado),
        time_a,
        time_b,
        resultado,
        vidas,
        resumo,
        ganhou: Premio {
            xp: guardada.xp_ganho,
            moedas: guardada.moedas_ganhas,
        },
        eu: placar(transacao, recursos.regras, jogador, agora).await?,
    }))
}

pub(crate) async fn placar(
    transacao: &mut PgTransaction<'_>,
    regras: &Regras,
    jogador: Uuid,
    agora: SystemTime,
) -> Result<Placar, sqlx::Error> {
    let lutas_restantes = eu::lutas_restantes(transacao, regras, jogador, agora).await?;
    let dados = sqlx::query!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!", xp, moedas FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    Ok(Placar {
        nivel: dados.nivel,
        xp: dados.xp,
        moedas: dados.moedas,
        lutas_restantes,
    })
}
