//! O token da conta, que só existe neste aparelho. Perdê-lo é perder a conta.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::erro::Erro;

/// Com folga: o do servidor tem 64 letras.
const TAMANHO_MAXIMO: usize = 512;

/// O segredo que o servidor entrega uma vez, ao criar a conta.
#[derive(Clone, PartialEq, Eq)]
pub struct Token(String);

/// Sem o valor: um registro qualquer entregaria a conta.
impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Token(…)")
    }
}

impl Token {
    /// `None` se o texto não puder ir no metadado do pedido.
    pub fn ler(texto: &str) -> Option<Self> {
        let texto = texto.trim();
        let serve = !texto.is_empty()
            && texto.len() <= TAMANHO_MAXIMO
            && texto.bytes().all(|letra| letra.is_ascii_graphic());
        serve.then(|| Self(texto.to_owned()))
    }

    pub(crate) fn texto(&self) -> &str {
        &self.0
    }
}

/// O arquivo do aparelho em que o token fica.
#[derive(Debug, Clone)]
pub struct Cofre {
    arquivo: PathBuf,
}

impl Cofre {
    pub fn novo(arquivo: impl Into<PathBuf>) -> Self {
        Self {
            arquivo: arquivo.into(),
        }
    }

    /// `None` se ainda não há conta. Arquivo que não dá para ler é erro, e não
    /// conta nova: o jogador precisa saber antes de criar outra por cima.
    pub fn ler(&self) -> Result<Option<Token>, Erro> {
        match fs::read_to_string(&self.arquivo) {
            Ok(texto) => Token::ler(&texto)
                .map(Some)
                .ok_or_else(|| Erro::ContaNaoLida("o arquivo está estragado".to_owned())),
            Err(erro) if erro.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(erro) => Err(Erro::ContaNaoLida(erro.to_string())),
        }
    }

    /// Verdadeiro também se o arquivo não abre: pode ser a única cópia da conta, e
    /// guardar outra passa por cima dele.
    pub fn ocupado(&self) -> bool {
        !matches!(self.ler(), Ok(None))
    }

    /// Confere se dá para gravar, sem tocar na conta atual. Chame antes de criar a
    /// conta: o servidor não mostra o token de novo.
    pub fn conferir(&self) -> Result<(), Erro> {
        let novo = self.arquivo_novo();
        self.gravar(&novo, &"0".repeat(TAMANHO_MAXIMO))
            .and_then(|()| fs::remove_file(&novo))
            .map_err(|erro| Erro::ContaNaoGuardada(erro.to_string()))
    }

    /// Em duas etapas: se o aparelho desligar no meio, a conta anterior continua inteira.
    pub fn guardar(&self, token: &Token) -> Result<(), Erro> {
        let novo = self.arquivo_novo();
        self.gravar(&novo, token.texto())
            .and_then(|()| fs::rename(&novo, &self.arquivo))
            .map_err(|erro| Erro::ContaNaoGuardada(erro.to_string()))
    }

    fn arquivo_novo(&self) -> PathBuf {
        let mut nome = self.arquivo.clone().into_os_string();
        nome.push(".novo");
        nome.into()
    }

    fn gravar(&self, arquivo: &Path, texto: &str) -> io::Result<()> {
        if let Some(pasta) = self.arquivo.parent() {
            fs::create_dir_all(pasta)?;
        }
        // Um que sobrou de outra vez manteria a permissão dele.
        match fs::remove_file(arquivo) {
            Err(erro) if erro.kind() != io::ErrorKind::NotFound => return Err(erro),
            _ => {}
        }
        let mut opcoes = fs::OpenOptions::new();
        opcoes.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opcoes, 0o600);
        let mut aberto = opcoes.open(arquivo)?;
        aberto.write_all(texto.as_bytes())?;
        aberto.sync_all()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    struct Pasta(PathBuf);

    impl Pasta {
        fn nova() -> Self {
            Self(std::env::temp_dir().join(format!("armada-{}", uuid::Uuid::new_v4())))
        }

        fn cofre(&self) -> Cofre {
            Cofre::novo(self.0.join("dados").join("conta.token"))
        }
    }

    impl Drop for Pasta {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_conta_continua_ao_abrir_de_novo() {
        let pasta = Pasta::nova();
        assert_eq!(pasta.cofre().ler().unwrap(), None);
        assert!(!pasta.cofre().ocupado());
        let (antigo, atual) = (Token::ler("a1").unwrap(), Token::ler("b2").unwrap());

        pasta.cofre().guardar(&antigo).unwrap();
        pasta.cofre().guardar(&atual).unwrap();

        assert_eq!(pasta.cofre().ler().unwrap(), Some(atual));
        assert!(pasta.cofre().ocupado());
    }

    #[test]
    fn conferir_nao_mexe_na_conta_nem_deixa_arquivo() {
        let pasta = Pasta::nova();
        pasta.cofre().conferir().unwrap();
        assert_eq!(pasta.cofre().ler().unwrap(), None);
        let token = Token::ler("a1").unwrap();
        pasta.cofre().guardar(&token).unwrap();

        pasta.cofre().conferir().unwrap();

        assert_eq!(pasta.cofre().ler().unwrap(), Some(token));
        assert_eq!(fs::read_dir(pasta.0.join("dados")).unwrap().count(), 1);
    }

    #[test]
    fn arquivo_estragado_e_pasta_sem_gravacao_sao_erros() {
        let pasta = Pasta::nova();
        let cofre = pasta.cofre();
        cofre.guardar(&Token::ler("a1").unwrap()).unwrap();
        fs::write(&cofre.arquivo, "").unwrap();
        assert_eq!(cofre.ler().unwrap_err().codigo(), "conta_nao_lida");
        assert!(cofre.ocupado());

        // Um arquivo no lugar da pasta.
        let preso = Cofre::novo(cofre.arquivo.join("conta.token"));
        assert_eq!(preso.conferir().unwrap_err().codigo(), "conta_nao_guardada");
    }

    #[cfg(unix)]
    #[test]
    fn so_o_dono_le_o_arquivo() {
        use std::os::unix::fs::PermissionsExt;
        let pasta = Pasta::nova();
        let cofre = pasta.cofre();
        cofre.guardar(&Token::ler("a1").unwrap()).unwrap();

        let modo = fs::metadata(&cofre.arquivo).unwrap().permissions().mode();

        assert_eq!(modo & 0o777, 0o600);
    }

    #[test]
    fn token_nao_aparece_em_registro_nem_aceita_quebra_de_linha() {
        let token = Token::ler(" segredo\n").unwrap();
        assert_eq!(token.texto(), "segredo");
        assert!(!format!("{token:?}").contains("segredo"));
        assert_eq!(Token::ler("a\nb"), None);
        assert_eq!(Token::ler("  "), None);
    }
}
