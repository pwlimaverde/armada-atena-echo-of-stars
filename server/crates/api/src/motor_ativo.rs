//! O motor com os números deste programa, e a versão deles em `motor_versao`.

use std::sync::Arc;

use motor::formacao::Codigo;
use motor::{Constantes, ErroConstantes, ErroFormacao, Mapa, Peca, Resultado};
use sqlx::{PgPool, PgTransaction};
use tokio::sync::{OnceCell, Semaphore};
use tokio::task::spawn_blocking;

use crate::erro::Erro;
use crate::resumo::{Resumo, resumir};

/// Lutas calculadas ao mesmo tempo. As outras esperam a vez, sem parar os demais
/// pedidos.
const CALCULOS_SIMULTANEOS: usize = 2;

/// Uma luta calculada, com o que o app mostra dela, tudo com os mesmos números.
#[derive(Debug, Clone, PartialEq)]
pub struct Calculo {
    pub resultado: Resultado,
    /// Vida cheia de cada peça, na numeração dos eventos.
    pub vidas: Vec<f64>,
    pub resumo: Resumo,
}

pub struct MotorAtivo {
    texto: &'static str,
    constantes: Arc<Constantes>,
    mapa: Arc<Mapa>,
    calculos: Arc<Semaphore>,
    versao: OnceCell<i32>,
}

impl MotorAtivo {
    pub fn ler(texto: &'static str) -> Result<Self, ErroConstantes> {
        Ok(Self {
            texto,
            constantes: Arc::new(Constantes::ler(texto)?),
            mapa: Arc::new(Mapa::novo()),
            calculos: Arc::new(Semaphore::new(CALCULOS_SIMULTANEOS)),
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

    pub async fn simular(&self, a: &[Peca], b: &[Peca]) -> Result<Calculo, Erro> {
        self.com(Arc::clone(&self.constantes), a, b).await
    }

    /// Refaz uma luta com os números da versão dela.
    pub async fn refazer(
        &self,
        transacao: &mut PgTransaction<'_>,
        versao: i32,
        a: &[Peca],
        b: &[Peca],
    ) -> Result<Calculo, Erro> {
        if self.versao.get() == Some(&versao) {
            return self.simular(a, b).await;
        }
        let texto = sqlx::query_scalar!(
            r#"SELECT constantes::text AS "constantes!" FROM motor_versao WHERE versao = $1"#,
            versao
        )
        .fetch_one(&mut **transacao)
        .await?;
        let antigas = Constantes::ler(&texto).map_err(|erro| Erro::Interno(erro.to_string()))?;
        self.com(Arc::new(antigas), a, b).await
    }

    async fn com(&self, k: Arc<Constantes>, a: &[Peca], b: &[Peca]) -> Result<Calculo, Erro> {
        let vez = Arc::clone(&self.calculos)
            .acquire_owned()
            .await
            .map_err(|erro| Erro::Interno(erro.to_string()))?;
        let mapa = Arc::clone(&self.mapa);
        let (a, b) = (a.to_vec(), b.to_vec());
        spawn_blocking(move || {
            // A vez acaba com a conta, mesmo que o pedido desista antes.
            let _vez = vez;
            calcular(&k, &mapa, &a, &b)
        })
        .await
        .map_err(|erro| Erro::Interno(erro.to_string()))?
        .map_err(|erro| Erro::Interno(erro.to_string()))
    }
}

pub fn calcular(
    k: &Constantes,
    mapa: &Mapa,
    a: &[Peca],
    b: &[Peca],
) -> Result<Calculo, ErroFormacao> {
    let resultado = motor::simular(k, mapa, a, b)?;
    let vidas = vidas(k, a, b);
    let resumo = resumir(k, mapa, a, b, &vidas, &resultado);
    Ok(Calculo {
        resultado,
        vidas,
        resumo,
    })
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
