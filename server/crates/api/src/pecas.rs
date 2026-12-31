//! Evolução das peças: liberar, subir de nível e trocar atributos.

use motor::constantes::{Modulo, Nave};
use motor::montagem::{Atributo, ErroMontagem, ModeloDeNave};
use serde::Deserialize;
use serde_json::Value;
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::erro::{Erro, Motivo};
use crate::formacoes::refazer_nivel_medio;
use crate::moedas;
use crate::regras::Custos;

const DEFLETOR: &str = "m";

/// Com que arma vem a nave liberada. O jogador troca de graça depois.
const ARMA_DA_NAVE_LIBERADA: &str = "L";

const NAVES: [&str; 9] = ["fi", "si", "ni", "fc", "sc", "nc", "fa", "sa", "na"];
const OUTRAS: [&str; 9] = ["al", "am", "ab", "be", "br", "bo", "bg", "ha", DEFLETOR];
/// Como em [`Atributo::ler`]. Valem para toda nave.
const ATRIBUTOS: &str = "LMBlmb";

/// O código das 18 peças e as letras que cada uma pode usar.
pub fn todas() -> impl Iterator<Item = (&'static str, &'static str)> {
    let naves = NAVES.into_iter().map(|codigo| (codigo, ATRIBUTOS));
    naves.chain(OUTRAS.into_iter().map(|codigo| (codigo, "")))
}

/// Uma das 18 peças do jogo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Peca {
    codigo: String,
    tipo: Tipo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Nave(Nave),
    Modulo(Modulo),
    Defletor,
}

impl Peca {
    pub fn ler(codigo: &str) -> Result<Self, Erro> {
        let valor = Value::from(codigo);
        let tipo = if codigo == DEFLETOR {
            Tipo::Defletor
        } else if let Ok(nave) = Nave::deserialize(&valor) {
            Tipo::Nave(nave)
        } else if let Ok(modulo) = Modulo::deserialize(&valor) {
            Tipo::Modulo(modulo)
        } else {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "peca_invalida",
                "Esta peça não existe.",
            ));
        };
        Ok(Self {
            codigo: codigo.to_owned(),
            tipo,
        })
    }

    pub fn tipo(&self) -> Tipo {
        self.tipo
    }

    /// Só naves têm atributos.
    fn nave(&self) -> Option<Nave> {
        match self.tipo {
            Tipo::Nave(nave) => Some(nave),
            Tipo::Modulo(_) | Tipo::Defletor => None,
        }
    }
}

struct Modelo {
    nivel: i16,
    atributos: String,
}

/// Repetir não cobra de novo: a peça já liberada fica como está.
pub async fn liberar(
    banco: &PgPool,
    custos: &Custos,
    jogador: Uuid,
    peca: &Peca,
) -> Result<(), Erro> {
    let mut transacao = banco.begin().await?;
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    if modelo(&mut transacao, jogador, peca).await?.is_some() {
        return Ok(());
    }

    let atributos = peca.nave().map_or("", |_| ARMA_DA_NAVE_LIBERADA);
    sqlx::query!(
        "INSERT INTO modelo_jogador (jogador_id, peca, atributos) VALUES ($1, $2, $3)",
        jogador,
        peca.codigo,
        atributos
    )
    .execute(&mut *transacao)
    .await?;
    let referencia = format!("{}:1", peca.codigo);
    saldo
        .gastar(&mut transacao, custos.liberar, "liberar", &referencia)
        .await?;
    transacao.commit().await?;
    Ok(())
}

