//! A montagem da frota. Conferir aqui é ajuda para a tela: quem decide é o servidor,
//! e é dele que vêm os limites.

use std::collections::HashMap;

use contrato::v1;

use crate::evolucao::{Modelo, PecaDoJogo};
use crate::resumo::Textos;

/// Código do Defletor no contrato.
const DEFLETOR: &str = "m";
/// O quadrante central de trás, reservado pelo servidor.
const DA_NAVE_MAE: &str = "C2T";
const NAVE_MAE: &str = "t";

/// O dono da conta, como o servidor o mostra a ele mesmo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jogador {
    pub apelido: String,
    /// Conta nova, que ainda não venceu a primeira lição. Sem ela, a Arena e o treino estão
    /// fechados, e nada dá experiência. Falso se o servidor não informa o nível.
    pub primeira_luta: bool,
    /// Zero se o servidor não informa.
    pub nivel: i32,
    pub xp: i32,
    /// Onde o nível atual começa.
    pub xp_do_nivel: i32,
    /// Onde o próximo começa. Zero no último nível.
    pub xp_do_proximo_nivel: i32,
    /// Códigos das naves liberadas.
    pub naves: Vec<String>,
    pub tem_defletor: bool,
    pub modulos: Vec<ModuloLiberado>,
    pub formacoes: Vec<FormacaoSalva>,
    /// Um por rank a que ele chegou, do Bronze em diante. Vazio se o servidor é
    /// anterior a este campo.
    pub limites: Vec<LimitesDoRank>,
    pub moedas: i32,
    /// Lutas com prêmio que restam hoje.
    pub lutas_restantes: i32,
    /// As peças liberadas.
    pub modelos: Vec<Modelo>,
    /// Todas as que existem. Vazio se o servidor é anterior a este campo.
    pub pecas: Vec<PecaDoJogo>,
}

impl Jogador {
    /// A formação em uso no rank mais alto.
    pub fn frota_em_uso(&self) -> Option<&Formacao> {
        let rank = self.limites.last()?.rank;
        guardada(self, vaga_inicial(self, rank)).filter(|_| ativa(self, rank).is_some())
    }

    /// De 0 a 1, quanto do nível já passou. `None` se o servidor não informa a faixa.
    pub fn fracao_do_nivel(&self) -> Option<f64> {
        match (self.xp_do_nivel, self.xp_do_proximo_nivel) {
            (0, 0) => None,
            (_, 0) => Some(1.0),
            (de, ate) if ate > de => {
                let fracao = f64::from(self.xp - de) / f64::from(ate - de);
                Some(fracao.clamp(0.0, 1.0))
            }
            _ => None,
        }
    }

    /// Rank e nível. Vazio se o servidor não os informa.
    pub fn texto_do_nivel(&self, texto: Textos) -> String {
        let rank = self.limites.last().map(|limites| limites.rank);
        match rank {
            Some(rank) if self.nivel > 0 => texto("NIVEL_DO_JOGADOR")
                .replace("{rank}", &texto(&format!("RANK_{rank}")))
                .replace("{nivel}", &self.nivel.to_string()),
            _ => String::new(),
        }
    }

