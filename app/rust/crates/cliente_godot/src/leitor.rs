use cliente_nucleo::{Acao, Celula, Disparo, Escolha, Evento, Lado, Leitor, Luta, Peca, Resultado};
use godot::prelude::*;

/// Uma luta já decidida pelo servidor, para a cena animar.
///
/// As peças são numeradas de 0 a `quantidade_de_pecas() - 1`, e os sinais usam
/// esse número. Lugar é em quadrantes a partir do centro: a cena escolhe a escala.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct LeitorDaLuta {
    leitor: Leitor,
    chave: GString,
    /// O que foi pedido. Falta se o pedido nem saiu do app.
    escolha: Option<Escolha>,
    avisou_o_fim: bool,
    base: Base<RefCounted>,
}

impl LeitorDaLuta {
    pub fn novo(leitor: Leitor, chave: GString, escolha: Option<Escolha>) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            leitor,
            chave,
            escolha,
            avisou_o_fim: false,
            base,
        })
    }

    /// Monta o que a tela mostra, com os textos de `textos/`.
    fn escrever<T>(&self, montar: impl FnOnce(&Luta, &dyn Fn(&str) -> String) -> T) -> T {
        let base = self.base();
        let texto = |chave: &str| base.tr(&StringName::from(chave)).to_string();
        montar(self.leitor.luta(), &texto)
    }

    fn peca(&self, numero: i64) -> Option<&Peca> {
        let peca = usize::try_from(numero)
            .ok()
            .and_then(|numero| self.leitor.luta().pecas.get(numero));
        if peca.is_none() {
            godot_error!("a luta não tem a peça {numero}");
        }
        peca
    }

    fn emitir(&mut self, eventos: &[Evento]) {
        for evento in eventos {
            let peca = numero(evento.peca);
            let mut sinais = self.signals();
            match evento.acao {
                Acao::Avanco { celula } => sinais.avancou().emit(peca, lugar(celula)),
                Acao::Tiro { alvo, disparo } => {
                    let disparo = StringName::from(match disparo {
                        Disparo::Laser => "laser",
                        Disparo::Missil => "missil",
                        Disparo::Bomba => "bomba",
                        Disparo::Pulso => "pulso",
                    });
                    sinais.atirou().emit(peca, numero(alvo), &disparo);
                }
                Acao::Dano { vida } => sinais.sofreu_dano().emit(peca, vida),
                Acao::Conserto { vida } => sinais.foi_consertada().emit(peca, vida),
                Acao::Defletor { carga } => sinais.defletor_mudou().emit(peca, carga),
                Acao::Queda => sinais.caiu().emit(peca),
                Acao::Volta { vida, celula } => sinais.voltou().emit(peca, vida, lugar(celula)),
                Acao::Destruicao { .. } => sinais.destruida().emit(peca),
            }
            if let Acao::Destruicao {
                expoe: Some(nave_mae),
            } = evento.acao
            {
                // O gdext só aceita um sinal por `signals()`.
                drop(sinais);
                self.signals().exposta().emit(numero(nave_mae));
            }
        }
        if self.leitor.terminou() && !self.avisou_o_fim {
            self.avisou_o_fim = true;
            self.signals().terminou().emit();
        }
    }
}

/// São no máximo 12 peças.
fn numero(peca: usize) -> i64 {
    i64::try_from(peca).unwrap_or(i64::MAX)
}

fn lugar(celula: Celula) -> Vector3 {
    let [x, y, z] = celula.do_centro();
    Vector3::new(x as f32, y as f32, z as f32)
}

#[godot_api]
impl LeitorDaLuta {
    #[signal]
    pub fn avancou(peca: i64, lugar: Vector3);
    /// `disparo` é `laser`, `missil`, `bomba` ou `pulso`.
    #[signal]
    pub fn atirou(peca: i64, alvo: i64, disparo: StringName);
    /// `vida` é a que ficou.
    #[signal]
    pub fn sofreu_dano(peca: i64, vida: f64);
    #[signal]
    pub fn foi_consertada(peca: i64, vida: f64);
    /// `carga` é a que sobrou. Zero é defletor quebrado.
    #[signal]
    pub fn defletor_mudou(peca: i64, carga: f64);
    /// Ainda volta pelo Hangar.
    #[signal]
    pub fn caiu(peca: i64);
    #[signal]
    pub fn voltou(peca: i64, vida: f64, lugar: Vector3);
    #[signal]
    pub fn destruida(peca: i64);
    /// A nave-mãe que acabou de perder a última nave.
    #[signal]
    pub fn exposta(nave_mae: i64);
    /// Uma vez, depois do último evento.
    #[signal]
    pub fn terminou();

    /// Anda o tempo real, em segundos, e emite os eventos que aconteceram nele.
    #[func]
    fn avancar(&mut self, segundos: f64) {
        let eventos = self.leitor.avancar(segundos).to_vec();
        self.emitir(&eventos);
    }

    /// Vai ao fim, emitindo tudo o que faltava.
    #[func]
    fn pular(&mut self) {
        let eventos = self.leitor.pular().to_vec();
        self.emitir(&eventos);
    }

