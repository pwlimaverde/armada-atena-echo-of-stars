//! Criar conta e reconhecer o jogador pelo token.

use sha2::{Digest, Sha256};
use sqlx::{PgPool, PgTransaction};
use uuid::Uuid;

use crate::erro::{Erro, Motivo};
use crate::limites::CONTAS_POR_DIA_NO_SERVIDOR;
use crate::regras::ContaNova;

/// Nome de comandante, já sem espaço sobrando.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apelido(String);

impl Apelido {
    /// De 3 a 16 caracteres, com 3 letras ou números. A lista fechada deixa de
    /// fora letras de outros alfabetos que imitam as nossas e caracteres
    /// invisíveis. O filtro de palavras é da R5.
    pub fn ler(texto: &str) -> Result<Self, Erro> {
        let partes = texto.split(' ').filter(|parte| !parte.is_empty());
        let apelido = partes.collect::<Vec<_>>().join(" ");
        let tamanho = apelido.chars().count();
        let letras = apelido.chars().filter(|c| letra_ou_numero(*c)).count();
        let permitido = |c| letra_ou_numero(c) || matches!(c, ' ' | '-' | '_' | '\'');
        if tamanho > 16 || letras < 3 || !apelido.chars().all(permitido) {
            return Err(Erro::recusa(
                Motivo::PedidoMalformado,
                "apelido_invalido",
                "Use de 3 a 16 caracteres, com pelo menos 3 letras ou números. \
                 Também valem espaço, hífen, sublinhado e apóstrofo.",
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

/// A–Z, a–z, 0–9 e as letras acentuadas de U+00C0 a U+00FF.
fn letra_ou_numero(c: char) -> bool {
    c.is_ascii_alphanumeric() || (matches!(c, 'À'..='ÿ') && !matches!(c, '×' | '÷'))
}

/// O que o banco guarda no lugar do token.
pub type HashDoToken = [u8; 32];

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

    fn hash(&self) -> HashDoToken {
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
    let mut transacao = banco.begin().await?;
    conferir_contas_do_dia(&mut transacao).await?;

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

    let token = abrir_sessao(&mut transacao, jogador.id, plataforma).await?;
    transacao.commit().await?;
    Ok(token)
}

/// Um aparelho a mais na conta. O token só existe na resposta.
pub(crate) async fn abrir_sessao(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    plataforma: Plataforma,
) -> Result<Token, Erro> {
    let token = Token::sortear()?;
    sqlx::query!(
        "INSERT INTO sessao (token_hash, jogador_id, plataforma) VALUES ($1, $2, $3)",
        &token.hash()[..],
        jogador,
        plataforma.codigo()
    )
    .execute(&mut **transacao)
    .await?;
    Ok(token)
}

/// Teto de contas novas do servidor inteiro, por dia de Brasília. Quem tem muitos
/// endereços passa do limite por endereço. Conta no banco: reiniciar não o zera.
async fn conferir_contas_do_dia(transacao: &mut PgTransaction<'_>) -> Result<(), Erro> {
    // Uma conta nova por vez, até o fim da transação: simultâneas não passam do teto.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('conta nova'))")
        .execute(&mut **transacao)
        .await?;
    let hoje = sqlx::query_scalar!(
        r#"SELECT count(*) AS "hoje!" FROM jogador
           WHERE criado_em >= date_trunc('day', now(), 'America/Sao_Paulo')"#
    )
    .fetch_one(&mut **transacao)
    .await?;
    if hoje >= CONTAS_POR_DIA_NO_SERVIDOR {
        return Err(Erro::recusa(
            Motivo::PedidosDemais,
            "contas_demais",
            "Muitas contas novas hoje. Tente amanhã.",
        ));
    }
    Ok(())
}

/// `None` se o texto não tem a forma de um token.
pub fn hash_do_token(texto: Option<&str>) -> Option<HashDoToken> {
    Some(Token::ler(texto?)?.hash())
}

/// Devolve o jogador dono do token. Conta suspensa é recusada em todo método.
/// Apagar a conta, quando existir, será a exceção.
pub async fn autenticar(banco: &PgPool, hash: Option<HashDoToken>) -> Result<Uuid, Erro> {
    // A mesma resposta para token ausente, malformado ou desconhecido.
    let recusa = || {
        Erro::recusa(
            Motivo::TokenInvalido,
            "token_invalido",
            "Entre de novo na sua conta.",
        )
    };
    let hash = hash.ok_or_else(recusa)?;
    let sessao = sqlx::query!(
        r#"SELECT s.jogador_id, j.situacao = 'suspenso' AS "suspenso!",
                  s.usada_em < now() - interval '1 hour' AS "parada!"
           FROM sessao s JOIN jogador j ON j.id = s.jogador_id
           WHERE s.token_hash = $1"#,
        &hash[..]
    )
    .fetch_optional(banco)
    .await?
    .ok_or_else(recusa)?;
    if sessao.suspenso {
        return Err(suspensa());
    }
    if sessao.parada {
        registrar_uso(banco, &hash).await?;
    }
    Ok(sessao.jogador_id)
}

pub(crate) fn suspensa() -> Erro {
    Erro::recusa(
        Motivo::ContaSuspensa,
        "conta_suspensa",
        "Sua conta está suspensa.",
    )
}

/// No máximo uma vez por hora: gravar a cada pedido custaria uma escrita por leitura.
async fn registrar_uso(banco: &PgPool, hash: &[u8; 32]) -> Result<(), sqlx::Error> {
    sqlx::query!(
        "WITH usada AS (
           UPDATE sessao SET usada_em = now()
           WHERE token_hash = $1 AND usada_em < now() - interval '1 hour'
           RETURNING jogador_id
         )
         UPDATE jogador SET visto_em = now() FROM usada WHERE jogador.id = usada.jogador_id",
        &hash[..]
    )
    .execute(banco)
    .await?;
    Ok(())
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
    fn apelido_aceita_acento_numero_e_os_quatro_sinais() {
        for texto in ["abc", "Zoë-9_d'Ávila", "a b c", "123", "ÀÖØöøÿ"] {
            assert!(Apelido::ler(texto).is_ok(), "{texto}");
        }
    }

    #[test]
    fn apelido_curto_longo_ou_com_outro_caractere_e_recusado() {
        for texto in [
            "",
            "ab",
            "  ab  ",
            "   ",
            "a-b",
            "---",
            &"a".repeat(17),
            "abc\0def",
            "abc\tdef",
            "abc×",
            "abc÷",
            "abc.",
            "abc\u{200b}",
            "Соmеta",
            "abcĀ",
            "abc😀",
        ] {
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
