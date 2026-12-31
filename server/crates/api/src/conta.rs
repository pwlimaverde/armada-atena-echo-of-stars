//! Criar conta e reconhecer o jogador pelo token.

use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::erro::{Erro, Motivo};
use crate::regras::ContaNova;

/// Nome de comandante, já sem espaço sobrando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apelido(String);

impl Apelido {
    /// De 3 a 16 letras, como na tabela. O filtro de palavras é da R5.
    pub fn ler(texto: &str) -> Result<Self, Erro> {
        let apelido = texto.split_whitespace().collect::<Vec<_>>().join(" ");
        let letras = apelido.chars().count();
        if !(3..=16).contains(&letras) || apelido.chars().any(char::is_control) {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "apelido_invalido",
                "O apelido precisa ter de 3 a 16 letras.",
            ));
        }
        Ok(Self(apelido))
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plataforma {
    Android,
    Steam,
    Dev,
}

impl Plataforma {
    fn codigo(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Steam => "steam",
            Self::Dev => "dev",
        }
    }
}

/// Segredo do aparelho. Sem `Debug`, de propósito: não pode ir para o registro.
pub struct Token([u8; 32]);

impl Token {
    fn sortear() -> Result<Self, Erro> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes).map_err(|erro| Erro::Interno(erro.to_string()))?;
        Ok(Self(bytes))
    }

    /// Como o app guarda e envia: 64 letras em hexadecimal.
    pub fn texto(&self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn ler(texto: &str) -> Option<Self> {
        // Sem isto, o from_str_radix aceitaria "+f".
        if texto.len() != 64 || !texto.bytes().all(|letra| letra.is_ascii_hexdigit()) {
            return None;
        }
        let mut bytes = [0; 32];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&texto[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(Self(bytes))
    }

    fn hash(&self) -> [u8; 32] {
        Sha256::digest(self.0).into()
    }
}

/// Cria o jogador com as moedas, os modelos e a formação do começo, e a sessão
/// do aparelho. Tudo ou nada.
pub async fn criar(
    banco: &PgPool,
    nova: &ContaNova,
    apelido: &Apelido,
    plataforma: Plataforma,
) -> Result<Token, Erro> {
    let token = Token::sortear()?;
    let mut transacao = banco.begin().await?;

    let jogador = sqlx::query!(
        "INSERT INTO jogador (apelido) VALUES ($1) RETURNING id, moedas",
        apelido.como_texto()
    )
    .fetch_one(&mut *transacao)
    .await
    .map_err(apelido_em_uso)?;

    sqlx::query!(
        "INSERT INTO movimento_moedas (jogador_id, valor, motivo, referencia)
         VALUES ($1, $2, 'inicio', 'conta')",
        jogador.id,
        jogador.moedas
    )
    .execute(&mut *transacao)
    .await?;

    let (pecas, atributos): (Vec<_>, Vec<_>) = nova
        .modelos
        .iter()
        .map(|modelo| (modelo.peca.clone(), modelo.atributos.clone()))
        .unzip();
    sqlx::query!(
        "INSERT INTO modelo_jogador (jogador_id, peca, atributos)
         SELECT $1, m.peca, m.atributos
         FROM UNNEST($2::text[], $3::text[]) AS m (peca, atributos)",
        jogador.id,
        &pecas,
        &atributos
    )
    .execute(&mut *transacao)
    .await?;

    sqlx::query!(
        "INSERT INTO formacao (jogador_id, rank, vaga, ativa, naves, modulos, completa)
         VALUES ($1, 0, 1, true, $2, $3, true)",
        jogador.id,
        nova.formacao.naves,
        nova.formacao.modulos
    )
    .execute(&mut *transacao)
    .await?;

    sqlx::query!(
        "INSERT INTO sessao (token_hash, jogador_id, plataforma) VALUES ($1, $2, $3)",
        &token.hash()[..],
        jogador.id,
        plataforma.codigo()
    )
    .execute(&mut *transacao)
    .await?;

    transacao.commit().await?;
    Ok(token)
}

/// Devolve o jogador dono do token.
pub async fn autenticar(banco: &PgPool, token: Option<&str>) -> Result<Uuid, Erro> {
    // A mesma resposta para token ausente, malformado ou desconhecido.
    let recusa = || {
        Erro::recusa(
            Motivo::TokenInvalido,
            "token_invalido",
            "Entre de novo na sua conta.",
        )
    };
    let token = token.and_then(Token::ler).ok_or_else(recusa)?;
    sqlx::query_scalar!(
        "SELECT jogador_id FROM sessao WHERE token_hash = $1",
        &token.hash()[..]
    )
    .fetch_optional(banco)
    .await?
    .ok_or_else(recusa)
}

/// O índice único decide: conferir antes deixaria passar dois pedidos simultâneos.
pub(crate) fn apelido_em_uso(erro: sqlx::Error) -> Erro {
    let repetido = erro
        .as_database_error()
        .is_some_and(|erro| erro.constraint() == Some("jogador_apelido"));
    if repetido {
        Erro::recusa(
            Motivo::EmUso,
            "apelido_em_uso",
            "Este apelido já está em uso. Escolha outro.",
        )
    } else {
        erro.into()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn apelido_perde_espaco_sobrando_e_conta_letras_e_nao_bytes() {
        assert_eq!(
            Apelido::ler("  Bia   Cometa ").unwrap().como_texto(),
            "Bia Cometa"
        );
        assert!(Apelido::ler(&"é".repeat(16)).is_ok());
    }

    #[test]
    fn apelido_curto_longo_ou_com_caractere_de_controle_e_recusado() {
        for texto in ["", "ab", "  ab  ", "   ", &"a".repeat(17), "abc\0def"] {
            assert!(Apelido::ler(texto).is_err(), "{texto:?}");
        }
    }

    #[test]
    fn token_sorteado_vai_e_volta_pelo_texto() {
        let token = Token::sortear().unwrap();
        let texto = token.texto();

        assert_eq!(texto.len(), 64);
        assert!(Token::ler(&texto).is_some_and(|lido| lido.0 == token.0));
        assert!(Token::sortear().unwrap().0 != token.0);
    }

    #[test]
    fn texto_que_nao_e_token_e_recusado() {
        for texto in [
            "",
            "abc",
            &"g".repeat(64),
            &"+f".repeat(32),
            &"é".repeat(32),
        ] {
            assert!(Token::ler(texto).is_none(), "{texto}");
        }
    }

    /// Valor conhecido do SHA-256 de 32 bytes zerados.
    #[test]
    fn hash_e_o_sha256_dos_32_bytes() {
        let hash = Token(Token([0; 32]).hash()).texto();
        assert_eq!(
            hash,
            "66687aadf862bd776c8fc18b8e9f8e20089714856ee233b3902a591d0d5f2925"
        );
    }
}