    #[func]
    fn pausar(&mut self, pausado: bool) {
        self.leitor.pausar(pausado);
    }

    #[func]
    fn mudar_velocidade(&mut self, velocidade: f64) {
        self.leitor.mudar_velocidade(velocidade);
    }

    /// Tempo da luta já mostrado.
    #[func]
    fn segundos(&self) -> f64 {
        self.leitor.segundos()
    }

    /// A do pedido, e não o `id` que o servidor deu à luta.
    #[func]
    fn chave(&self) -> GString {
        self.chave.clone()
    }

    /// O número da lição, ou zero se a luta não é da Academia.
    #[func]
    fn licao(&self) -> i32 {
        match self.escolha {
            Some(Escolha::Licao { licao, .. }) => licao,
            _ => 0,
        }
    }

    /// O número da missão, ou zero se a luta não é da campanha.
    #[func]
    fn missao(&self) -> i32 {
        match self.escolha {
            Some(Escolha::Missao { missao }) => missao,
            _ => 0,
        }
    }

    /// As desta luta, de 1 a 3, ditas pelo servidor. Zero fora da campanha e sem vitória.
    #[func]
    fn estrelas(&self) -> i32 {
        self.leitor.luta().resumo.estrelas
    }

    /// `vitoria`, `derrota` ou `empate`, decidido pelo servidor.
    #[func]
    fn resultado(&self) -> StringName {
        StringName::from(match self.leitor.luta().resultado {
            Resultado::Vitoria => "vitoria",
            Resultado::Derrota => "derrota",
            Resultado::Empate => "empate",
        })
    }

    #[func]
    fn apelido_do_rival(&self) -> GString {
        GString::from(&self.escrever(Luta::nome_do_rival))
    }

    /// Verdadeiro se o rival é outra formação do jogador.
    #[func]
    fn das_provas(&self) -> bool {
        self.leitor.luta().provas.is_some()
    }

    /// Quem vence com os lados trocados. Vazio fora do campo de provas.
    #[func]
    fn lados_trocados(&self) -> GString {
        GString::from(&self.escrever(Luta::texto_dos_lados_trocados))
    }

    #[func]
    fn da_arena(&self) -> bool {
        self.leitor.luta().da_arena
    }

    /// Nível do rival e nível médio das peças dele.
    #[func]
    fn nivel_do_rival(&self) -> GString {
        GString::from(&self.escrever(Luta::texto_do_nivel_do_rival))
    }

    /// Por que este rival. Vazio se o servidor não disse.
    #[func]
    fn motivo_do_rival(&self) -> GString {
        GString::from(&self.escrever(Luta::texto_do_motivo))
    }

    /// O momento decisivo, em uma frase. Vazia se o servidor não o informa.
    #[func]
    fn frase(&self) -> GString {
        GString::from(&self.escrever(Luta::frase))
    }

    /// Como a luta acabou.
    #[func]
    fn fim(&self) -> GString {
        GString::from(&self.escrever(Luta::texto_do_fim))
    }

    #[func]
    fn premio(&self) -> GString {
        GString::from(&self.escrever(Luta::texto_do_premio))
    }

    /// De três em três: o nome do número, o do jogador e o do rival. Vazio se o
    /// servidor não os informa.
    #[func]
    fn numeros(&self) -> PackedStringArray {
        let celulas = self.escrever(Luta::tabela_dos_numeros);
        celulas.iter().map(GString::from).collect()
    }

    /// Uma linha por nave, e a dos módulos no fim.
    #[func]
    fn frota_do_rival(&self) -> PackedStringArray {
        let linhas = self.escrever(Luta::textos_da_frota_do_rival);
        linhas.iter().map(GString::from).collect()
    }

    #[func]
    fn quantidade_de_pecas(&self) -> i64 {
        numero(self.leitor.luta().pecas.len())
    }

    /// Como no contrato: `fc`, `sa`. A nave-mãe é `t`.
    #[func]
    fn codigo_da_peca(&self, numero: i64) -> GString {
        self.peca(numero)
            .map_or_else(GString::new, |peca| GString::from(peca.codigo.as_str()))
    }

    #[func]
    fn e_nave_mae(&self, numero: i64) -> bool {
        self.peca(numero).is_some_and(Peca::nave_mae)
    }

    #[func]
    fn e_do_rival(&self, numero: i64) -> bool {
        self.peca(numero)
            .is_some_and(|peca| peca.lado == Lado::Rival)
    }

    #[func]
    fn tem_defletor(&self, numero: i64) -> bool {
        self.peca(numero).is_some_and(|peca| peca.defletor > 0)
    }

    #[func]
    fn lugar_da_peca(&self, numero: i64) -> Vector3 {
        self.peca(numero)
            .map_or(Vector3::ZERO, |peca| lugar(peca.celula))
    }

    #[func]
    fn vida_cheia(&self, numero: i64) -> f64 {
        self.peca(numero).map_or(0.0, |peca| peca.vida_cheia)
    }
}
