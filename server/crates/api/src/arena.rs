//! Lutar na Arena, com prêmio, e no treino.
//!
//! O rival só sai daqui em [`Luta`], depois do `commit`: com a luta decidida e
//! paga. Por enquanto, todo rival é do computador.

use std::time::SystemTime;

use motor::batalha::Vencedor;
use sqlx::PgTransaction;
use uuid::Uuid;

use crate::banco::segundos;
use crate::computador::{TimeDoComputador, montar_time};
use crate::erro::{Erro, Motivo};
use crate::luta::{self, Luta, Nova, Recursos, Rival, TipoGravado};
use crate::motor_ativo::MotorAtivo;
use crate::progresso::{self, Pagamento};
use crate::regras::{Premio, Regras, Treino};
use crate::{eu, formacoes, moedas, time};

/// Erro de conta em `f64`: 0,1 de diferença ainda vale.
const FOLGA: f64 = 1e-9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Forca {
    Facil,
    Parecido,
    Dificil,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Premio,
    Treino(Forca),
}

#[derive(Debug, Clone, Copy)]
pub struct Pedido {
    /// Do jogo, uma por luta: repetir devolve a luta guardada.
    pub chave: Uuid,
    pub tipo: Tipo,
}

pub async fn lutar(
    recursos: Recursos<'_>,
    jogador: Uuid,
    pedido: &Pedido,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let Recursos { motor, regras, .. } = recursos;
    let versao = motor.versao(recursos.banco).await?;
    let mut transacao = recursos.banco.begin().await?;
    // Pedidos simultâneos do mesmo jogador esperam aqui, antes de contar as lutas.
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    if let Some(repetida) =
        luta::repetir(&mut transacao, recursos, jogador, pedido.chave, agora).await?
    {
        return Ok(repetida);
    }
    conferir_primeira_licao(&mut transacao, jogador).await?;
    let restam = eu::lutas_restantes(&mut transacao, regras, jogador, agora).await?;
    if pedido.tipo == Tipo::Premio && restam == 0 {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "premios_do_dia_encerrados",
            "As lutas com prêmio de hoje acabaram. O treino continua livre.",
        ));
    }
    if pedido.tipo != Tipo::Premio {
        luta::contar_sem_premio(&mut transacao, jogador, agora).await?;
    }

    let atacante = progresso::nivel_e_pontos(&mut transacao, jogador).await?;
    let k = motor.constantes();
    let time_a = formacoes::time_ativo(&mut transacao, k, jogador, atacante.nivel).await?;
    let medio = time::nivel_medio(&time_a);
    let escolha = Escolha {
        motor,
        regras,
        jogador,
        nivel: atacante.nivel,
        medio,
    };
    let (rival, time_b) = match pedido.tipo {
        Tipo::Premio => {
            escolha
                .da_arena(&mut transacao, atacante.pontos, agora)
                .await?
        }
        Tipo::Treino(forca) => escolha.do_treino(&mut transacao, forca).await?,
    };
    let resultado = motor.simular(&time_a, &time_b.pecas).await?;

    let (tipo, ganhou) = match (pedido.tipo, resultado.vencedor) {
        (Tipo::Treino(_), _) => (TipoGravado::Treino, Premio::default()),
        (Tipo::Premio, Vencedor::A) => (TipoGravado::Premio, regras.arena.vitoria),
        (Tipo::Premio, _) => (TipoGravado::Premio, regras.arena.derrota_ou_empate),
    };
    let nova = Nova {
        chave: pedido.chave,
        motor: versao,
        tipo,
        computador: Some(rival.id),
        etapa: None,
        rival: Rival {
            apelido: rival.apelido,
            nivel: atacante.nivel.into(),
            nivel_medio: time_b.nivel_medio,
            tema: rival.tema,
        },
        vidas: motor.vidas(&time_a, &time_b.pecas),
        time_a,
        time_b: time_b.pecas,
        resultado,
        ganhou,
    };
    let id = luta::gravar(&mut transacao, jogador, &nova, agora).await?;
    if tipo == TipoGravado::Premio {
        let regras = &regras.arena.pontuacao;
        let pontos = progresso::pontos_depois(
            regras,
            atacante.nivel,
            atacante.pontos,
            rival.pontos,
            nova.resultado.vencedor,
        );
        let pagamento = Pagamento {
            premio: ganhou,
            pontos,
            motivo: "batalha",
            referencia: id.to_string(),
        };
        progresso::premiar(&mut transacao, k, regras, saldo, pagamento).await?;
    }
    let eu = luta::placar(&mut transacao, regras, jogador, agora).await?;
    transacao.commit().await?;
    Ok(nova.concluida(id, eu))
}

/// A primeira lição é a luta guiada: ela abre a Arena e o treino.
async fn conferir_primeira_licao(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
) -> Result<(), Erro> {
    let feita = sqlx::query_scalar!(
        r#"SELECT EXISTS (SELECT 1 FROM licao_feita
                          WHERE jogador_id = $1 AND licao = 1) AS "feita!""#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    if feita {
        return Ok(());
    }
    Err(Erro::recusa(
        Motivo::CondicaoNaoAtendida,
        "arena_fechada",
        "Vença a primeira lição da Academia para abrir a Arena e o treino.",
    ))
}

