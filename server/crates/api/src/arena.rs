//! Lutar na Arena, com prêmio, e no treino.
//!
//! O rival só sai daqui em [`Luta`], depois do `commit`: com a luta decidida e
//! paga. Por enquanto, todo rival é do computador.

use std::time::SystemTime;

use motor::Peca;
use motor::batalha::{Resultado, Vencedor};
use sqlx::types::Json;
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::banco::segundos;
use crate::computador::{TimeDoComputador, montar_time};
use crate::erro::{Erro, Motivo};
use crate::motor_ativo::MotorAtivo;
use crate::regras::{Premio, Regras, Treino};
use crate::{eu, formacoes, moedas, progresso, time};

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

/// O banco não guarda a força do treino.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoGravado {
    Premio,
    Treino,
}

impl TipoGravado {
    fn como_texto(self) -> &'static str {
        match self {
            Self::Premio => "premio",
            Self::Treino => "treino",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Pedido {
    /// Do jogo, uma por luta: repetir devolve a luta guardada.
    pub chave: Uuid,
    pub tipo: Tipo,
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
    pub ganhou: Premio,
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

pub async fn lutar(
    banco: &PgPool,
    motor: &MotorAtivo,
    regras: &Regras,
    jogador: Uuid,
    pedido: &Pedido,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let versao = motor.versao(banco).await?;
    let mut transacao = banco.begin().await?;
    // Pedidos simultâneos do mesmo jogador esperam aqui, antes de contar as lutas.
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    if let Some(guardada) = guardada(&mut transacao, jogador, pedido.chave).await? {
        return repetir(&mut transacao, motor, regras, jogador, guardada, agora).await;
    }
    let restam = eu::lutas_restantes(&mut transacao, regras, jogador, agora).await?;
    if pedido.tipo == Tipo::Premio && restam == 0 {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "premios_do_dia_encerrados",
            "As lutas com prêmio de hoje acabaram. O treino continua livre.",
        ));
    }

    let atacante = sqlx::query!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!", pontos FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut *transacao)
    .await?;
    let nivel = u8::try_from(atacante.nivel).map_err(|erro| Erro::Interno(erro.to_string()))?;
    let k = motor.constantes();
    let time_a = formacoes::time_ativo(&mut transacao, k, jogador, nivel).await?;
    let medio = time::nivel_medio(&time_a);
    let escolha = Escolha {
        motor,
        regras,
        jogador,
        nivel,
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
    let resultado = motor.simular(&time_a, &time_b.pecas)?;

    let (tipo, ganhou) = match (pedido.tipo, resultado.vencedor) {
        (Tipo::Treino(_), _) => (TipoGravado::Treino, Premio::default()),
        (Tipo::Premio, Vencedor::A) => (TipoGravado::Premio, regras.arena.vitoria),
        (Tipo::Premio, _) => (TipoGravado::Premio, regras.arena.derrota_ou_empate),
    };
    let passos = i16::try_from(resultado.passos).map_err(|e| Erro::Interno(e.to_string()))?;
    let id = sqlx::query_scalar!(
        "INSERT INTO batalha (tipo, chave, atacante_id, computador_id, nivel, time_a, time_b,
                              motor, resultado, passos, xp_ganho, moedas_ganhas, dia, criada_em)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12,
                 (to_timestamp($13) AT TIME ZONE 'America/Sao_Paulo')::date, to_timestamp($13))
         RETURNING id",
        tipo.como_texto(),
        pedido.chave,
        jogador,
        rival.id,
        atacante.nivel,
        time::para_json(&time_a),
        time::para_json(&time_b.pecas),
        versao,
        numero(resultado.vencedor),
        passos,
        ganhou.xp,
        ganhou.moedas,
        segundos(agora)
    )
    .fetch_one(&mut *transacao)
    .await?;
    if tipo == TipoGravado::Premio {
        let regras = &regras.arena.pontuacao;
        let vencedor = resultado.vencedor;
        let pontos =
            progresso::pontos_depois(regras, nivel, atacante.pontos, rival.pontos, vencedor);
        progresso::premiar(&mut transacao, k, regras, saldo, ganhou, pontos, id).await?;
    }
    let eu = placar(&mut transacao, regras, jogador, agora).await?;
    transacao.commit().await?;

    Ok(Luta {
        id,
        motor: versao,
        tipo,
        rival: Rival {
            apelido: rival.apelido,
            nivel: atacante.nivel,
            nivel_medio: time_b.nivel_medio,
            tema: rival.tema,
        },
        time_a,
        time_b: time_b.pecas,
        resultado,
        ganhou,
        eu,
    })
}

/// Como em `batalha.resultado`.
fn numero(vencedor: Vencedor) -> i16 {
    match vencedor {
        Vencedor::A => 0,
        Vencedor::B => 1,
        Vencedor::Empate => 2,
    }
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
            r#"SELECT count(*) AS "treinos!" FROM batalha
               WHERE atacante_id = $1 AND tipo = 'treino'"#,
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
        let (posicao, diferenca) = posicao_no_treino(regras, forca, treinos, times.len());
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

struct Guardada {
    id: Uuid,
    premio: bool,
    nivel: i16,
    time_a: Json<Vec<Peca>>,
    time_b: Json<Vec<Peca>>,
    motor: i32,
    resultado: i16,
    passos: i16,
    xp_ganho: i16,
    moedas_ganhas: i16,
    apelido: String,
    tema: String,
}

async fn guardada(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    chave: Uuid,
) -> Result<Option<Guardada>, sqlx::Error> {
    sqlx::query_as!(
        Guardada,
        r#"SELECT b.id, b.tipo = 'premio' AS "premio!", b.nivel,
                  b.time_a AS "time_a: Json<Vec<Peca>>", b.time_b AS "time_b: Json<Vec<Peca>>",
                  b.motor, b.resultado, b.passos, b.xp_ganho, b.moedas_ganhas, t.apelido, t.tema
           FROM batalha b JOIN time_computador t ON t.id = b.computador_id
           WHERE b.atacante_id = $1 AND b.chave = $2"#,
        jogador,
        chave
    )
    .fetch_optional(&mut **transacao)
    .await
}

/// A mesma luta, sem pagar de novo. Os eventos não são guardados: o motor refaz.
async fn repetir(
    transacao: &mut PgTransaction<'_>,
    motor: &MotorAtivo,
    regras: &Regras,
    jogador: Uuid,
    guardada: Guardada,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let (time_a, time_b) = (guardada.time_a.0, guardada.time_b.0);
    let resultado = motor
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
    Ok(Luta {
        id: guardada.id,
        motor: guardada.motor,
        tipo: if guardada.premio {
            TipoGravado::Premio
        } else {
            TipoGravado::Treino
        },
        rival: Rival {
            apelido: guardada.apelido,
            nivel: guardada.nivel,
            nivel_medio: time::nivel_medio(&time_b),
            tema: guardada.tema,
        },
        time_a,
        time_b,
        resultado,
        ganhou: Premio {
            xp: guardada.xp_ganho,
            moedas: guardada.moedas_ganhas,
        },
        eu: placar(transacao, regras, jogador, agora).await?,
    })
}

async fn placar(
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