    /// Quanto falta para o próximo nível. Vazio se o servidor não informa a faixa.
    pub fn texto_do_que_falta(&self, texto: Textos) -> String {
        match (self.xp_do_nivel, self.xp_do_proximo_nivel) {
            (0, 0) => String::new(),
            (_, 0) => texto("NIVEL_MAXIMO"),
            (_, ate) => texto("NIVEL_FALTA")
                .replace("{xp}", &(ate - self.xp).to_string())
                .replace("{nivel}", &(self.nivel + 1).to_string()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuloLiberado {
    pub peca: String,
    /// Quantos cabem na mesma formação.
    pub maximo: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormacaoSalva {
    pub vaga: Vaga,
    pub ativa: bool,
    pub formacao: Formacao,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitesDoRank {
    pub rank: i32,
    pub naves: usize,
    pub encaixes: usize,
    pub vagas: i32,
}

/// Onde a formação fica guardada. Os números são os do contrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vaga {
    pub rank: i32,
    pub numero: i32,
}

/// Se o que o servidor guarda na vaga dá para lutar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDaVaga {
    Vazia,
    /// Faltam naves para o rank.
    Incompleta,
    Pronta,
}

/// A ordem das peças faz parte da formação: o servidor a leva para a luta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Formacao {
    pub naves: Vec<NaveMontada>,
    pub modulos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaveMontada {
    pub peca: String,
    /// Como no contrato: `C1F` é setor, coluna e linha.
    pub quadrante: String,
    pub defletor: bool,
}

impl NaveMontada {
    /// Coluna, altura e linha, a partir do centro do cubo. A frente é -1.
    pub fn lugar(&self) -> [i8; 3] {
        lugar(&self.quadrante)
    }
}

/// Como `NaveMontada::lugar`. Letra que não existe fica no centro.
fn lugar(quadrante: &str) -> [i8; 3] {
    let mut letras = quadrante.chars();
    let altura = match letras.next() {
        Some('S') => 1,
        Some('I') => -1,
        _ => 0,
    };
    let coluna = match letras.next() {
        Some('1') => -1,
        Some('3') => 1,
        _ => 0,
    };
    let linha = match letras.next() {
        Some('F') => -1,
        Some('T') => 1,
        _ => 0,
    };
    [coluna, altura, linha]
}

impl Formacao {
    /// Código e lugar de cada nave, com a nave-mãe na frente da lista.
    pub fn no_cubo(&self) -> Vec<(&str, [i8; 3])> {
        let naves = self.naves.iter().map(|x| (x.peca.as_str(), x.lugar()));
        let nave_mae = (NAVE_MAE, lugar(DA_NAVE_MAE));
        std::iter::once(nave_mae).chain(naves).collect()
    }

    fn nave(&self, peca: &str) -> Option<&NaveMontada> {
        self.naves.iter().find(|nave| nave.peca == peca)
    }

    fn encaixes_em_uso(&self) -> usize {
        self.modulos.len() + self.naves.iter().filter(|nave| nave.defletor).count()
    }

    fn quantos(&self, modulo: &str) -> usize {
        self.modulos.iter().filter(|x| *x == modulo).count()
    }
}

/// Por que a formação não vale. Os códigos são os do servidor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeMontagem {
    #[error("{usadas} naves, e cabem {limite}")]
    NavesDemais { limite: usize, usadas: usize },
    /// Dá para salvar assim, mas não para lutar.
    #[error("{usadas} naves, e a luta pede {limite}")]
    NavesFaltando { limite: usize, usadas: usize },
    #[error("nave repetida")]
    NaveRepetida,
    #[error("quadrante da nave-mãe")]
    QuadranteDaNaveMae,
    #[error("duas naves no mesmo quadrante")]
    QuadranteRepetido,
    #[error("{usadas} módulos iguais, e cabem {limite}")]
    ModulosDemais { limite: usize, usadas: usize },
    #[error("{usadas} encaixes em uso, e a nave-mãe tem {limite}")]
    EncaixesDemais { limite: usize, usadas: usize },
    #[error("peça não liberada")]
    PecaNaoLiberada,
}

impl ErroDeMontagem {
    pub fn codigo(self) -> &'static str {
        match self {
            Self::NavesDemais { .. } => "naves_demais",
            Self::NavesFaltando { .. } => "naves_faltando",
            Self::NaveRepetida => "nave_repetida",
            Self::QuadranteDaNaveMae => "quadrante_da_nave_mae",
            Self::QuadranteRepetido => "quadrante_repetido",
            Self::ModulosDemais { .. } => "modulos_demais",
            Self::EncaixesDemais { .. } => "encaixes_demais",
            Self::PecaNaoLiberada => "peca_nao_liberada",
        }
    }

    /// Os números da frase: o limite e quanto a formação usa.
    pub fn numeros(self) -> Option<(usize, usize)> {
        match self {
            Self::NavesDemais { limite, usadas }
            | Self::NavesFaltando { limite, usadas }
            | Self::ModulosDemais { limite, usadas }
            | Self::EncaixesDemais { limite, usadas } => Some((limite, usadas)),
            Self::NaveRepetida
            | Self::QuadranteDaNaveMae
            | Self::QuadranteRepetido
            | Self::PecaNaoLiberada => None,
        }
    }
}

/// A mudança que não coube. A formação montada continua como estava.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recusa {
    pub erro: ErroDeMontagem,
    /// Como a formação ficaria.
    pub formacao: Formacao,
}

/// O estado da tela de montagem. O que o jogador mudou e não salvou fica guardado
/// por vaga, até ele salvar ou fechar o jogo.
#[derive(Debug, Clone)]
pub struct Oficina {
    jogador: Jogador,
    vaga: Vaga,
    limites: LimitesDoRank,
    rascunhos: HashMap<Vaga, Formacao>,
    escolhida: Option<String>,
    vazia: Formacao,
}

impl Oficina {
    /// Abre a formação ativa do rank mais alto. Sem limites do servidor, não há o que montar.
    pub fn nova(jogador: Jogador) -> Option<Self> {
        let limites = *jogador.limites.last()?;
        let vaga = vaga_inicial(&jogador, limites.rank);
        Some(Self {
            jogador,
            vaga,
            limites,
            rascunhos: HashMap::new(),
            escolhida: None,
            vazia: Formacao::default(),
        })
    }

