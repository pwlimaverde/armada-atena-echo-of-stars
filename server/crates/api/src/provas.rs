//! Campo de provas: duas formações do jogador, uma contra a outra. Não grava a
//! luta, não paga e não conta no dia.

use std::time::SystemTime;

use motor::Peca;
use uuid::Uuid;

use crate::erro::{Erro, Motivo};
use crate::formacoes::{self, Vaga};
use crate::luta::{self, Placar, Recursos};
use crate::motor_ativo::Calculo;

/// Duas vagas diferentes do mesmo rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pedido {
    vagas: [Vaga; 2],
}

impl Pedido {
    pub fn ler(rank: i32, vaga_a: i32, vaga_b: i32) -> Result<Self, Erro> {
        let vagas = [Vaga::ler(rank, vaga_a)?, Vaga::ler(rank, vaga_b)?];
        if vagas[0] == vagas[1] {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "vagas_iguais",
                "Escolha duas formações diferentes.",
            ));
        }
        Ok(Self { vagas })
    }
}

/// As duas lutas, já calculadas.
#[derive(Debug, Clone, PartialEq)]
pub struct Provas {
    /// Versão do motor que calculou.
    pub motor: i32,
    /// Nível cujos limites valem no rank.
    pub nivel: u8,
    pub tema: String,
    /// Os times das vagas pedidas, na ordem do pedido.
    pub times: [Vec<Peca>; 2],
    pub luta: Calculo,
    /// O segundo time no lado A, e o primeiro, no B.
    pub trocada: Calculo,
    pub eu: Placar,
}

pub async fn lutar(
    recursos: Recursos<'_>,
    jogador: Uuid,
    pedido: Pedido,
    agora: SystemTime,
) -> Result<Provas, Erro> {
    let motor = recursos.motor;
    let versao = motor.versao(recursos.banco).await?;
    let mut transacao = recursos.banco.begin().await?;
    let (nivel, times) =
        formacoes::times_das_vagas(&mut transacao, motor.constantes(), jogador, pedido.vagas)
            .await?;
    let tema = sqlx::query_scalar!("SELECT tema FROM jogador WHERE id = $1", jogador)
        .fetch_one(&mut *transacao)
        .await?;
    let eu = luta::placar(&mut transacao, recursos.regras, jogador, agora).await?;
    // Só leu: a conta das lutas não precisa segurar a conexão.
    transacao.rollback().await?;

    let [a, b] = &times;
    let luta = motor.simular(a, b).await?;
    let trocada = motor.simular(b, a).await?;
    Ok(Provas {
        motor: versao,
        nivel,
        tema,
        times,
        luta,
        trocada,
        eu,
    })
}
