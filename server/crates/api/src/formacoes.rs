//! Formações do jogador: até 3 por rank, com uma ativa.

use motor::constantes::{Constantes, Nivel};
use motor::montagem::{ErroMontagem, Formacao, ModeloDeNave, Modelos, NaveMontada, Quadrante};
use sqlx::types::Json;
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::erro::{Erro, Motivo};
use crate::eu::NaveSalva;
use crate::moedas;
use crate::pecas::{Peca, Tipo, ler_atributos};

/// Corta lista absurda antes de abrir transação. É técnico: o motor aplica os
/// limites do jogo, bem menores.
const MAIOR_LISTA: usize = 32;

/// Formações que o jogador guarda em cada rank.
const VAGAS: u8 = 3;

/// Onde a formação fica: rank 0 (Bronze) a 2 (Ouro), e vaga de 1 a 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Vaga {
    rank: u8,
    numero: u8,
}

impl Vaga {
    pub fn ler(rank: i32, vaga: i32) -> Result<Self, Erro> {
        match (u8::try_from(rank), u8::try_from(vaga)) {
            (Ok(rank @ 0..=2), Ok(numero @ 1..=VAGAS)) => Ok(Self { rank, numero }),
            _ => Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "vaga_invalida",
                "Esta vaga de formação não existe.",
            )),
        }
    }
}

/// Formação com peças e quadrantes que existem. As regras vêm depois, em [`salvar`].
#[derive(Debug, Clone)]
pub struct Montagem {
    naves: Vec<NaveSalva>,
    modulos: Vec<String>,
    lida: Formacao,
}

impl Montagem {
    pub fn ler(naves: Vec<NaveSalva>, modulos: Vec<String>) -> Result<Self, Erro> {
        if naves.len() > MAIOR_LISTA || modulos.len() > MAIOR_LISTA {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "formacao_grande_demais",
                "A formação tem peças demais.",
            ));
        }
        let lida = Formacao {
            naves: naves.iter().map(ler_nave).collect::<Result<_, _>>()?,
            modulos: modulos
                .iter()
                .map(|codigo| match Peca::ler(codigo)?.tipo() {
                    Tipo::Modulo(modulo) => Ok(modulo),
                    Tipo::Nave(_) | Tipo::Defletor => Err(fora_do_lugar()),
                })
                .collect::<Result<_, _>>()?,
        };
        Ok(Self {
            naves,
            modulos,
            lida,
        })
    }
}

fn ler_nave(nave: &NaveSalva) -> Result<NaveMontada, Erro> {
    let Tipo::Nave(codigo) = Peca::ler(&nave.peca)?.tipo() else {
        return Err(fora_do_lugar());
    };
    let quadrante = Quadrante::try_from(nave.quadrante.as_str()).map_err(|_| {
        Erro::recusa(
            Motivo::PedidoMalformado,
            "quadrante_invalido",
            "Este quadrante não existe.",
        )
    })?;
    Ok(NaveMontada {
        nave: codigo,
        quadrante,
        defletor: nave.defletor,
    })
}

/// Nave na lista de módulos, ou o contrário.
fn fora_do_lugar() -> Erro {
    Erro::recusa(
        Motivo::PedidoMalformado,
        "peca_fora_do_lugar",
        "Esta peça não vai neste lugar da formação.",
    )
}

/// Pode faltar nave: a formação é gravada como incompleta e não luta. A ativa
/// continua ativa.
pub async fn salvar(
    banco: &PgPool,
    k: &Constantes,
    jogador: Uuid,
    vaga: Vaga,
    montagem: &Montagem,
) -> Result<(), Erro> {
    let mut transacao = banco.begin().await?;
    // A mesma trava de subir peça: o nível médio não sai de um nível antigo.
    moedas::travar(&mut transacao, jogador).await?;
    let nivel = nivel_da_formacao(&mut transacao, k, jogador, vaga.rank).await?;
    let modelos = modelos(&mut transacao, jogador).await?;
    let completa = match motor::montar(k, nivel, &montagem.lida, &modelos) {
        Ok(_) => true,
        Err(ErroMontagem::NavesFaltando { .. }) => false,
        Err(quebrada) => return Err(quebrada.into()),
    };

    sqlx::query!(
        "INSERT INTO formacao (jogador_id, rank, vaga, naves, modulos, completa)
         VALUES ($1, $2, $3, $4, $5, $6)
         ON CONFLICT (jogador_id, rank, vaga) DO UPDATE
         SET naves = excluded.naves, modulos = excluded.modulos,
             completa = excluded.completa, salva_em = now()",
        jogador,
        i16::from(vaga.rank),
        i16::from(vaga.numero),
        Json(&montagem.naves) as _,
        Json(&montagem.modulos) as _,
        completa
    )
    .execute(&mut *transacao)
    .await?;
    refazer_nivel_medio(&mut transacao, jogador).await?;
    transacao.commit().await?;
    Ok(())
}