struct TimeGravado {
    id: i32,
    semente: i64,
    pontos: i32,
    apelido: String,
    tema: String,
}

struct Escolha<'a> {
    motor: &'a MotorAtivo,
    regras: &'a Regras,
    jogador: Uuid,
    nivel: u8,
    /// Nível médio das peças do jogador.
    medio: f64,
}

impl Escolha<'_> {
    /// O de pontuação mais próxima entre os que não apareceram no prazo. Se
    /// todos apareceram, o mais antigo.
    async fn da_arena(
        &self,
        transacao: &mut PgTransaction<'_>,
        pontos: i32,
        agora: SystemTime,
    ) -> Result<(TimeGravado, TimeDoComputador), Erro> {
        let arena = &self.regras.arena;
        let candidatos = sqlx::query_as!(
            TimeGravado,
            "SELECT t.id, t.semente, t.pontos, t.apelido, t.tema
             FROM time_computador t
             LEFT JOIN (
               SELECT computador_id, max(criada_em) AS ultima FROM batalha
               WHERE atacante_id = $1 AND tipo = 'premio'
                 AND criada_em >= to_timestamp($3) - $4::integer * interval '24 hours'
               GROUP BY computador_id
             ) AS recente ON recente.computador_id = t.id
             WHERE t.nivel = $2
             ORDER BY recente.ultima NULLS FIRST, abs(t.pontos - $5::integer), t.id",
            self.jogador,
            i16::from(self.nivel),
            segundos(agora),
            arena.dias_sem_repetir_rival,
            pontos
        )
        .fetch_all(&mut **transacao)
        .await?;
        for candidato in candidatos {
            let time = self.montar(&candidato, self.medio)?;
            let diferenca = (time.nivel_medio - self.medio).abs();
            if diferenca <= arena.diferenca_de_nivel_medio + FOLGA {
                return Ok((candidato, time));
            }
        }
        Err(Erro::Interno(format!(
            "nenhum time do computador serve para o nível {} com média {}",
            self.nivel, self.medio
        )))
    }

    async fn do_treino(
        &self,
        transacao: &mut PgTransaction<'_>,
        forca: Forca,
    ) -> Result<(TimeGravado, TimeDoComputador), Erro> {
        let regras = &self.regras.treino;
        let treinos = sqlx::query_scalar!(
            "UPDATE jogador SET treinos = treinos + 1 WHERE id = $1 RETURNING treinos - 1 AS \"antes!\"",
            self.jogador
        )
        .fetch_one(&mut **transacao)
        .await?;
        let mut times = sqlx::query_as!(
            TimeGravado,
            "SELECT id, semente, pontos, apelido, tema FROM time_computador
             WHERE nivel = $1 ORDER BY pontos, id",
            i16::from(self.nivel)
        )
        .fetch_all(&mut **transacao)
        .await?;
        let (posicao, diferenca) = posicao_no_treino(regras, forca, treinos.into(), times.len());
        if posicao >= times.len() {
            return Err(Erro::Interno("faltam times do computador".to_owned()));
        }
        let escolhido = times.swap_remove(posicao);
        // A montagem segura a média entre 1 e 3.
        let time = self.montar(&escolhido, self.medio + diferenca)?;
        Ok((escolhido, time))
    }

    fn montar(&self, gravado: &TimeGravado, medio: f64) -> Result<TimeDoComputador, Erro> {
        let semente =
            u32::try_from(gravado.semente).map_err(|erro| Erro::Interno(erro.to_string()))?;
        montar_time(self.motor.constantes(), self.nivel, semente, medio)
            .map_err(|erro| Erro::Interno(erro.to_string()))
    }
}

/// Lugar na lista do nível, da menor para a maior pontuação, e a diferença de
/// nível médio. Muda um pouco a cada treino, para variar o rival.
fn posicao_no_treino(regras: &Treino, forca: Forca, treinos: i64, times: usize) -> (usize, f64) {
    let da_forca = match forca {
        Forca::Facil => &regras.facil,
        Forca::Parecido => &regras.parecido,
        Forca::Dificil => &regras.dificil,
    };
    let r = &regras.rodizio;
    let posicao = da_forca.posicao + treinos * r.salto % r.posicoes - r.recuo;
    let posicao = usize::try_from(posicao).unwrap_or(0);
    (
        posicao.min(times.saturating_sub(1)),
        da_forca.diferenca_de_nivel_medio,
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Os mesmos lugares de `sparring`, no protótipo.
    #[test]
    fn treino_varia_em_volta_da_posicao_da_forca() {
        let treino = Regras::embutidas().unwrap().treino;
        let lugares = |forca| {
            (0..11)
                .map(|treinos| posicao_no_treino(&treino, forca, treinos, 60).0)
                .collect::<Vec<_>>()
        };

        assert_eq!(lugares(Forca::Facil), [0, 7, 3, 10, 6, 2, 9, 5, 1, 8, 4]);
        assert_eq!(lugares(Forca::Parecido)[..3], [25, 32, 28]);
        assert_eq!(lugares(Forca::Dificil).iter().max(), Some(&57));
        assert_eq!(posicao_no_treino(&treino, Forca::Dificil, 0, 10).0, 9);
    }
}
