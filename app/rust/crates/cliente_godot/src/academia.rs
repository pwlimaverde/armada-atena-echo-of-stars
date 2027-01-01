use cliente_nucleo::{Academia, Licao};
use godot::prelude::*;

/// As lições, para as telas da Academia desenharem.
///
/// Lição e resposta são os números do contrato. Número que não existe devolve vazio.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct AcademiaDoJogador {
    academia: Academia,
    base: Base<RefCounted>,
}

impl AcademiaDoJogador {
    pub fn nova(academia: Academia) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { academia, base })
    }

    pub fn atualizar(&mut self, nova: Academia) {
        self.academia.atualizar(nova);
    }

    pub fn academia(&self) -> &Academia {
        &self.academia
    }

    fn texto(&self, numero: i32, ler: impl FnOnce(&Licao) -> &str) -> GString {
        let licao = self.academia.licao(numero);
        licao.map_or_else(GString::new, |licao| GString::from(ler(licao)))
    }

    /// Monta o que a tela mostra da lição escolhida, com os textos de `textos/`.
    fn escrever<T>(&self, montar: impl FnOnce(&Licao, &dyn Fn(&str) -> String) -> T) -> T {
        let base = self.base();
        let texto = |chave: &str| base.tr(&StringName::from(chave)).to_string();
        montar(self.academia.escolhida(), &texto)
    }
}

#[godot_api]
impl AcademiaDoJogador {
    /// Os números de todas, na ordem.
    #[func]
    fn licoes(&self) -> PackedInt32Array {
        let licoes = self.academia.licoes().iter();
        licoes.map(|licao| licao.numero).collect()
    }

    #[func]
    fn titulo(&self, licao: i32) -> GString {
        self.texto(licao, |licao| &licao.titulo)
    }

    /// Para mostrar depois da resposta certa.
    #[func]
    fn explicacao(&self, licao: i32) -> GString {
        self.texto(licao, |licao| &licao.explicacao)
    }

    #[func]
    fn aberta(&self, licao: i32) -> bool {
        self.academia.licao(licao).is_some_and(|x| x.aberta)
    }

    #[func]
    fn feita(&self, licao: i32) -> bool {
        self.academia.licao(licao).is_some_and(|x| x.feita)
    }

    /// Falso se a lição não existe ou está fechada.
    #[func]
    fn escolher(&mut self, licao: i32) -> bool {
        self.academia.escolher(licao)
    }

    /// A lição seguinte, ou zero se não há outra aberta.
    #[func]
    fn depois_de(&self, licao: i32) -> i32 {
        self.academia.depois_de(licao).map_or(0, |x| x.numero)
    }

    #[func]
    fn escolhida(&self) -> i32 {
        self.academia.escolhida().numero
    }

    /// A pergunta da lição escolhida.
    #[func]
    fn situacao(&self) -> GString {
        GString::from(&self.academia.escolhida().situacao)
    }

    /// Os números das respostas da lição escolhida, na ordem em que a tela as mostra.
    #[func]
    fn opcoes(&self) -> PackedInt32Array {
        let opcoes = self.academia.escolhida().opcoes.iter();
        opcoes.map(|opcao| opcao.numero).collect()
    }

    #[func]
    fn texto_da_opcao(&self, opcao: i32) -> GString {
        let mut opcoes = self.academia.escolhida().opcoes.iter();
        let achada = opcoes.find(|x| x.numero == opcao);
        achada.map_or_else(GString::new, |x| GString::from(&x.texto))
    }

    /// O da primeira vitória na lição escolhida.
    #[func]
    fn premio(&self) -> GString {
        GString::from(&self.escrever(Licao::texto_do_premio))
    }

    /// Uma linha por nave, e a dos módulos no fim.
    #[func]
    fn frota_do_rival(&self) -> PackedStringArray {
        let linhas = self.escrever(Licao::textos_da_frota_do_rival);
        linhas.iter().map(GString::from).collect()
    }

    /// Só os nomes: o resto entregaria a resposta.
    #[func]
    fn naves_do_jogador(&self) -> GString {
        GString::from(&self.escrever(Licao::texto_das_naves_do_jogador))
    }
}