    /// Troca o que veio do servidor. Rascunho igual ao que ele guardou deixa de existir.
    pub fn atualizar(&mut self, jogador: Jogador) {
        let Some(limites) = limites_do_rank(&jogador, self.vaga.rank) else {
            return;
        };
        self.limites = limites;
        self.jogador = jogador;
        let jogador = &self.jogador;
        self.rascunhos
            .retain(|vaga, rascunho| guardada(jogador, *vaga) != Some(&*rascunho));
    }

    /// Falso se o jogador não tem esta vaga.
    pub fn abrir(&mut self, vaga: Vaga) -> bool {
        match limites_do_rank(&self.jogador, vaga.rank) {
            Some(limites) if (1..=limites.vagas).contains(&vaga.numero) => {
                self.limites = limites;
                self.vaga = vaga;
                self.escolhida = None;
                true
            }
            _ => false,
        }
    }

    /// Abre a formação ativa do rank.
    pub fn abrir_rank(&mut self, rank: i32) -> bool {
        self.abrir(vaga_inicial(&self.jogador, rank))
    }

    pub fn jogador(&self) -> &Jogador {
        &self.jogador
    }

    pub fn vaga(&self) -> Vaga {
        self.vaga
    }

    pub fn limites(&self) -> LimitesDoRank {
        self.limites
    }

    /// A formação da vaga aberta, com o que ainda não foi salvo.
    pub fn formacao(&self) -> &Formacao {
        self.rascunhos
            .get(&self.vaga)
            .or_else(|| guardada(&self.jogador, self.vaga))
            .unwrap_or(&self.vazia)
    }

    /// Há mudança que o servidor ainda não guardou.
    pub fn mudou(&self) -> bool {
        self.rascunhos.contains_key(&self.vaga)
    }

    /// A vaga que ataca e defende no rank aberto.
    pub fn ativa(&self) -> Option<i32> {
        ativa(&self.jogador, self.vaga.rank)
    }

    /// De uma vaga do rank aberto. O que não foi salvo não conta: a luta usa o que o
    /// servidor guardou.
    pub fn estado(&self, numero: i32) -> EstadoDaVaga {
        match guardada(&self.jogador, self.no_rank(numero)) {
            None => EstadoDaVaga::Vazia,
            Some(salva) if salva.naves.len() < self.limites.naves => EstadoDaVaga::Incompleta,
            Some(_) => EstadoDaVaga::Pronta,
        }
    }

    /// Há mudança por salvar nesta vaga do rank aberto.
    pub fn mudou_em(&self, numero: i32) -> bool {
        self.rascunhos.contains_key(&self.no_rank(numero))
    }

    /// Abre a vaga com uma cópia da formação ativa do rank, por salvar.
    pub fn copiar_ativa(&mut self, numero: i32) -> bool {
        let ativa = self.ativa().map(|ativa| self.no_rank(ativa));
        let copia = ativa.and_then(|ativa| guardada(&self.jogador, ativa).cloned());
        match copia {
            Some(copia) if self.abrir(self.no_rank(numero)) => {
                self.trocar_rascunho(copia);
                true
            }
            _ => false,
        }
    }

    fn no_rank(&self, numero: i32) -> Vaga {
        Vaga {
            rank: self.vaga.rank,
            numero,
        }
    }

    pub fn encaixes_em_uso(&self) -> usize {
        self.formacao().encaixes_em_uso()
    }

    pub fn quantos(&self, modulo: &str) -> usize {
        self.formacao().quantos(modulo)
    }

    pub fn maximo(&self, modulo: &str) -> usize {
        self.liberado(modulo).map_or(0, |modulo| modulo.maximo)
    }

    pub fn nave_em(&self, quadrante: &str) -> Option<&NaveMontada> {
        let naves = &self.formacao().naves;
        naves.iter().find(|nave| nave.quadrante == quadrante)
    }

    /// A nave no cubo, se ela está nele.
    pub fn nave(&self, peca: &str) -> Option<&NaveMontada> {
        self.formacao().nave(peca)
    }

    pub fn da_nave_mae(quadrante: &str) -> bool {
        quadrante == DA_NAVE_MAE
    }

    /// A nave que o próximo toque no cubo coloca ou move.
    pub fn escolhida(&self) -> Option<&str> {
        self.escolhida.as_deref()
    }

    /// Escolher de novo a mesma nave desfaz a escolha.
    pub fn escolher(&mut self, peca: &str) {
        self.escolhida = (self.escolhida() != Some(peca)).then(|| peca.to_owned());
    }

