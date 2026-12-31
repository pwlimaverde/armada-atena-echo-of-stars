//! O motor com os números deste programa, e a versão deles em `motor_versao`.

use motor::formacao::Codigo;
use motor::{Constantes, ErroConstantes, Mapa, Peca, Resultado};
use sqlx::{PgPool, PgTransaction};
use tokio::sync::OnceCell;

use crate::erro::Erro;

pub struct MotorAtivo {
    texto: &'static str,
    constantes: Constantes,
    mapa: Mapa,
    versao: OnceCell<i32>,
}

impl MotorAtivo {
    pub fn ler(texto: &'static str) -> Result<Self, ErroConstantes> {
        Ok(Self {
            texto,
            constantes: Constantes::ler(texto)?,
            mapa: Mapa::novo(),
            versao: OnceCell::new(),
        })
    }

    pub fn constantes(&self) -> &Constantes {
        &self.constantes
    }

    /// Grava os números na primeira luta depois de o servidor iniciar. Mudou
    /// algum, nasce outra versão, e as lutas antigas continuam com a delas.
    pub async fn versao(&self, banco: &PgPool) -> Result<i32, Erro> {
        self.versao
            .get_or_try_init(|| registrar(banco, self.texto))
            .await
            .copied()
    }

    pub fn simular(&self, a: &[Peca], b: &[Peca]) -> Result<Resultado, Erro> {
        self.com(&self.constantes, a, b)
    }

    /// Vida cheia de cada peça da luta, na numeração dos eventos.
    pub fn vidas(&self, a: &[Peca], b: &[Peca]) -> Vec<f64> {
        vidas(&self.constantes, a, b)
    }

    /// Refaz uma luta com os números da versão dela. Devolve também as vidas, como
    /// em [`Self::vidas`].
    pub async fn refazer(
        &self,
        transacao: &mut PgTransaction<'_>,
        versao: i32,
        a: &[Peca],
        b: &[Peca],
    ) -> Result<(Resultado, Vec<f64>), Erro> {
        if self.versao.get() == Some(&versao) {
            return Ok((self.simular(a, b)?, self.vidas(a, b)));
        }
        let texto = sqlx::query_scalar!(
            r#"SELECT constantes::text AS "constantes!" FROM motor_versao WHERE versao = $1"#,
            versao
        )
        .fetch_one(&mut **transacao)
        .await?;
        let antigas = Constantes::ler(&texto).map_err(|erro| Erro::Interno(erro.to_string()))?;
        Ok((self.com(&antigas, a, b)?, vidas(&antigas, a, b)))
    }

    fn com(&self, k: &Constantes, a: &[Peca], b: &[Peca]) -> Result<Resultado, Erro> {
        motor::simular(k, &self.mapa, a, b).map_err(|erro| Erro::Interno(erro.to_string()))
    }
}

fn vidas(k: &Constantes, a: &[Peca], b: &[Peca]) -> Vec<f64> {
    a.iter()
        .chain(b)
        .filter_map(|peca| match peca.codigo {
            Codigo::NaveMae => {
                let nivel = usize::from(peca.nivel).checked_sub(1)?;
                k.batalha.nave_mae.vida.get(nivel).copied()
            }
            Codigo::Nave(nave) => Some(k.naves.da(nave).vida),
            Codigo::Modulo(_) => None,
        })
        .collect()
}

async fn registrar(banco: &PgPool, texto: &str) -> Result<i32, Erro> {
    let mut transacao = banco.begin().await?;
    // Dois servidores iniciando juntos não criam a mesma versão. Não para as lutas.
    sqlx::query("LOCK TABLE motor_versao IN SHARE ROW EXCLUSIVE MODE")
        .execute(&mut *transacao)
        .await?;
    let conhecida = sqlx::query!(
        "SELECT versao, ativa FROM motor_versao WHERE constantes = $1::text::jsonb
         ORDER BY versao DESC LIMIT 1",
        texto
    )
    .fetch_optional(&mut *transacao)
    .await?;
    if let Some(conhecida) = &conhecida
        && conhecida.ativa
    {
        return Ok(conhecida.versao);
    }

    sqlx::query!("UPDATE motor_versao SET ativa = false WHERE ativa")
        .execute(&mut *transacao)
        .await?;
    let versao = match conhecida {
        Some(conhecida) => {
            sqlx::query!(
                "UPDATE motor_versao SET ativa = true WHERE versao = $1",
                conhecida.versao
            )
            .execute(&mut *transacao)
            .await?;
            conhecida.versao
        }
        None => {
            sqlx::query_scalar!(
                "INSERT INTO motor_versao (versao, constantes, ativa)
                 SELECT COALESCE(max(versao), 0) + 1, $1::text::jsonb, true FROM motor_versao
                 RETURNING versao",
                texto
            )
            .fetch_one(&mut *transacao)
            .await?
        }
    };
    transacao.commit().await?;
    Ok(versao)
}