/// Troca a formação que ataca e defende no rank. Só aceita a completa.
pub async fn ativar(banco: &PgPool, k: &Constantes, jogador: Uuid, vaga: Vaga) -> Result<(), Erro> {
    let (rank, numero) = (i16::from(vaga.rank), i16::from(vaga.numero));
    let mut transacao = banco.begin().await?;
    moedas::travar(&mut transacao, jogador).await?;
    let nivel = nivel_da_formacao(&mut transacao, k, jogador, vaga.rank).await?;
    let salva = sqlx::query!(
        r#"SELECT completa, jsonb_array_length(naves) AS "naves!"
           FROM formacao WHERE jogador_id = $1 AND rank = $2 AND vaga = $3"#,
        jogador,
        rank,
        numero
    )
    .fetch_optional(&mut *transacao)
    .await?
    .ok_or_else(|| {
        Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "vaga_vazia",
            "Salve uma formação nesta vaga antes de ativar.",
        )
    })?;
    if !salva.completa {
        return Err(ErroMontagem::NavesFaltando {
            exigidas: usize::from(limites(k, nivel)?.naves),
            usadas: usize::try_from(salva.naves).unwrap_or_default(),
        }
        .into());
    }

    // Em dois passos: o índice único não aceita duas ativas nem por um instante.
    sqlx::query!(
        "UPDATE formacao SET ativa = false WHERE jogador_id = $1 AND rank = $2 AND ativa",
        jogador,
        rank
    )
    .execute(&mut *transacao)
    .await?;
    sqlx::query!(
        "UPDATE formacao SET ativa = true WHERE jogador_id = $1 AND rank = $2 AND vaga = $3",
        jogador,
        rank,
        numero
    )
    .execute(&mut *transacao)
    .await?;
    transacao.commit().await?;
    Ok(())
}

/// O time com que o jogador luta no rank deste nível, com as peças de agora. Na
/// campanha, o nível vem de [`no_rank`].
/// Recusa a formação incompleta.
pub(crate) async fn time_ativo(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    jogador: Uuid,
    nivel: u8,
) -> Result<Vec<motor::Peca>, Erro> {
    let ativa = sqlx::query!(
        r#"SELECT naves AS "naves: Json<Vec<NaveSalva>>", modulos AS "modulos: Json<Vec<String>>"
           FROM formacao WHERE jogador_id = $1 AND rank = $2 AND ativa"#,
        jogador,
        i16::from(limites(k, nivel)?.rank)
    )
    .fetch_optional(&mut **transacao)
    .await?
    .ok_or_else(|| {
        Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "sem_formacao_ativa",
            "Monte e ative uma formação para lutar.",
        )
    })?;
    let montagem = Montagem::ler(ativa.naves.0, ativa.modulos.0)?;
    let modelos = modelos(transacao, jogador).await?;
    Ok(motor::montar(k, nivel, &montagem.lida, &modelos)?)
}

/// Os times de duas vagas do mesmo rank, com as peças de agora, e o nível cujos
/// limites valem nele. Recusa vaga vazia e formação incompleta.
pub(crate) async fn times_das_vagas(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    jogador: Uuid,
    vagas: [Vaga; 2],
) -> Result<(u8, [Vec<motor::Peca>; 2]), Erro> {
    let [a, b] = vagas;
    let nivel = nivel_da_formacao(transacao, k, jogador, a.rank).await?;
    // Lidos uma vez: os dois times saem com os mesmos níveis.
    let modelos = modelos(transacao, jogador).await?;
    let a = time_da_vaga(transacao, k, jogador, a, nivel, &modelos).await?;
    let b = time_da_vaga(transacao, k, jogador, b, nivel, &modelos).await?;
    Ok((nivel, [a, b]))
}

async fn time_da_vaga(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    jogador: Uuid,
    vaga: Vaga,
    nivel: u8,
    modelos: &Modelos,
) -> Result<Vec<motor::Peca>, Erro> {
    let salva = sqlx::query!(
        r#"SELECT naves AS "naves: Json<Vec<NaveSalva>>", modulos AS "modulos: Json<Vec<String>>"
           FROM formacao WHERE jogador_id = $1 AND rank = $2 AND vaga = $3"#,
        jogador,
        i16::from(vaga.rank),
        i16::from(vaga.numero)
    )
    .fetch_optional(&mut **transacao)
    .await?
    .ok_or_else(|| {
        Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "vaga_vazia",
            format!("Salve uma formação na vaga {} para lutar.", vaga.numero),
        )
    })?;
    let montagem = Montagem::ler(salva.naves.0, salva.modulos.0)?;
    Ok(motor::montar(k, nivel, &montagem.lida, modelos)?)
}

