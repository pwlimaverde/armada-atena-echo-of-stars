//! O que a luta que paga muda no jogador: experiência, moedas e pontuação.

use motor::Constantes;
use motor::batalha::Vencedor;
use sqlx::PgTransaction;
use uuid::Uuid;

use crate::erro::Erro;
use crate::formacoes;
use crate::moedas::Saldo;
use crate::regras::{Pontuacao, Premio};

const ULTIMO_NIVEL: u8 = 9;

pub(crate) struct NivelEPontos {
    pub nivel: u8,
    pub pontos: i32,
}

pub(crate) async fn nivel_e_pontos(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
) -> Result<NivelEPontos, Erro> {
    let linha = sqlx::query!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!", pontos FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    Ok(NivelEPontos {
        nivel: u8::try_from(linha.nivel).map_err(|erro| Erro::Interno(erro.to_string()))?,
        pontos: linha.pontos,
    })
}

/// Experiência total em que o nível começa, e em que o próximo começa. `None` no
/// último.
pub(crate) fn faixa_de_xp(k: &Constantes, nivel: i16) -> Result<(i32, Option<i32>), Erro> {
    let interno = |erro: std::num::TryFromIntError| Erro::Interno(erro.to_string());
    let nivel = usize::try_from(nivel).map_err(interno)?;
    let comeca = |indice: usize| {
        let nivel = k.niveis.get(indice);
        nivel.map(|nivel| i32::try_from(nivel.experiencia).map_err(interno))
    };
    let atual = nivel
        .checked_sub(1)
        .and_then(comeca)
        .ok_or_else(|| Erro::Interno(format!("nível {nivel} não existe")))??;
    Ok((atual, comeca(nivel).transpose()?))
}

pub(crate) struct Pagamento {
    pub premio: Premio,
    /// Pontuação depois da luta. Subir de nível a devolve à inicial.
    pub pontos: i32,
    /// Como em [`Saldo::receber`].
    pub motivo: &'static str,
    pub referencia: String,
}

/// Paga na transação de quem chama, com a linha do jogador já travada.
pub(crate) async fn premiar(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    regras: &Pontuacao,
    saldo: Saldo,
    pagamento: Pagamento,
) -> Result<(), Erro> {
    let jogador = saldo.jogador();
    let antes = sqlx::query_scalar!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!" FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    let nivel = sqlx::query_scalar!(
        r#"UPDATE jogador SET xp = xp + $2 WHERE id = $1 RETURNING nivel_por_xp(xp) AS "nivel!""#,
        jogador,
        i32::from(pagamento.premio.xp)
    )
    .fetch_one(&mut **transacao)
    .await?;
    let subiu = nivel > antes;
    sqlx::query!(
        "UPDATE jogador SET pontos = $2 WHERE id = $1",
        jogador,
        if subiu {
            regras.inicial
        } else {
            pagamento.pontos
        }
    )
    .execute(&mut **transacao)
    .await?;
    if subiu {
        let nivel = u8::try_from(nivel).map_err(|erro| Erro::Interno(erro.to_string()))?;
        formacoes::iniciar_rank(transacao, k, jogador, nivel).await?;
    }
    saldo
        .receber(
            transacao,
            pagamento.premio.moedas.into(),
            pagamento.motivo,
            &pagamento.referencia,
        )
        .await
}

/// A pontuação do atacante depois da luta. Quem defende não muda.
pub(crate) fn pontos_depois(
    regras: &Pontuacao,
    nivel: u8,
    pontos: i32,
    rival: i32,
    vencedor: Vencedor,
) -> i32 {
    if nivel < ULTIMO_NIVEL {
        return match vencedor {
            Vencedor::A => pontos + regras.por_luta,
            Vencedor::B => pontos - regras.por_luta,
            Vencedor::Empate => pontos,
        };
    }
    let resultado = match vencedor {
        Vencedor::A => 1.0,
        Vencedor::B => 0.0,
        Vencedor::Empate => 0.5,
    };
    let distancia = f64::from(rival) - f64::from(pontos);
    let esperado = 1.0 / (1.0 + 10_f64.powf(distancia / regras.escala_no_nivel_9));
    let novo = f64::from(pontos) + regras.peso_no_nivel_9 * (resultado - esperado);
    // Arredonda como o Math.round do protótipo.
    (novo + 0.5).floor() as i32
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::regras::Regras;

    #[test]
    fn pontuacao_segue_a_regra_de_cada_nivel() {
        let regras = Regras::embutidas().unwrap().arena.pontuacao;
        for (nivel, rival, vencedor, esperado) in [
            (1, 1300, Vencedor::A, 1025),
            (8, 700, Vencedor::B, 975),
            (8, 700, Vencedor::Empate, 1000),
            // Contra um igual, o esperado é meio ponto.
            (9, 1000, Vencedor::A, 1016),
            (9, 1000, Vencedor::Empate, 1000),
            (9, 1000, Vencedor::B, 984),
            // 400 acima: o esperado é 1/11.
            (9, 1400, Vencedor::A, 1029),
            (9, 1400, Vencedor::B, 997),
        ] {
            let pontos = pontos_depois(&regras, nivel, 1000, rival, vencedor);
            assert_eq!(pontos, esperado, "nível {nivel}, {rival}, {vencedor:?}");
        }
    }
}