    /// Com nave escolhida, coloca ou move. Sem ela, escolhe a que está no quadrante.
    pub fn tocar(&mut self, quadrante: &str) -> Result<(), Box<Recusa>> {
        let no_lugar = self.nave_em(quadrante).map(|nave| nave.peca.clone());
        match (self.escolhida.clone(), no_lugar) {
            (None, no_lugar) => self.escolhida = no_lugar,
            (Some(escolhida), Some(no_lugar)) if escolhida == no_lugar => self.escolhida = None,
            (Some(escolhida), _) => {
                self.colocar(&escolhida, quadrante)?;
                self.escolhida = None;
            }
        }
        Ok(())
    }

    /// Coloca a nave, ou a move se já está no cubo.
    fn colocar(&mut self, peca: &str, quadrante: &str) -> Result<(), Box<Recusa>> {
        self.mudar(|formacao| {
            let no_cubo = formacao.naves.iter_mut().find(|nave| nave.peca == peca);
            if let Some(nave) = no_cubo {
                nave.quadrante = quadrante.to_owned();
            } else {
                formacao.naves.push(NaveMontada {
                    peca: peca.to_owned(),
                    quadrante: quadrante.to_owned(),
                    defletor: false,
                });
            }
        })
    }

    /// Tira do cubo a nave escolhida, com o defletor dela.
    pub fn tirar_escolhida(&mut self) {
        if let Some(peca) = self.escolhida.take()
            && self.nave(&peca).is_some()
        {
            self.guardar_rascunho(|formacao| formacao.naves.retain(|nave| nave.peca != peca));
        }
    }

    /// Acopla o defletor na nave, ou o tira dela.
    pub fn trocar_defletor(&mut self, peca: &str) -> Result<(), Box<Recusa>> {
        self.mudar(|formacao| {
            for nave in &mut formacao.naves {
                if nave.peca == peca {
                    nave.defletor = !nave.defletor;
                }
            }
        })
    }

    pub fn acoplar(&mut self, modulo: &str) -> Result<(), Box<Recusa>> {
        self.mudar(|formacao| formacao.modulos.push(modulo.to_owned()))
    }

    /// Tira o último módulo deste tipo.
    pub fn desacoplar(&mut self, modulo: &str) {
        if let Some(lugar) = self.formacao().modulos.iter().rposition(|x| x == modulo) {
            self.guardar_rascunho(|formacao| {
                formacao.modulos.remove(lugar);
            });
        }
    }

    /// Para lutar, a formação precisa de todas as naves do nível.
    pub fn conferir_para_lutar(&self) -> Result<(), ErroDeMontagem> {
        let (limite, usadas) = (self.limites.naves, self.formacao().naves.len());
        if usadas < limite {
            return Err(ErroDeMontagem::NavesFaltando { limite, usadas });
        }
        self.conferir(self.formacao())
    }

    /// Na ordem do servidor, para o código ser o mesmo que ele daria.
    fn conferir(&self, formacao: &Formacao) -> Result<(), ErroDeMontagem> {
        let naves = &formacao.naves;
        let (limite, usadas) = (self.limites.naves, naves.len());
        if usadas > limite {
            return Err(ErroDeMontagem::NavesDemais { limite, usadas });
        }
        for (numero, nave) in naves.iter().enumerate() {
            let anteriores = &naves[..numero];
            if anteriores.iter().any(|x| x.peca == nave.peca) {
                return Err(ErroDeMontagem::NaveRepetida);
            }
            if Self::da_nave_mae(&nave.quadrante) {
                return Err(ErroDeMontagem::QuadranteDaNaveMae);
            }
            if anteriores.iter().any(|x| x.quadrante == nave.quadrante) {
                return Err(ErroDeMontagem::QuadranteRepetido);
            }
        }
        for modulo in &self.jogador.modulos {
            let (limite, usadas) = (modulo.maximo, formacao.quantos(&modulo.peca));
            if usadas > limite {
                return Err(ErroDeMontagem::ModulosDemais { limite, usadas });
            }
        }
        let (limite, usadas) = (self.limites.encaixes, formacao.encaixes_em_uso());
        if usadas > limite {
            return Err(ErroDeMontagem::EncaixesDemais { limite, usadas });
        }
        let naves_liberadas = naves.iter().all(|nave| {
            self.jogador.naves.contains(&nave.peca) && (self.jogador.tem_defletor || !nave.defletor)
        });
        let mut modulos = formacao.modulos.iter();
        if !naves_liberadas || modulos.any(|modulo| self.liberado(modulo).is_none()) {
            return Err(ErroDeMontagem::PecaNaoLiberada);
        }
        Ok(())
    }

    fn liberado(&self, modulo: &str) -> Option<&ModuloLiberado> {
        self.jogador.modulos.iter().find(|x| x.peca == modulo)
    }