/// Sobe para `nivel`, que precisa ser o seguinte ao atual. Se a peça já chegou
/// nele, nada muda e nada é cobrado. `atributo` é a letra nova da nave: sem
/// ela, a formação que usa a nave deixaria de valer.
pub async fn subir(
    banco: &PgPool,
    custos: &Custos,
    jogador: Uuid,
    peca: &Peca,
    nivel: i32,
    atributo: &str,
) -> Result<(), Erro> {
    let (nivel, custo) = match nivel {
        2 => (2_i16, custos.subir_ao_nivel_2),
        3 => (3, custos.subir_ao_nivel_3),
        _ => {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "nivel_invalido",
                "A peça só sobe para o nível 2 ou 3.",
            ));
        }
    };
    if peca.nave().is_none() && !atributo.is_empty() {
        return Err(peca_sem_atributo());
    }

    let mut transacao = banco.begin().await?;
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    let atual = modelo(&mut transacao, jogador, peca)
        .await?
        .ok_or(ErroMontagem::PecaNaoLiberada)?;
    if atual.nivel >= nivel {
        return Ok(());
    }
    if atual.nivel + 1 != nivel {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "nivel_pulado",
            "Suba um nível de cada vez.",
        ));
    }
    let atributos = atual.atributos + atributo;
    if let Some(nave) = peca.nave() {
        conferir_atributos(nave, nivel, &atributos)?;
    }

    sqlx::query!(
        "UPDATE modelo_jogador SET nivel = $3, atributos = $4
         WHERE jogador_id = $1 AND peca = $2",
        jogador,
        peca.codigo,
        nivel,
        atributos
    )
    .execute(&mut *transacao)
    .await?;
    refazer_nivel_medio(&mut transacao, jogador).await?;
    let referencia = format!("{}:{nivel}", peca.codigo);
    saldo
        .gastar(&mut transacao, custo, "subir", &referencia)
        .await?;
    transacao.commit().await?;
    Ok(())
}

/// Grátis. `atributos` traz todos, um por nível da nave.
pub async fn trocar_atributos(
    banco: &PgPool,
    jogador: Uuid,
    peca: &Peca,
    atributos: &str,
) -> Result<(), Erro> {
    let nave = peca.nave().ok_or_else(peca_sem_atributo)?;

    let mut transacao = banco.begin().await?;
    // A mesma trava de subir: o nível não muda entre a conferência e a gravação.
    moedas::travar(&mut transacao, jogador).await?;
    let atual = modelo(&mut transacao, jogador, peca)
        .await?
        .ok_or(ErroMontagem::PecaNaoLiberada)?;
    conferir_atributos(nave, atual.nivel, atributos)?;
    sqlx::query!(
        "UPDATE modelo_jogador SET atributos = $3 WHERE jogador_id = $1 AND peca = $2",
        jogador,
        peca.codigo,
        atributos
    )
    .execute(&mut *transacao)
    .await?;
    transacao.commit().await?;
    Ok(())
}

async fn modelo(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    peca: &Peca,
) -> Result<Option<Modelo>, sqlx::Error> {
    sqlx::query_as!(
        Modelo,
        "SELECT nivel, atributos FROM modelo_jogador WHERE jogador_id = $1 AND peca = $2",
        jogador,
        peca.codigo
    )
    .fetch_optional(&mut **transacao)
    .await
}

pub(crate) fn ler_atributos(texto: &str) -> Result<Vec<Atributo>, Erro> {
    texto
        .chars()
        .map(Atributo::ler)
        .collect::<Option<_>>()
        .ok_or_else(|| {
            Erro::recusa(
                Motivo::PedidoMalformado,
                "atributo_invalido",
                "Este atributo não existe.",
            )
        })
}

fn conferir_atributos(nave: Nave, nivel: i16, texto: &str) -> Result<(), Erro> {
    let modelo = ModeloDeNave {
        nivel: u8::try_from(nivel).map_err(|erro| Erro::Interno(erro.to_string()))?,
        atributos: ler_atributos(texto)?,
    };
    motor::conferir_atributos(nave, &modelo)?;
    Ok(())
}

fn peca_sem_atributo() -> Erro {
    Erro::recusa(
        Motivo::PedidoMalformado,
        "peca_sem_atributo",
        "Só naves têm atributos.",
    )
}

#[cfg(test)]
mod testes {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn as_18_pecas_existem_e_so_as_9_naves_tem_atributos() {
        let mut codigos = HashSet::new();
        for (codigo, atributos) in todas() {
            assert!(codigos.insert(codigo), "{codigo} repetida");
            let nave = Peca::ler(codigo).unwrap().nave();
            assert_eq!(nave.is_some(), !atributos.is_empty(), "{codigo}");
        }
        assert_eq!(codigos.len(), 18);
        assert_eq!(ler_atributos(ATRIBUTOS).unwrap().len(), 6);
    }

    #[test]
    fn peca_inexistente_e_recusada() {
        for codigo in ["", "x", "FI", "Fi", "mae", "fi "] {
            assert!(Peca::ler(codigo).is_err(), "{codigo:?}");
        }
    }
}
