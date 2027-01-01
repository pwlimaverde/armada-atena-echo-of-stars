use cliente_nucleo::{ErroDeMontagem, EstadoDaVaga, Jogador, Oficina, Recusa, Vaga};
use godot::prelude::*;

/// A montagem da frota, para a tela Frota desenhar.
///
/// Peça e quadrante são os códigos do contrato, como `fc` e `C1T`. O que não cabe
/// devolve a frase para o jogador, e a formação fica como estava.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct OficinaDaFrota {
    oficina: Oficina,
    base: Base<RefCounted>,
}

impl OficinaDaFrota {
    pub fn nova(oficina: Oficina) -> Gd<Self> {
        Gd::from_init_fn(|base| Self { oficina, base })
    }

    pub fn atualizar(&mut self, jogador: Jogador) {
        self.oficina.atualizar(jogador);
    }

    pub fn oficina(&self) -> &Oficina {
        &self.oficina
    }

    fn frase(&self, erro: ErroDeMontagem) -> GString {
        let chave = format!("MONTAGEM_{}", erro.codigo().to_uppercase());
        let mut frase = self.base().tr(&StringName::from(&chave)).to_string();
        if let Some((limite, usadas)) = erro.numeros() {
            frase = frase
                .replace("{limite}", &limite.to_string())
                .replace("{usadas}", &usadas.to_string());
        }
        GString::from(&frase)
    }

    fn resposta(&self, mudanca: Result<(), Box<Recusa>>) -> GString {
        mudanca.map_or_else(|recusa| self.frase(recusa.erro), |()| GString::new())
    }
}

#[godot_api]
impl OficinaDaFrota {
    #[func]
    fn naves_liberadas(&self) -> PackedStringArray {
        let naves = self.oficina.jogador().naves.iter();
        naves.map(GString::from).collect()
    }

    #[func]
    fn modulos_liberados(&self) -> PackedStringArray {
        let modulos = self.oficina.jogador().modulos.iter();
        modulos.map(|modulo| GString::from(&modulo.peca)).collect()
    }

    #[func]
    fn defletor_liberado(&self) -> bool {
        self.oficina.jogador().tem_defletor
    }

    /// Ranks a que o jogador chegou, a partir de 1.
    #[func]
    fn quantidade_de_ranks(&self) -> i64 {
        inteiro(self.oficina.jogador().limites.len())
    }

    /// 0 Bronze, 1 Prata, 2 Ouro.
    #[func]
    pub fn rank(&self) -> i32 {
        self.oficina.vaga().rank
    }

    /// Abre a formação ativa do rank.
    #[func]
    pub fn abrir_rank(&mut self, rank: i32) -> bool {
        self.oficina.abrir_rank(rank)
    }

    #[func]
    fn quantidade_de_vagas(&self) -> i32 {
        self.oficina.limites().vagas
    }

    /// A partir de 1.
    #[func]
    fn vaga(&self) -> i32 {
        self.oficina.vaga().numero
    }

    #[func]
    fn abrir_vaga(&mut self, numero: i32) -> bool {
        let rank = self.oficina.vaga().rank;
        self.oficina.abrir(Vaga { rank, numero })
    }

    /// A vaga que ataca e defende neste rank. Zero é nenhuma.
    #[func]
    fn vaga_ativa(&self) -> i32 {
        self.oficina.ativa().unwrap_or_default()
    }

    /// Verdadeiro se há mudança por salvar na vaga aberta.
    #[func]
    fn mudou(&self) -> bool {
        self.oficina.mudou()
    }

    /// O que o servidor guarda na vaga deste rank: `vazia`, `incompleta` ou `pronta`.
    #[func]
    fn estado_da_vaga(&self, numero: i32) -> StringName {
        StringName::from(match self.oficina.estado(numero) {
            EstadoDaVaga::Vazia => "vazia",
            EstadoDaVaga::Incompleta => "incompleta",
            EstadoDaVaga::Pronta => "pronta",
        })
    }

