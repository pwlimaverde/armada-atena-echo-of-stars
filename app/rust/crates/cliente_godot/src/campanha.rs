use cliente_nucleo::{Campanha, Missao};
use godot::prelude::*;

/// Os capítulos, Faróis e missões, para as telas da campanha desenharem.
///
/// Missão e Farol são os números do contrato. Número que não existe devolve vazio.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct CampanhaDoJogador {
    campanha: Campanha,
    base: Base<RefCounted>,
}

impl CampanhaDoJogador {
    pub fn nova(campanha: Campanha) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { campanha, base })
    }

    pub fn atualizar(&mut self, nova: Campanha) {
        self.campanha.atualizar(nova);
    }

    pub fn campanha(&self) -> &Campanha {
        &self.campanha
    }

    /// Monta o que a tela mostra, com os textos de `textos/`.
    fn escrever<T>(&self, montar: impl FnOnce(&Campanha, &dyn Fn(&str) -> String) -> T) -> T {
        let base = self.base();
        let texto = |chave: &str| base.tr(&StringName::from(chave)).to_string();
        montar(&self.campanha, &texto)
    }

    fn numeros<'a>(missoes: impl Iterator<Item = &'a Missao>) -> PackedInt32Array {
        missoes.map(|missao| missao.numero).collect()
    }
}

#[godot_api]
impl CampanhaDoJogador {
    /// Quantos Faróis estão acesos e quantas estrelas o jogador tem.
    #[func]
    fn resumo(&self) -> GString {
        GString::from(&self.escrever(Campanha::texto_do_resumo))
    }

    /// Os ranks das formações, um por capítulo, na ordem.
    #[func]
    fn capitulos(&self) -> PackedInt32Array {
        let capitulos = self.campanha.capitulos().iter();
        capitulos.map(|capitulo| capitulo.rank).collect()
    }

    #[func]
    fn nome_do_capitulo(&self, rank: i32) -> GString {
        let mut capitulos = self.campanha.capitulos().iter();
        let achado = capitulos.find(|capitulo| capitulo.rank == rank);
        achado.map_or_else(GString::new, |capitulo| GString::from(&capitulo.nome))
    }

    /// Os números das missões do capítulo, na ordem.
    #[func]
    fn missoes_do_capitulo(&self, rank: i32) -> PackedInt32Array {
        let missoes = self.campanha.missoes().iter();
        Self::numeros(missoes.filter(|missao| missao.rank == rank))
    }

    #[func]
    fn quantidade_de_missoes(&self) -> i32 {
        i32::try_from(self.campanha.missoes().len()).unwrap_or(i32::MAX)
    }

    #[func]
    fn farol_da_missao(&self, missao: i32) -> i32 {
        self.campanha.missao(missao).map_or(0, |x| x.farol)
    }

    #[func]
    fn quantidade_de_farois(&self) -> i32 {
        i32::try_from(self.campanha.farois().len()).unwrap_or(i32::MAX)
    }

    /// O nome do Farol, e se está aceso.
    #[func]
    fn texto_do_farol(&self, farol: i32) -> GString {
        GString::from(&self.escrever(|campanha, texto| campanha.texto_do_farol(farol, texto)))
    }

    /// Título e melhor marca ou, fechada, o que falta para abrir.
    #[func]
    fn texto_da_missao(&self, missao: i32) -> GString {
        let texto = self.escrever(|campanha, texto| {
            let missao = campanha.missao(missao);
            missao.map(|missao| campanha.texto_da_missao(missao, texto))
        });
        texto.map_or_else(GString::new, |texto| GString::from(&texto))
    }

    #[func]
    fn aberta(&self, missao: i32) -> bool {
        self.campanha.missao(missao).is_some_and(|x| x.aberta)
    }

    /// A primeira aberta que falta vencer, ou zero.
    #[func]
    fn da_vez(&self) -> i32 {
        self.campanha.da_vez().map_or(0, |missao| missao.numero)
    }

    /// Falso se a missão não existe ou está fechada.
    #[func]
    fn escolher(&mut self, missao: i32) -> bool {
        self.campanha.escolher(missao)
    }

    #[func]
    fn escolhida(&self) -> i32 {
        self.campanha.escolhida().numero
    }

    // Daqui em diante, o que é da missão escolhida.

    #[func]
    fn titulo(&self) -> GString {
        GString::from(&self.campanha.escolhida().titulo)
    }

    #[func]
    fn historia(&self) -> GString {
        GString::from(&self.campanha.escolhida().historia)
    }

    #[func]
    fn dica(&self) -> GString {
        GString::from(&self.campanha.escolhida().dica)
    }

    /// Da formação que ela usa: 0 Bronze, 1 Prata, 2 Ouro.
    #[func]
    fn rank(&self) -> i32 {
        self.campanha.escolhida().rank
    }

    /// A melhor marca, de 1 a 3, ou zero se ainda não foi vencida.
    #[func]
    fn estrelas(&self) -> i32 {
        self.campanha.escolhida().estrelas
    }

    /// Verdadeiro se o Eco ainda não tem uma formação do jogador para copiar.
    #[func]
    fn espera_a_copia(&self) -> bool {
        self.campanha.escolhida().espera_a_copia()
    }

    /// O da primeira vitória.
    #[func]
    fn premio(&self) -> GString {
        GString::from(&self.escrever(|campanha, texto| campanha.escolhida().texto_do_premio(texto)))
    }

    /// Uma linha por nave, e a dos módulos no fim.
    #[func]
    fn frota_do_rival(&self) -> PackedStringArray {
        let linhas = self.escrever(|campanha, texto| {
            let missao = campanha.escolhida();
            missao.textos_da_frota_do_rival(texto)
        });
        linhas.iter().map(GString::from).collect()
    }

    /// Para o resultado da primeira vitória. Vazio se a missão não acende Farol.
    #[func]
    fn farol_que_acendeu(&self) -> GString {
        GString::from(&self.escrever(|campanha, texto| {
            campanha.texto_do_farol_que_acendeu(campanha.escolhida().numero, texto)
        }))
    }
}
