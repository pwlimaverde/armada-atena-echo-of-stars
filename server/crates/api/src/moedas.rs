//! Saldo do jogador. Todo gasto ou ganho grava o saldo e o `movimento_moedas` juntos.

use sqlx::PgTransaction;
use uuid::Uuid;

use crate::erro::{Erro, Motivo};

/// Saldo com a linha do jogador travada até o fim da transação: pedidos
/// simultâneos da mesma conta esperam a vez. Só nasce de [`travar`].
pub struct Saldo {
    jogador: Uuid,
    moedas: i32,
}

pub async fn travar(transacao: &mut PgTransaction<'_>, jogador: Uuid) -> Result<Saldo, Erro> {
    let moedas = sqlx::query_scalar!(
        "SELECT moedas FROM jogador WHERE id = $1 FOR UPDATE",
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    Ok(Saldo { jogador, moedas })
}

impl Saldo {
    /// `motivo` e `referencia` não se repetem no mesmo jogador: o banco recusa
    /// a segunda cobrança da mesma coisa.
    pub async fn gastar(
        self,
        transacao: &mut PgTransaction<'_>,
        custo: i32,
        motivo: &str,
        referencia: &str,
    ) -> Result<(), Erro> {
        if self.moedas < custo {
            return Err(Erro::recusa(
                Motivo::CondicaoNaoAtendida,
                "moedas_insuficientes",
                format!("Custa {custo} moedas, e você tem {}.", self.moedas),
            ));
        }
        sqlx::query!(
            "UPDATE jogador SET moedas = moedas - $2 WHERE id = $1",
            self.jogador,
            custo
        )
        .execute(&mut **transacao)
        .await?;
        sqlx::query!(
            "INSERT INTO movimento_moedas (jogador_id, valor, motivo, referencia)
             VALUES ($1, -$2::integer, $3, $4)",
            self.jogador,
            custo,
            motivo,
            referencia
        )
        .execute(&mut **transacao)
        .await?;
        Ok(())
    }

    /// Prêmio ganho jogando. `motivo` e `referencia` como em [`Self::gastar`].
    pub async fn receber(
        self,
        transacao: &mut PgTransaction<'_>,
        valor: i32,
        motivo: &str,
        referencia: &str,
    ) -> Result<(), Erro> {
        sqlx::query!(
            "UPDATE jogador SET moedas = moedas + $2 WHERE id = $1",
            self.jogador,
            valor
        )
        .execute(&mut **transacao)
        .await?;
        sqlx::query!(
            "INSERT INTO movimento_moedas (jogador_id, valor, motivo, referencia)
             VALUES ($1, $2, $3, $4)",
            self.jogador,
            valor,
            motivo,
            referencia
        )
        .execute(&mut **transacao)
        .await?;
        Ok(())
    }

    pub fn jogador(&self) -> Uuid {
        self.jogador
    }
}