    /// Verdadeiro se há mudança por salvar nesta vaga do rank aberto.
    #[func]
    fn vaga_mudou(&self, numero: i32) -> bool {
        self.oficina.mudou_em(numero)
    }

    /// Abre a vaga com uma cópia da ativa, por salvar.
    #[func]
    fn copiar_ativa(&mut self, numero: i32) -> bool {
        self.oficina.copiar_ativa(numero)
    }

    #[func]
    fn naves_em_uso(&self) -> i64 {
        inteiro(self.oficina.formacao().naves.len())
    }

    #[func]
    fn limite_de_naves(&self) -> i64 {
        inteiro(self.oficina.limites().naves)
    }

    #[func]
    fn encaixes_em_uso(&self) -> i64 {
        inteiro(self.oficina.encaixes_em_uso())
    }

    #[func]
    fn limite_de_encaixes(&self) -> i64 {
        inteiro(self.oficina.limites().encaixes)
    }

    #[func]
    fn e_da_nave_mae(&self, quadrante: GString) -> bool {
        Oficina::da_nave_mae(&quadrante.to_string())
    }

    /// Vazio se o quadrante está livre.
    #[func]
    fn nave_em(&self, quadrante: GString) -> GString {
        self.oficina
            .nave_em(&quadrante.to_string())
            .map_or_else(GString::new, |nave| GString::from(&nave.peca))
    }

    /// Vazio se a nave está fora do cubo.
    #[func]
    fn quadrante_da(&self, nave: GString) -> GString {
        self.oficina
            .nave(&nave.to_string())
            .map_or_else(GString::new, |nave| GString::from(&nave.quadrante))
    }

    #[func]
    fn tem_defletor(&self, nave: GString) -> bool {
        let nave = self.oficina.nave(&nave.to_string());
        nave.is_some_and(|nave| nave.defletor)
    }

    #[func]
    fn quantos_modulos(&self, modulo: GString) -> i64 {
        inteiro(self.oficina.quantos(&modulo.to_string()))
    }

    #[func]
    fn limite_do_modulo(&self, modulo: GString) -> i64 {
        inteiro(self.oficina.maximo(&modulo.to_string()))
    }

    /// A nave que o próximo toque no cubo coloca ou move. Vazio é nenhuma.
    #[func]
    fn escolhida(&self) -> GString {
        self.oficina
            .escolhida()
            .map_or_else(GString::new, GString::from)
    }

    /// Escolher de novo a mesma nave desfaz a escolha.
    #[func]
    fn escolher(&mut self, nave: GString) {
        self.oficina.escolher(&nave.to_string());
    }

    /// Com nave escolhida, coloca ou move. Sem ela, escolhe a do quadrante.
    #[func]
    fn tocar(&mut self, quadrante: GString) -> GString {
        let mudanca = self.oficina.tocar(&quadrante.to_string());
        self.resposta(mudanca)
    }

    #[func]
    fn tirar_escolhida(&mut self) {
        self.oficina.tirar_escolhida();
    }

    #[func]
    fn trocar_defletor(&mut self, nave: GString) -> GString {
        let mudanca = self.oficina.trocar_defletor(&nave.to_string());
        self.resposta(mudanca)
    }

    #[func]
    fn acoplar(&mut self, modulo: GString) -> GString {
        let mudanca = self.oficina.acoplar(&modulo.to_string());
        self.resposta(mudanca)
    }

    #[func]
    fn desacoplar(&mut self, modulo: GString) {
        self.oficina.desacoplar(&modulo.to_string());
    }

    /// Vazio se a formação pode lutar. Senão, a frase com o motivo.
    #[func]
    fn conferir_para_lutar(&self) -> GString {
        let conferida = self.oficina.conferir_para_lutar();
        conferida.map_or_else(|erro| self.frase(erro), |()| GString::new())
    }
}

fn inteiro(valor: usize) -> i64 {
    i64::try_from(valor).unwrap_or(i64::MAX)
}