    fn mudar(&mut self, mudanca: impl FnOnce(&mut Formacao)) -> Result<(), Box<Recusa>> {
        let mut formacao = self.formacao().clone();
        mudanca(&mut formacao);
        match self.conferir(&formacao) {
            Ok(()) => {
                self.trocar_rascunho(formacao);
                Ok(())
            }
            Err(erro) => Err(Box::new(Recusa { erro, formacao })),
        }
    }

    /// Tirar peça nunca quebra regra de montagem.
    fn guardar_rascunho(&mut self, mudanca: impl FnOnce(&mut Formacao)) {
        let mut formacao = self.formacao().clone();
        mudanca(&mut formacao);
        self.trocar_rascunho(formacao);
    }

    fn trocar_rascunho(&mut self, formacao: Formacao) {
        let salva = guardada(&self.jogador, self.vaga).unwrap_or(&self.vazia);
        if *salva == formacao {
            self.rascunhos.remove(&self.vaga);
        } else {
            self.rascunhos.insert(self.vaga, formacao);
        }
    }
}

fn limites_do_rank(jogador: &Jogador, rank: i32) -> Option<LimitesDoRank> {
    jogador.limites.iter().find(|x| x.rank == rank).copied()
}

fn ativa(jogador: &Jogador, rank: i32) -> Option<i32> {
    let mut formacoes = jogador.formacoes.iter();
    formacoes
        .find(|salva| salva.ativa && salva.vaga.rank == rank)
        .map(|salva| salva.vaga.numero)
}

fn vaga_inicial(jogador: &Jogador, rank: i32) -> Vaga {
    let numero = ativa(jogador, rank).unwrap_or(1);
    Vaga { rank, numero }
}

fn guardada(jogador: &Jogador, vaga: Vaga) -> Option<&Formacao> {
    let mut formacoes = jogador.formacoes.iter();
    formacoes
        .find(|salva| salva.vaga == vaga)
        .map(|salva| &salva.formacao)
}

impl From<v1::Eu> for Jogador {
    fn from(eu: v1::Eu) -> Self {
        let liberada = |peca: &str| eu.modelos.iter().any(|modelo| modelo.peca == peca);
        let tem_defletor = liberada(DEFLETOR);
        let modulos = eu
            .limites_dos_modulos
            .iter()
            .filter(|limite| liberada(&limite.peca))
            .map(|limite| ModuloLiberado {
                peca: limite.peca.clone(),
                maximo: quantidade(limite.maximo),
            })
            .collect();
        // Só naves têm atributos.
        let naves = eu.modelos.iter().filter(|x| !x.atributos.is_empty());
        Self {
            naves: naves.map(|modelo| modelo.peca.clone()).collect(),
            tem_defletor,
            modulos,
            apelido: eu.apelido,
            primeira_luta: eu.nivel == 1 && eu.xp == 0,
            nivel: eu.nivel,
            xp: eu.xp,
            xp_do_nivel: eu.xp_do_nivel,
            xp_do_proximo_nivel: eu.xp_do_proximo_nivel,
            formacoes: eu.formacoes.into_iter().map(Into::into).collect(),
            limites: eu.limites.into_iter().map(Into::into).collect(),
            moedas: eu.moedas,
            lutas_restantes: eu.lutas_restantes,
            modelos: eu.modelos.into_iter().map(Into::into).collect(),
            pecas: eu.pecas.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<v1::Formacao> for FormacaoSalva {
    fn from(salva: v1::Formacao) -> Self {
        let naves = salva.naves.into_iter().map(|nave| NaveMontada {
            peca: nave.peca,
            quadrante: nave.quadrante,
            defletor: nave.defletor,
        });
        Self {
            vaga: Vaga {
                rank: salva.rank,
                numero: salva.vaga,
            },
            ativa: salva.ativa,
            formacao: Formacao {
                naves: naves.collect(),
                modulos: salva.modulos,
            },
        }
    }
}

impl From<v1::LimitesDoRank> for LimitesDoRank {
    fn from(limites: v1::LimitesDoRank) -> Self {
        Self {
            rank: limites.rank,
            naves: quantidade(limites.naves),
            encaixes: quantidade(limites.encaixes),
            vagas: limites.vagas,
        }
    }
}

pub(crate) fn quantidade(valor: i32) -> usize {
    usize::try_from(valor).unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::resumo::testes::texto;

    const TEXTOS: &str = include_str!("../../../../godot/textos/pt_BR.csv");

    fn modelo(peca: &str, atributos: &str) -> v1::Modelo {
        v1::Modelo {
            peca: peca.to_owned(),
            nivel: 1,
            atributos: atributos.to_owned(),
        }
    }

    fn montada(peca: &str, quadrante: &str, defletor: bool) -> v1::NaveMontada {
        v1::NaveMontada {
            peca: peca.to_owned(),
            quadrante: quadrante.to_owned(),
            defletor,
        }
    }

    /// Três naves e dois módulos. Cabem 2 naves e 3 encaixes, e tudo está em uso.
    fn eu() -> v1::Eu {
        let limites = |rank, naves, encaixes| v1::LimitesDoRank {
            rank,
            naves,
            encaixes,
            vagas: 3,
        };
        let maximo = |peca: &str, maximo| v1::LimiteDoModulo {
            peca: peca.to_owned(),
            maximo,
        };
        v1::Eu {
            apelido: "Cometa".to_owned(),
            modelos: vec![
                modelo("al", ""),
                modelo("br", ""),
                modelo("fc", "L"),
                modelo("m", ""),
                modelo("sa", "B"),
                modelo("si", "M"),
            ],
            formacoes: vec![v1::Formacao {
                rank: 0,
                vaga: 1,
                ativa: true,
                naves: vec![montada("fc", "C1T", true), montada("sa", "I3T", false)],
                modulos: vec!["al".to_owned(), "br".to_owned()],
            }],
            limites: vec![limites(0, 2, 3)],
            limites_dos_modulos: vec![maximo("br", 2), maximo("al", 2), maximo("ha", 1)],
            ..v1::Eu::default()
        }
    }

    fn oficina() -> Oficina {
        Oficina::nova(eu().into()).unwrap()
    }

    fn todos_os_quadrantes() -> Vec<String> {
        let mut todos = Vec::new();
        for setor in ["S", "C", "I"] {
            for coluna in ["1", "2", "3"] {
                for linha in ["F", "M", "T"] {
                    todos.push(format!("{setor}{coluna}{linha}"));
                }
            }
        }
        todos
    }

    fn colocar(oficina: &mut Oficina, peca: &str, quadrante: &str) -> Result<(), ErroDeMontagem> {
        oficina.escolhida = None;
        oficina.escolher(peca);
        oficina.tocar(quadrante).map_err(|recusa| recusa.erro)
    }

    #[test]
    fn abre_a_ativa_com_os_limites_do_servidor() {
        let oficina = oficina();

        assert_eq!(oficina.vaga(), Vaga { rank: 0, numero: 1 });
        assert_eq!(oficina.ativa(), Some(1));
        assert_eq!(oficina.limites().naves, 2);
        assert_eq!(
            (oficina.encaixes_em_uso(), oficina.limites().encaixes),
            (3, 3)
        );
        assert_eq!(oficina.jogador().naves, ["fc", "sa", "si"]);
        // O Hangar existe, mas este jogador não o liberou.
        assert_eq!((oficina.maximo("br"), oficina.maximo("ha")), (2, 0));
        assert!(!oficina.mudou());
    }

    #[test]
    fn copia_da_ativa_so_fica_pronta_depois_de_salva_e_completa() {
        let mut eu = eu();
        let mut oficina = oficina();
        assert_eq!(oficina.estado(1), EstadoDaVaga::Pronta);
        assert_eq!(oficina.estado(3), EstadoDaVaga::Vazia);

        assert!(oficina.copiar_ativa(3));
        assert_eq!(oficina.vaga().numero, 3);
        assert_eq!(*oficina.formacao(), oficina.jogador().formacoes[0].formacao);
        assert!(oficina.mudou_em(3) && !oficina.mudou_em(1));
        assert_eq!(oficina.estado(3), EstadoDaVaga::Vazia);
        assert!(!oficina.copiar_ativa(9));

        let copia = v1::Formacao {
            vaga: 3,
            ativa: false,
            ..eu.formacoes[0].clone()
        };
        eu.formacoes.push(copia);
        oficina.atualizar(eu.clone().into());
        assert_eq!(oficina.estado(3), EstadoDaVaga::Pronta);
        assert!(!oficina.mudou_em(3));

        eu.formacoes[1].naves.pop();
        oficina.atualizar(eu.into());
        assert_eq!(oficina.estado(3), EstadoDaVaga::Incompleta);
    }

    #[test]
    fn servidor_sem_os_limites_nao_abre_a_montagem() {
        let antigo = v1::Eu {
            limites: Vec::new(),
            ..eu()
        };
        assert!(Oficina::nova(antigo.into()).is_none());
    }

    #[test]
    fn a_nave_vai_aos_26_quadrantes_e_nunca_ao_da_nave_mae() {
        let mut oficina = oficina();
        oficina.escolher("sa");
        oficina.tirar_escolhida();
        let mut aceitos = 0;
        for quadrante in todos_os_quadrantes() {
            // A outra nave sai da frente.
            let livre = if quadrante == "S1F" { "S1M" } else { "S1F" };
            colocar(&mut oficina, "fc", livre).unwrap();
            match colocar(&mut oficina, "si", &quadrante) {
                Ok(()) => {
                    aceitos += 1;
                    assert_eq!(oficina.nave_em(&quadrante).unwrap().peca, "si");
                    oficina.escolher("si");
                    oficina.tirar_escolhida();
                }
                Err(erro) => {
                    assert_eq!(erro, ErroDeMontagem::QuadranteDaNaveMae);
                    assert_eq!(quadrante, "C2T");
                }
            }
        }
        assert_eq!(aceitos, 26);
    }

    #[test]
    fn mover_leva_o_defletor_e_mantem_a_ordem() {
        let mut oficina = oficina();

        colocar(&mut oficina, "fc", "S2M").unwrap();

        let naves = &oficina.formacao().naves;
        assert_eq!(naves[0].peca, "fc");
        assert_eq!(naves[0].quadrante, "S2M");
        assert!(naves[0].defletor);
        assert_eq!(naves.len(), 2);
        assert!(oficina.mudou());
        colocar(&mut oficina, "fc", "C1T").unwrap();
        assert!(!oficina.mudou());
    }

    #[test]
    fn tocar_sem_escolha_escolhe_a_nave_do_lugar_e_tocar_de_novo_desfaz() {
        let mut oficina = oficina();
        oficina.tocar("S1F").unwrap();
        oficina.tocar("C2T").unwrap();
        assert_eq!(oficina.escolhida(), None);

        oficina.tocar("C1T").unwrap();
        assert_eq!(oficina.escolhida(), Some("fc"));
        oficina.tocar("C1T").unwrap();
        assert_eq!(oficina.escolhida(), None);
        assert!(!oficina.mudou());
    }

    #[test]
    fn o_contador_acompanha_modulo_e_defletor() {
        let mut oficina = oficina();
        oficina.desacoplar("al");
        assert_eq!(oficina.encaixes_em_uso(), 2);
        oficina.trocar_defletor("fc").unwrap();
        assert_eq!(oficina.encaixes_em_uso(), 1);
        oficina.trocar_defletor("sa").unwrap();
        oficina.acoplar("br").unwrap();
        assert_eq!((oficina.encaixes_em_uso(), oficina.quantos("br")), (3, 2));
        // A nave leva o defletor dela.
        oficina.escolher("sa");
        oficina.tirar_escolhida();
        assert_eq!(oficina.encaixes_em_uso(), 2);
    }

    #[test]
    fn o_que_nao_cabe_e_recusado_e_nada_muda() {
        let mut oficina = oficina();
        let antes = oficina.formacao().clone();

        let erros = [
            colocar(&mut oficina, "si", "S1F").unwrap_err(),
            colocar(&mut oficina, "fc", "C2T").unwrap_err(),
            colocar(&mut oficina, "fc", "I3T").unwrap_err(),
            oficina.acoplar("br").unwrap_err().erro,
            oficina.trocar_defletor("sa").unwrap_err().erro,
        ];

        let encaixes = ErroDeMontagem::EncaixesDemais {
            limite: 3,
            usadas: 4,
        };
        let esperados = [
            ErroDeMontagem::NavesDemais {
                limite: 2,
                usadas: 3,
            },
            ErroDeMontagem::QuadranteDaNaveMae,
            ErroDeMontagem::QuadranteRepetido,
            encaixes,
            encaixes,
        ];
        assert_eq!(erros, esperados);
        assert_eq!(*oficina.formacao(), antes);

        oficina.desacoplar("al");
        oficina.acoplar("br").unwrap();
        let terceiro = oficina.acoplar("br").unwrap_err().erro;
        assert_eq!(terceiro.codigo(), "modulos_demais");
        oficina.desacoplar("br");
        let nao_liberado = oficina.acoplar("ha").unwrap_err().erro;
        assert_eq!(nao_liberado, ErroDeMontagem::PecaNaoLiberada);
    }

    #[test]
    fn faltando_nave_nao_da_para_lutar() {
        let mut oficina = oficina();
        assert_eq!(oficina.conferir_para_lutar(), Ok(()));
        oficina.escolher("sa");
        oficina.tirar_escolhida();
        assert_eq!(
            oficina.conferir_para_lutar(),
            Err(ErroDeMontagem::NavesFaltando {
                limite: 2,
                usadas: 1
            })
        );
    }

    #[test]
    fn o_rascunho_fica_na_vaga_ate_o_servidor_guardar_igual() {
        let mut oficina = oficina();
        oficina.desacoplar("al");
        assert!(oficina.abrir(Vaga { rank: 0, numero: 2 }));
        assert!(!oficina.mudou());
        assert_eq!(*oficina.formacao(), Formacao::default());
        assert!(oficina.abrir(Vaga { rank: 0, numero: 1 }));
        assert!(oficina.mudou());

        // O jogador chega de novo, sem a mudança: ela continua por salvar.
        oficina.atualizar(eu().into());
        assert!(oficina.mudou());

        let mut salvo = eu();
        salvo.formacoes[0].modulos.remove(0);
        oficina.atualizar(salvo.into());
        assert!(!oficina.mudou());
        assert_eq!(oficina.encaixes_em_uso(), 2);
    }

    #[test]
    fn vaga_ou_rank_que_o_jogador_nao_tem_nao_abre() {
        let mut oficina = oficina();
        for (rank, numero) in [(0, 0), (0, 4), (1, 1), (-1, 1)] {
            assert!(!oficina.abrir(Vaga { rank, numero }), "{rank}/{numero}");
        }
        assert!(!oficina.abrir_rank(1));
        assert_eq!(oficina.vaga(), Vaga { rank: 0, numero: 1 });
    }

    #[test]
    fn toda_recusa_tem_frase_nos_textos() {
        let erros = [
            ErroDeMontagem::NavesDemais {
                limite: 0,
                usadas: 0,
            },
            ErroDeMontagem::NavesFaltando {
                limite: 0,
                usadas: 0,
            },
            ErroDeMontagem::NaveRepetida,
            ErroDeMontagem::QuadranteDaNaveMae,
            ErroDeMontagem::QuadranteRepetido,
            ErroDeMontagem::ModulosDemais {
                limite: 0,
                usadas: 0,
            },
            ErroDeMontagem::EncaixesDemais {
                limite: 0,
                usadas: 0,
            },
            ErroDeMontagem::PecaNaoLiberada,
        ];
        for erro in erros {
            let chave = format!("MONTAGEM_{},", erro.codigo().to_uppercase());
            let frase = TEXTOS.lines().find(|linha| linha.starts_with(&chave));
            let frase = frase.unwrap_or_else(|| panic!("falta {chave}"));
            let com_numeros = frase.contains("{limite}") && frase.contains("{usadas}");
            assert_eq!(com_numeros, erro.numeros().is_some(), "{frase}");
        }
    }

    #[test]
    fn barra_do_nivel_usa_a_faixa_do_servidor() {
        let com = |nivel, xp, xp_do_nivel, xp_do_proximo_nivel| {
            let eu = v1::Eu {
                nivel,
                xp,
                xp_do_nivel,
                xp_do_proximo_nivel,
                ..eu()
            };
            Jogador::from(eu)
        };
        let meio = com(2, 70, 40, 100);
        assert_eq!(meio.fracao_do_nivel(), Some(0.5));
        assert_eq!(meio.texto_do_nivel(&texto), "Bronze, nível 2");
        assert_eq!(
            meio.texto_do_que_falta(&texto),
            "Faltam 30 de experiência para o nível 3."
        );
        let ultimo = com(9, 2000, 1400, 0);
        assert_eq!(ultimo.fracao_do_nivel(), Some(1.0));
        assert_eq!(ultimo.texto_do_que_falta(&texto), texto("NIVEL_MAXIMO"));
        // O servidor mínimo não informa nada disso.
        let sem = com(0, 0, 0, 0);
        assert_eq!(sem.fracao_do_nivel(), None);
        assert!(sem.texto_do_nivel(&texto).is_empty() && sem.texto_do_que_falta(&texto).is_empty());
    }

    #[test]
    fn a_frota_em_uso_e_a_ativa_do_rank_mais_alto() {
        let naves = |jogador: &Jogador| {
            let frota = jogador.frota_em_uso();
            frota.map(|frota| {
                let no_cubo = frota.no_cubo().into_iter();
                no_cubo
                    .map(|(peca, lugar)| (peca.to_owned(), lugar))
                    .collect::<Vec<_>>()
            })
        };
        let mut recebido = eu();
        // C1T e I3T: coluna, altura e, para trás, a linha.
        assert_eq!(
            naves(&recebido.clone().into()),
            Some(vec![
                ("t".to_owned(), [0, 0, 1]),
                ("fc".to_owned(), [-1, 0, 1]),
                ("sa".to_owned(), [1, -1, 1]),
            ])
        );
        recebido.formacoes[0].ativa = false;
        assert_eq!(naves(&recebido.into()), None);
    }

    #[test]
    fn primeira_luta_e_so_a_da_conta_sem_experiencia() {
        let com = |nivel, xp| {
            let eu = v1::Eu { nivel, xp, ..eu() };
            Jogador::from(eu).primeira_luta
        };
        assert!(com(1, 0));
        assert!(!com(1, 10) && !com(2, 40));
        // O servidor mínimo não informa o nível, e não tem lição.
        assert!(!com(0, 0));
    }
}
