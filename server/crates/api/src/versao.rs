//! Versão do app, enviada no metadado `x-versao`.

/// Três números, como `1.2.3`, comparados da esquerda para a direita.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Versao([u32; 3]);

impl Versao {
    /// Mínima aceita enquanto `VERSAO_MINIMA` não for definida.
    pub const INICIAL: Self = Self([0, 1, 0]);

    pub fn ler(texto: &str) -> Option<Self> {
        let mut partes = texto.split('.').map(|parte| {
            // O parse aceitaria "+1".
            let so_digitos = parte.bytes().all(|letra| letra.is_ascii_digit());
            so_digitos.then(|| parte.parse().ok()).flatten()
        });
        let numeros = [partes.next()??, partes.next()??, partes.next()??];
        partes.next().is_none().then_some(Self(numeros))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn compara_por_numero_e_nao_por_texto() {
        assert!(Versao::ler("1.10.0") > Versao::ler("1.9.9"));
        assert!(Versao::ler("2.0.0") > Versao::ler("1.99.99"));
    }

    #[test]
    fn texto_fora_do_formato_nao_e_versao() {
        for texto in [
            "", "1", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", "1..3", "v1.2.3",
        ] {
            assert_eq!(Versao::ler(texto), None, "{texto}");
        }
    }
}