/// Ao chegar a um rank sem formação, começa com a cópia da ativa do anterior,
/// que fica incompleta se o rank novo pede mais naves.
pub(crate) async fn iniciar_rank(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    jogador: Uuid,
    nivel: u8,
) -> Result<(), Erro> {
    let limites = limites(k, nivel)?;
    sqlx::query!(
        "INSERT INTO formacao (jogador_id, rank, vaga, ativa, naves, modulos, completa, nivel_medio)
         SELECT jogador_id, $2::smallint, 1, true, naves, modulos,
                jsonb_array_length(naves) >= $3::integer, nivel_medio
         FROM formacao
         WHERE jogador_id = $1 AND rank = $2::smallint - 1 AND ativa
           AND NOT EXISTS (SELECT 1 FROM formacao WHERE jogador_id = $1 AND rank = $2::smallint)",
        jogador,
        i16::from(limites.rank),
        i32::from(limites.naves)
    )
    .execute(&mut **transacao)
    .await?;
    Ok(())
}

/// Média dos modelos usados em cada formação do jogador. Cada modelo conta uma
/// vez, mesmo com dois módulos iguais ou vários defletores.
pub(crate) async fn refazer_nivel_medio(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "UPDATE formacao f SET nivel_medio = COALESCE((
           SELECT avg(m.nivel) FROM modelo_jogador m
           WHERE m.jogador_id = f.jogador_id AND m.peca IN (
             SELECT nave->>'p' FROM jsonb_array_elements(f.naves) AS nave
             UNION ALL
             SELECT modulo FROM jsonb_array_elements_text(f.modulos) AS modulo
             UNION ALL
             SELECT 'm' FROM jsonb_array_elements(f.naves) AS nave WHERE (nave->>'d')::boolean
           )
         ), 1)
         WHERE f.jogador_id = $1",
        jogador
    )
    .execute(&mut **transacao)
    .await?;
    Ok(())
}

/// O nível do jogador, até o último do rank: quem está no Ouro monta a frota do
/// Bronze com os limites do nível 3.
async fn nivel_da_formacao(
    transacao: &mut PgTransaction<'_>,
    k: &Constantes,
    jogador: Uuid,
    rank: u8,
) -> Result<u8, Erro> {
    let nivel = sqlx::query_scalar!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!" FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    let nivel = u8::try_from(nivel).map_err(|erro| Erro::Interno(erro.to_string()))?;
    if rank > limites(k, nivel)?.rank {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "rank_futuro",
            "Você ainda não chegou neste rank.",
        ));
    }
    Ok(no_rank(nivel, rank))
}

/// O nível cujos limites valem no rank: o do jogador, até o último do rank.
pub(crate) fn no_rank(nivel: u8, rank: u8) -> u8 {
    nivel.min(rank * 3 + 3)
}

pub(crate) fn limites(k: &Constantes, nivel: u8) -> Result<&Nivel, ErroMontagem> {
    usize::from(nivel)
        .checked_sub(1)
        .and_then(|i| k.niveis.get(i))
        .ok_or(ErroMontagem::NivelDoJogadorInvalido)
}

/// O que cabe na formação de um rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesDoRank {
    pub rank: u8,
    pub naves: u8,
    pub encaixes: u8,
    pub vagas: u8,
}

/// Os limites que [`salvar`] aplica em cada rank a que o jogador deste nível chegou.
pub fn limites_por_rank(k: &Constantes, nivel: i16) -> Result<Vec<LimitesDoRank>, ErroMontagem> {
    let nivel = u8::try_from(nivel).map_err(|_| ErroMontagem::NivelDoJogadorInvalido)?;
    (0..=limites(k, nivel)?.rank)
        .map(|rank| {
            let limites = limites(k, no_rank(nivel, rank))?;
            Ok(LimitesDoRank {
                rank,
                naves: limites.naves,
                encaixes: limites.encaixes,
                vagas: VAGAS,
            })
        })
        .collect()
}

/// As peças liberadas, como o motor recebe.
async fn modelos(transacao: &mut PgTransaction<'_>, jogador: Uuid) -> Result<Modelos, Erro> {
    let linhas = sqlx::query!(
        "SELECT peca, nivel, atributos FROM modelo_jogador WHERE jogador_id = $1",
        jogador
    )
    .fetch_all(&mut **transacao)
    .await?;
    let mut modelos = Modelos::default();
    for linha in linhas {
        let nivel = u8::try_from(linha.nivel).map_err(|erro| Erro::Interno(erro.to_string()))?;
        match Peca::ler(&linha.peca)?.tipo() {
            Tipo::Nave(nave) => {
                let atributos = ler_atributos(&linha.atributos)?;
                modelos
                    .naves
                    .insert(nave, ModeloDeNave { nivel, atributos });
            }
            Tipo::Modulo(modulo) => {
                modelos.modulos.insert(modulo, nivel);
            }
            Tipo::Defletor => modelos.defletor = Some(nivel),
        }
    }
    Ok(modelos)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn vaga_fora_dos_3_ranks_ou_das_3_vagas_e_recusada() {
        for (rank, vaga) in [(0, 1), (2, 3)] {
            assert!(Vaga::ler(rank, vaga).is_ok(), "{rank}/{vaga}");
        }
        for (rank, vaga) in [(-1, 1), (3, 1), (0, 0), (0, 4), (256, 1), (0, 257)] {
            assert!(Vaga::ler(rank, vaga).is_err(), "{rank}/{vaga}");
        }
    }
}
