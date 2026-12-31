use cliente_nucleo::{ErroDeEvolucao, Evolucao, Jogador};
use godot::prelude::*;

/// A evolução das peças, para a tela Evolução desenhar.
///
/// Peça e atributo são os códigos do contrato, como `fc` e `L`. Quem pede a mudança ao
/// servidor é o `ClienteDoJogo`.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct EvolucaoDasPecas {
    evolucao: Evolucao,
    base: Base<RefCounted>,
}

impl EvolucaoDasPecas {
    pub fn nova(evolucao: Evolucao) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { evolucao, base })
    }

    pub fn atualizar(&mut self, jogador: Jogador) {
        self.evolucao.atualizar(jogador);
    }

    pub fn evolucao(&self) -> &Evolucao {
        &self.evolucao
    }

    pub fn frase(&self, erro: ErroDeEvolucao) -> GString {
        let chave = format!("RECUSA_{}", erro.codigo().to_uppercase());
        let mut frase = self.base().tr(&StringName::from(&chave)).to_string();
        if let Some((custo, moedas)) = erro.numeros() {
            frase = frase
                .replace("{custo}", &custo.to_string())
                .replace("{moedas}", &moedas.to_string());
        }
        GString::from(&frase)
    }
}

#[godot_api]
impl EvolucaoDasPecas {
    #[func]
    fn moedas(&self) -> i32 {
        self.evolucao.jogador().moedas
    }

    /// Todas as que existem, liberadas ou não.
    #[func]
    fn pecas(&self) -> PackedStringArray {
        let pecas = self.evolucao.jogador().pecas.iter();
        pecas.map(|peca| GString::from(&peca.peca)).collect()
    }

    /// Zero se a peça não foi liberada.
    #[func]
    fn nivel(&self, peca: GString) -> i64 {
        inteiro(self.evolucao.nivel_de(&peca.to_string()))
    }

    /// Moedas para liberar ou para o próximo nível. Menos um se não há próximo.
    #[func]
    fn custo(&self, peca: GString) -> i32 {
        self.evolucao.custo_de(&peca.to_string()).unwrap_or(-1)
    }

    #[func]
    fn escolhida(&self) -> GString {
        GString::from(&self.evolucao.escolhida().peca)
    }

    #[func]
    fn escolher(&mut self, peca: GString) -> bool {
        self.evolucao.escolher(&peca.to_string())
    }

    /// As letras que a peça escolhida pode usar. Vazio se ela não é nave.
    #[func]
    fn letras(&self) -> PackedStringArray {
        em_textos(self.evolucao.escolhida().atributos.chars())
    }

    /// As letras em uso na peça escolhida, uma por nível.
    #[func]
    fn atributos(&self) -> PackedStringArray {
        em_textos(self.evolucao.atributos().chars())
    }

    /// Quantos lugares de atributo mostrar, com o do próximo nível.
    #[func]
    fn lugares(&self) -> i64 {
        inteiro(self.evolucao.lugares())
    }

    /// As letras que o lugar aceita, a partir de 0.
    #[func]
    fn opcoes(&self, lugar: i64) -> PackedStringArray {
        em_textos(self.evolucao.opcoes(indice(lugar)))
    }

    #[func]
    fn pode(&self, lugar: i64, letra: GString) -> bool {
        self.evolucao.pode(indice(lugar), &letra.to_string())
    }

    /// O atributo escolhido para o próximo nível. Vazio é nenhum.
    #[func]
    fn novo_atributo(&self) -> GString {
        let novo = self.evolucao.novo().map(String::from);
        GString::from(&novo.unwrap_or_default())
    }

    /// Escolher de novo o mesmo desfaz a escolha. Devolve a frase da recusa.
    #[func]
    fn escolher_atributo(&mut self, letra: GString) -> GString {
        let escolha = self.evolucao.escolher_atributo(&letra.to_string());
        escolha.map_or_else(|erro| self.frase(erro), |()| GString::new())
    }
}

fn em_textos(letras: impl Iterator<Item = char>) -> PackedStringArray {
    letras
        .map(|letra| GString::from(&String::from(letra)))
        .collect()
}

/// Negativo vira um lugar que nenhuma peça tem.
pub fn indice(lugar: i64) -> usize {
    usize::try_from(lugar).unwrap_or(usize::MAX)
}

fn inteiro(valor: usize) -> i64 {
    i64::try_from(valor).unwrap_or(i64::MAX)
}
