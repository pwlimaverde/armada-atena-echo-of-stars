//! Levar a conta a outro aparelho com um código de uso único.

use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::conta::{self, Plataforma, Token};
use crate::erro::{Erro, Motivo};
use crate::limites::SESSOES_GUARDADAS;

/// Da parte 18 da especificação, como o tamanho do código.
pub const VALIDADE_EM_SEGUNDOS: i32 = 600;
const TAMANHO: usize = 8;

/// Sem I, O, 0 e 1, que se confundem na tela. São 32, para cada byte sorteado virar
/// uma letra sem favorecer nenhuma.
const LETRAS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Sem `Debug`, de propósito: não pode ir para o registro.
pub struct CodigoDeVinculo(String);

impl CodigoDeVinculo {
    fn sortear() -> Result<Self, Erro> {
        let mut bytes = [0; TAMANHO];
        getrandom::fill(&mut bytes).map_err(|erro| Erro::Interno(erro.to_string()))?;
        let letra = |byte: u8| char::from(LETRAS[usize::from(byte) % LETRAS.len()]);
        Ok(Self(bytes.into_iter().map(letra).collect()))
    }

    /// Aceita minúsculas, e espaço ou hífen que o jogador ponha no meio.
    pub fn ler(texto: &str) -> Result<Self, Erro> {
        let codigo: String = texto
            .chars()
            .filter(|letra| !matches!(letra, ' ' | '-'))
            .map(|letra| letra.to_ascii_uppercase())
            .collect();
        if codigo.len() != TAMANHO || !codigo.bytes().all(|letra| LETRAS.contains(&letra)) {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "codigo_malformado",
                "O código tem 8 letras e números. Confira e digite de novo.",
            ));
        }
        Ok(Self(codigo))
    }

    pub fn texto(&self) -> &str {
        &self.0
    }

    fn hash(&self) -> [u8; 32] {
        Sha256::digest(&self.0).into()
    }
}

/// O código novo toma o lugar do anterior, que deixa de valer.
pub async fn criar(banco: &PgPool, jogador: Uuid) -> Result<CodigoDeVinculo, Erro> {
    let codigo = CodigoDeVinculo::sortear()?;
    sqlx::query!(
        "INSERT INTO codigo_vinculo (codigo_hash, jogador_id, expira_em)
         VALUES ($1, $2, now() + make_interval(secs => $3))
         ON CONFLICT (jogador_id) DO UPDATE
         SET codigo_hash = EXCLUDED.codigo_hash, expira_em = EXCLUDED.expira_em",
        &codigo.hash()[..],
        jogador,
        f64::from(VALIDADE_EM_SEGUNDOS)
    )
    .execute(banco)
    .await?;
    Ok(codigo)
}

/// Gasta o código e cria a sessão deste aparelho. As outras seguem valendo.
pub async fn entrar(
    banco: &PgPool,
    codigo: &CodigoDeVinculo,
    plataforma: Plataforma,
) -> Result<Token, Erro> {
    let mut transacao = banco.begin().await?;
    // Apagar trava a linha: de dois pedidos simultâneos, só um a encontra.
    let dono = sqlx::query!(
        r#"DELETE FROM codigo_vinculo AS c USING jogador AS j
           WHERE c.codigo_hash = $1 AND c.expira_em > now() AND j.id = c.jogador_id
           RETURNING j.id, j.situacao = 'suspenso' AS "suspenso!""#,
        &codigo.hash()[..]
    )
    .fetch_optional(&mut *transacao)
    .await?
    // A mesma resposta para código que não existe, já usado, trocado ou vencido.
    .ok_or_else(|| {
        Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "codigo_invalido",
            "Este código não vale mais ou está errado. Crie outro no aparelho em que você já joga.",
        )
    })?;
    if dono.suspenso {
        return Err(conta::suspensa());
    }
    let token = conta::abrir_sessao(&mut transacao, dono.id, plataforma).await?;
    sqlx::query!(
        "DELETE FROM sessao WHERE token_hash IN (
           SELECT token_hash FROM sessao WHERE jogador_id = $1
           ORDER BY usada_em DESC, criada_em DESC OFFSET $2)",
        dono.id,
        SESSOES_GUARDADAS
    )
    .execute(&mut *transacao)
    .await?;
    transacao.commit().await?;
    Ok(token)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codigo_sorteado_tem_8_caracteres_que_nao_se_confundem() {
        for _ in 0..100 {
            let codigo = CodigoDeVinculo::sortear().unwrap();
            assert_eq!(codigo.texto().len(), 8);
            assert!(!codigo.texto().contains(['I', 'O', '0', '1']));
            assert!(CodigoDeVinculo::ler(codigo.texto()).is_ok());
        }
    }

    #[test]
    fn codigo_digitado_aceita_minuscula_espaco_e_hifen() {
        for texto in ["ABCD2345", "abcd2345", " abcd 2345 ", "ABCD-2345"] {
            assert_eq!(
                CodigoDeVinculo::ler(texto).ok().unwrap().texto(),
                "ABCD2345"
            );
        }
    }

    #[test]
    fn texto_que_nao_e_codigo_e_recusado() {
        for texto in [
            "",
            "ABCD234",
            "ABCD23456",
            "ABCD234O",
            "ABCD2341",
            "ABCD234é",
            "ééAA",
        ] {
            assert!(CodigoDeVinculo::ler(texto).is_err(), "{texto}");
        }
    }
}
