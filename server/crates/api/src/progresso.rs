//! O que a luta com prêmio muda no jogador: experiência, moedas e pontuação.

use motor::Constantes;
use motor::batalha::Vencedor;
use sqlx::PgTransaction;
use uuid::Uuid;

use crate::erro::Erro;
use crate::formacoes;
use crate::moedas::Saldo;
use crate::regras::{Pontuacao, Premio};

const ULTIMO_NIVEL: u8 = 9;

/// Paga na transação de quem chama, com a linha do jogador já travada.
pub(crate) async fn premiar(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    regras: &Pontuacao,
    saldo: Saldo,
    premio: Premio,
    pontos: i32,
    batalha: Uuid,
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
        i32::from(premio.xp)
    )
    .fetch_one(&mut **transacao)
    .await?;
    let subiu = nivel > antes;
    sqlx::query!(
        "UPDATE jogador SET pontos = $2 WHERE id = $1",
        jogador,
        if subiu { regras.inicial } else { pontos }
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
            premio.moedas.into(),
            "batalha",
            &batalha.to_string(),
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
