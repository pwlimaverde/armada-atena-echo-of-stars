use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use cliente_nucleo::{
    Academia, Campanha, CodigoDeVinculo, Cofre, Conexao, Destino, Erro, ErroDeEvolucao, Escolha,
    Evolucao, ForcaDoTreino, Jogador, Leitor, Luta, LutaPendente, Mudanca, Oficina, Passo,
    PedidoDeLuta, Plataforma, Resultado, Token,
};
use godot::classes::ProjectSettings;
use godot::prelude::*;
use tokio::runtime::{Builder, Runtime};
use uuid::Uuid;

use crate::academia::AcademiaDoJogador;
use crate::campanha::CampanhaDoJogador;
use crate::evolucao::EvolucaoDasPecas;
use crate::leitor::LeitorDaLuta;
use crate::oficina::OficinaDaFrota;

/// Vazio em `project.godot`. Um `override.cfg` ao lado do executável o preenche, para testes.
const ENDERECO: &str = "armada/servidor/endereco";
/// Definidos ao compilar, por secret do GitHub: o repositório é público. Sem o
/// endereço, o app procura o servidor na própria máquina.
const ENDERECO_EMBUTIDO: Option<&str> = option_env!("ARMADA_ENDERECO_DO_SERVIDOR");
const AUTORIDADE_EMBUTIDA: Option<&str> = option_env!("ARMADA_CERTIFICADO_DA_AUTORIDADE");
const CONTA: &str = "user://conta.token";
const CONTA_DE_TESTE: &str = "user://conta_de_teste.token";
const VERSAO: &str = "application/config/version";

enum Resposta {
    /// O pedido só falta quando ele nem chegou a ter uma chave.
    Luta {
        pedido: Option<PedidoDeLuta>,
        luta: Box<Result<Luta, Erro>>,
    },
    Conta(Result<Token, Erro>),
    Codigo(Result<CodigoDeVinculo, Erro>),
    /// A conta que veio de outro aparelho.
    Entrada(Result<Token, Erro>),
    Jogador {
        ordem: u64,
        jogador: Result<Jogador, Erro>,
    },
    Academia {
        ordem: u64,
        academia: Result<Academia, Erro>,
    },
    Campanha {
        ordem: u64,
        campanha: Result<Campanha, Erro>,
    },
    /// As lições e as missões, para achar o próximo passo.
    Base {
        ordem: u64,
        base: Result<(Academia, Campanha), Erro>,
    },
    /// O jogador como ficou depois de salvar ou ativar.
    Formacao {
        ordem: u64,
        jogador: Result<Jogador, Erro>,
    },
    /// O jogador como ficou depois de liberar, subir ou trocar.
    Peca {
        ordem: u64,
        jogador: Result<Jogador, Erro>,
    },
}

/// A ligação do app com o servidor: uma só, no autoload `Servidor`.
///
/// Cada pedido termina em um sinal, sempre na thread principal.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct ClienteDoJogo {
    rede: Option<Rede>,
    tem_conta: bool,
    pendente: LutaPendente,
    /// O que `lutar` pede.
    #[init(val = Escolha::Treino(ForcaDoTreino::Parecido))]
    escolha: Escolha,
    /// A última que o jogador escolheu: treinar de novo a repete.
    #[init(val = ForcaDoTreino::Parecido)]
    forca: ForcaDoTreino,
    /// Com prêmio, hoje. Falta até o servidor dizer.
    lutas_restantes: Option<i32>,
    /// Como veio na última resposta.
    jogador: Option<Jogador>,
    /// Conta que ainda não venceu a lição 1.
    primeira_luta: bool,
    /// Fica entre uma tela e outra, com a lição escolhida.
    academia: Option<Gd<AcademiaDoJogador>>,
    /// Do último pedido da Academia: só vale a resposta dele.
    ordem_da_academia: u64,
    /// Fica entre uma tela e outra, com a missão escolhida.
    campanha: Option<Gd<CampanhaDoJogador>>,
    /// Como `ordem_da_academia`.
    ordem_da_campanha: u64,
    /// O da missão escolhida, se a oficina ainda não o tem: abre quando o jogador chegar.
    rank_a_abrir: Option<i32>,
    /// A da tela de resultado.
    luta_vista: Option<Gd<LeitorDaLuta>>,
    /// Fica entre uma tela e outra, com o que ainda não foi salvo.
    oficina: Option<Gd<OficinaDaFrota>>,
    /// Entre o toque em salvar ou ativar e a resposta, mesmo se a tela mudar.
    guardando: bool,
    evolucao: Option<Gd<EvolucaoDasPecas>>,
    /// Uma mudança de peça por vez: o segundo toque não vira pedido.
    evoluindo: bool,
    /// Do último pedido que traz o jogador, e do último que chegou: resposta atrasada
    /// não desfaz a mais nova.
    ordem: u64,
    ordem_recebida: u64,
    /// De quando a conta atual entrou: o que foi pedido antes era de outra.
    ordem_da_conta: u64,
    /// A rede roda em outra thread, e o Godot só pode ser tocado na principal.
    #[init(val = channel())]
    respostas: (Sender<Resposta>, Receiver<Resposta>),
    base: Base<Node>,
}

struct Rede {
    tokio: Runtime,
    conexao: Conexao,
    cofre: Cofre,
}

impl Rede {
    fn abrir() -> Result<Self, Erro> {
        let tokio = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("rede")
            .enable_all()
            .build()
            .map_err(|erro| Erro::Interno(erro.to_string()))?;
        let destino = Destino::escolher(&configuracao(ENDERECO)?, ENDERECO_EMBUTIDO)?;
        let conexao = {
            let _dentro = tokio.enter();
            Conexao::nova(
                &destino.endereco,
                AUTORIDADE_EMBUTIDA,
                &configuracao(VERSAO)?,
            )?
        };
        let arquivo = if destino.de_teste {
            CONTA_DE_TESTE
        } else {
            CONTA
        };
        let arquivo = ProjectSettings::singleton().globalize_path(arquivo);
        Ok(Self {
            tokio,
            conexao,
            cofre: Cofre::novo(arquivo.to_string()),
        })
    }
}

fn configuracao(nome: &str) -> Result<String, Erro> {
    ProjectSettings::singleton()
        .get_setting_with_override(nome)
        .try_to::<GString>()
        .map(|valor| valor.to_string())
        .map_err(|_| Erro::Configuracao(format!("falta {nome}")))
}

#[godot_api]
impl INode for ClienteDoJogo {
    fn enter_tree(&mut self) {
        match Rede::abrir() {
            Ok(rede) => self.rede = Some(rede),
            Err(erro) => {
                godot_error!("{erro}");
                return;
            }
        }
        if let Err(erro) = self.abrir_conta() {
            // Sai no primeiro quadro, quando a tela já escuta.
            self.responder(Resposta::Jogador {
                ordem: 0,
                jogador: Err(erro),
            });
        }
    }

    fn process(&mut self, _delta: f64) {
        while let Ok(resposta) = self.respostas.1.try_recv() {
            match resposta {
                Resposta::Luta { pedido, luta } => self.receber_luta(pedido, *luta),
                Resposta::Conta(conta) => self.receber_conta(conta),
                Resposta::Codigo(Ok(codigo)) => {
                    let segundos = i64::try_from(codigo.validade.as_secs()).unwrap_or(i64::MAX);
                    let codigo = GString::from(codigo.em_grupos().as_str());
                    self.signals().codigo_criado().emit(&codigo, segundos);
                }
                Resposta::Codigo(Err(erro)) => {
                    let (codigo, mensagem) = explicar("código", &erro);
                    self.signals().codigo_falhou().emit(&codigo, &mensagem);
                }
                Resposta::Entrada(conta) => match conta.and_then(|token| self.entrar(&token)) {
                    Ok(()) => self.signals().conta_trocada().emit(),
                    Err(erro) => {
                        let (codigo, mensagem) = explicar("entrada", &erro);
                        self.signals().entrada_falhou().emit(&codigo, &mensagem);
                    }
                },
                Resposta::Jogador { ordem, .. } if ordem < self.ordem_da_conta => {}
                Resposta::Jogador {
                    ordem,
                    jogador: Ok(jogador),
                } => {
                    let apelido = GString::from(jogador.apelido.as_str());
                    self.guardar_jogador(ordem, jogador);
                    self.signals().jogador_recebido().emit(&apelido);
                }
                Resposta::Jogador {
                    jogador: Err(erro), ..
                } => {
                    let (codigo, mensagem) = explicar("jogador", &erro);
                    self.signals().jogador_falhou().emit(&codigo, &mensagem);
                }
                Resposta::Academia { ordem, academia } => self.receber_academia(ordem, academia),
                Resposta::Campanha { ordem, campanha } => self.receber_campanha(ordem, campanha),
                Resposta::Base { ordem, base } => self.receber_base(ordem, base),
                Resposta::Formacao { ordem, .. } if ordem < self.ordem_da_conta => {}
                Resposta::Formacao {
                    ordem,
                    jogador: Ok(jogador),
                } => {
                    self.guardando = false;
                    self.guardar_jogador(ordem, jogador);
                    self.signals().formacao_guardada().emit();
                }
                Resposta::Formacao {
                    jogador: Err(erro), ..
                } => {
                    self.guardando = false;
                    let (codigo, mensagem) = explicar("formação", &erro);
                    self.signals().formacao_falhou().emit(&codigo, &mensagem);
                }
                Resposta::Peca { ordem, jogador } => {
                    self.evoluindo = false;
                    match jogador {
                        Ok(jogador) => {
                            self.guardar_jogador(ordem, jogador);
                            self.signals().peca_evoluida().emit();
                        }
                        Err(erro) => {
                            let (codigo, mensagem) = explicar("evolução", &erro);
                            self.signals().evolucao_falhou().emit(&codigo, &mensagem);
                        }
                    }
                }
            }
        }
    }

    fn exit_tree(&mut self) {
        if let Some(rede) = self.rede.take() {
            // Espera um pouco: a biblioteca não pode sair da memória com a thread rodando.
            rede.tokio.shutdown_timeout(Duration::from_secs(1));
        }
    }
}

#[godot_api]
impl ClienteDoJogo {
    #[signal]
    pub fn luta_recebida(leitor: Gd<LeitorDaLuta>);

    /// `chave` é a do pedido, ou vazia se ele não chegou a ter uma. `mensagem` é a frase
    /// do servidor. Vazia, o texto é o do app, pelo `codigo`.
    #[signal]
    pub fn luta_falhou(chave: GString, codigo: GString, mensagem: GString);

    #[signal]
    pub fn conta_criada();

    /// `codigo` e `mensagem` são como em `luta_falhou`.
    #[signal]
    pub fn conta_falhou(codigo: GString, mensagem: GString);

    /// O código em grupos de 4, e por quantos segundos ele vale.
    #[signal]
    pub fn codigo_criado(codigo: GString, segundos: i64);

    #[signal]
    pub fn codigo_falhou(codigo: GString, mensagem: GString);

    /// Este aparelho entrou na conta do código, e ela já está guardada.
    #[signal]
    pub fn conta_trocada();

    /// A conta que estava aqui continua a mesma.
    #[signal]
    pub fn entrada_falhou(codigo: GString, mensagem: GString);

    #[signal]
    pub fn jogador_recebido(apelido: GString);

    #[signal]
    pub fn jogador_falhou(codigo: GString, mensagem: GString);

    #[signal]
    pub fn academia_recebida();

    #[signal]
    pub fn academia_falhou(codigo: GString, mensagem: GString);

    #[signal]
    pub fn campanha_recebida();

    #[signal]
    pub fn campanha_falhou(codigo: GString, mensagem: GString);

    /// O próximo passo já pode ser mostrado.
    #[signal]
    pub fn base_recebida();

    #[signal]
    pub fn base_falhou(codigo: GString, mensagem: GString);

    /// O servidor salvou ou ativou, e a oficina já mostra o que ele guardou.
    #[signal]
    pub fn formacao_guardada();

    #[signal]
    pub fn formacao_falhou(codigo: GString, mensagem: GString);

    /// O servidor liberou, subiu ou trocou, e a evolução já mostra o que ele guardou.
    #[signal]
    pub fn peca_evoluida();

    #[signal]
    pub fn evolucao_falhou(codigo: GString, mensagem: GString);

    /// Verdadeiro se este aparelho guarda uma conta. Quem diz se ela vale é o servidor.
    #[func]
    fn tem_conta(&self) -> bool {
        self.tem_conta
    }

    /// Verdadeiro se entrar em outra conta passa por cima de uma guardada aqui, mesmo
    /// que o arquivo dela não abra.
    #[func]
    fn guarda_conta(&self) -> bool {
        self.rede.as_ref().is_some_and(|rede| rede.cofre.ocupado())
    }

    /// Pede o código que leva esta conta a outro aparelho.
    #[func]
    fn criar_codigo(&self) {
        self.pedir(
            |conexao| async move { conexao.criar_codigo().await },
            Resposta::Codigo,
        );
    }

    /// Troca a conta deste aparelho pela do código. A que está aqui só sai se o servidor
    /// aceitar. Se `guarda_conta`, confirme com o jogador antes.
    #[func]
    fn entrar_com_codigo(&self, codigo: GString) {
        let codigo = codigo.to_string();
        let cofre = self.rede.as_ref().map(|rede| rede.cofre.clone());
        self.pedir(
            move |conexao| async move {
                let cofre = cofre.ok_or_else(rede_fechada)?;
                cofre.conferir()?;
                let token = conexao.entrar_com_codigo(&codigo, Plataforma::Dev).await?;
                cofre.guardar(&token)?;
                Ok(token)
            },
            Resposta::Entrada,
        );
    }

    /// Cria a conta e a guarda no aparelho, no lugar da que houver.
    #[func]
    fn criar_conta(&self, apelido: GString) {
        let apelido = apelido.to_string();
        let cofre = self.rede.as_ref().map(|rede| rede.cofre.clone());
        self.pedir(
            move |conexao| async move {
                let cofre = cofre.ok_or_else(rede_fechada)?;
                cofre.conferir()?;
                // Só haverá outra plataforma quando o jogo for para as lojas.
                let token = conexao.criar_conta(&apelido, Plataforma::Dev).await?;
                cofre.guardar(&token)?;
                Ok(token)
            },
            Resposta::Conta,
        );
    }

    /// Pergunta ao servidor de quem é a conta guardada.
    #[func]
    fn ver_jogador(&mut self) {
        let ordem = self.proxima_ordem();
        self.pedir(
            |conexao| async move { conexao.ver_jogador().await },
            move |jogador| Resposta::Jogador { ordem, jogador },
        );
    }

    /// Verdadeiro se a conta ainda não venceu a lição 1, que abre a Arena e o treino.
    #[func]
    fn primeira_luta(&self) -> bool {
        self.primeira_luta
    }

    /// Busca as lições. Só para as telas da Academia: veja `Conexao::ver_academia`.
    #[func]
    fn ver_academia(&mut self) {
        let ordem = self.proxima_ordem();
        self.ordem_da_academia = ordem;
        self.pedir(
            |conexao| async move { conexao.ver_academia().await },
            move |academia| Resposta::Academia { ordem, academia },
        );
    }

    /// Nulo até as lições chegarem.
    #[func]
    fn academia(&self) -> Option<Gd<AcademiaDoJogador>> {
        self.academia.clone()
    }

    /// Busca os capítulos e as missões. Só para as telas da campanha: veja `Conexao::ver_campanha`.
    #[func]
    fn ver_campanha(&mut self) {
        let ordem = self.proxima_ordem();
        self.ordem_da_campanha = ordem;
        self.pedir(
            |conexao| async move { conexao.ver_campanha().await },
            move |campanha| Resposta::Campanha { ordem, campanha },
        );
    }

    /// Nulo até as missões chegarem.
    #[func]
    fn campanha(&self) -> Option<Gd<CampanhaDoJogador>> {
        self.campanha.clone()
    }

    /// Busca as lições e as missões para a Base, sem copiar a frota para o Eco.
    #[func]
    fn ver_base(&mut self) {
        let ordem = self.proxima_ordem();
        self.ordem_da_academia = ordem;
        self.ordem_da_campanha = ordem;
        self.pedir(
            |conexao| async move { conexao.ver_base().await },
            move |base| Resposta::Base { ordem, base },
        );
    }

    fn passo(&self) -> Option<Passo> {
        if self.primeira_luta {
            return Some(Passo::Licao(1));
        }
        // Só o jogador diz se falta a lição 1 e quantas lutas restam.
        self.jogador.as_ref()?;
        let (academia, campanha) = (self.academia.as_ref()?, self.campanha.as_ref()?);
        let arena_aberta =
            self.lutas_restantes.is_none_or(|x| x > 0) || self.pendente.tem(Escolha::Arena);
        Some(Passo::proximo(
            academia.bind().academia(),
            campanha.bind().campanha(),
            arena_aberta,
        ))
    }

    /// Aonde o próximo passo leva: `licao`, `missao`, `arena` ou `treino`. Vazio até o
    /// jogador, as lições e as missões chegarem.
    #[func]
    fn destino_do_passo(&self) -> StringName {
        StringName::from(self.passo().map_or("", Passo::codigo))
    }

    /// Da lição ou da missão do próximo passo, ou zero.
    #[func]
    fn numero_do_passo(&self) -> i32 {
        self.passo().map_or(0, Passo::numero)
    }

    #[func]
    fn frase_do_passo(&self) -> GString {
        let (Some(passo), Some(academia), Some(campanha)) =
            (self.passo(), &self.academia, &self.campanha)
        else {
            return GString::new();
        };
        let (academia, campanha) = (academia.bind(), campanha.bind());
        GString::from(
            &passo.frase(academia.academia(), campanha.campanha(), &|chave| {
                self.texto(chave)
            }),
        )
    }

    fn texto(&self, chave: &str) -> String {
        self.base().tr(&StringName::from(chave)).to_string()
    }

    /// Rank e nível. Vazio se o servidor ainda não disse.
    #[func]
    fn nivel(&self) -> GString {
        let jogador = self.jogador.as_ref();
        let nivel = jogador.map(|x| x.texto_do_nivel(&|chave| self.texto(chave)));
        GString::from(&nivel.unwrap_or_default())
    }

    /// De 0 a 1, ou -1 se o servidor ainda não disse.
    #[func]
    fn fracao_do_nivel(&self) -> f64 {
        let jogador = self.jogador.as_ref();
        jogador.and_then(Jogador::fracao_do_nivel).unwrap_or(-1.0)
    }

    #[func]
    fn falta_para_o_nivel(&self) -> GString {
        let jogador = self.jogador.as_ref();
        let falta = jogador.map(|x| x.texto_do_que_falta(&|chave| self.texto(chave)));
        GString::from(&falta.unwrap_or_default())
    }

    #[func]
    fn moedas(&self) -> i32 {
        self.jogador.as_ref().map_or(0, |jogador| jogador.moedas)
    }

    /// Os códigos da frota em uso no rank mais alto, com a nave-mãe primeiro. Vazio se
    /// nenhuma está em uso.
    #[func]
    fn pecas_da_frota(&self) -> PackedStringArray {
        let frota = self.jogador.as_ref().and_then(Jogador::frota_em_uso);
        let no_cubo = frota.map(|frota| frota.no_cubo()).unwrap_or_default();
        no_cubo
            .iter()
            .map(|(peca, _)| GString::from(*peca))
            .collect()
    }

    /// Na ordem de `pecas_da_frota`, em quadrantes a partir do centro. A frente é -Z.
    #[func]
    fn lugares_da_frota(&self) -> PackedVector3Array {
        let frota = self.jogador.as_ref().and_then(Jogador::frota_em_uso);
        let no_cubo = frota.map(|frota| frota.no_cubo()).unwrap_or_default();
        let lugares = no_cubo
            .iter()
            .map(|(_, [x, y, z])| Vector3::new(f32::from(*x), f32::from(*y), f32::from(*z)));
        lugares.collect()
    }

    /// Nulo até o jogador chegar, ou se o servidor não disser os limites da montagem.
    #[func]
    fn oficina(&self) -> Option<Gd<OficinaDaFrota>> {
        self.oficina.clone()
    }

    /// Salva a vaga aberta na oficina.
    #[func]
    fn salvar_formacao(&mut self) {
        self.guardar_formacao(true, false);
    }

    /// Escolhe a vaga aberta para atacar e defender. Se há mudança, salva antes.
    #[func]
    fn ativar_formacao(&mut self) {
        let mudou = self
            .oficina
            .as_ref()
            .is_some_and(|oficina| oficina.bind().oficina().mudou());
        self.guardar_formacao(mudou, true);
    }

    /// Verdadeiro entre o toque em salvar ou ativar e a resposta do servidor.
    #[func]
    fn guardando(&self) -> bool {
        self.guardando
    }

    fn guardar_formacao(&mut self, salvar: bool, ativar: bool) {
        if self.guardando {
            return;
        }
        let Some(oficina) = self.oficina.clone() else {
            return;
        };
        let (vaga, formacao) = {
            let oficina = oficina.bind();
            let oficina = oficina.oficina();
            (oficina.vaga(), oficina.formacao().clone())
        };
        self.guardando = true;
        let ordem = self.proxima_ordem();
        self.pedir(
            move |conexao| async move {
                if salvar {
                    let salvo = conexao.salvar_formacao(vaga, &formacao).await?;
                    if !ativar {
                        return Ok(salvo);
                    }
                }
                conexao.ativar_formacao(vaga).await
            },
            move |jogador| Resposta::Formacao { ordem, jogador },
        );
    }

    /// Nulo até o jogador chegar, ou se o servidor não disser os custos.
    #[func]
    fn evolucao(&self) -> Option<Gd<EvolucaoDasPecas>> {
        self.evolucao.clone()
    }

    /// Verdadeiro entre o toque e a resposta do servidor.
    #[func]
    fn evoluindo(&self) -> bool {
        self.evoluindo
    }

    /// Libera a peça escolhida ou a sobe um nível. Devolve a frase da recusa, se nem
    /// vale pedir ao servidor.
    #[func]
    fn evoluir_peca(&mut self) -> GString {
        self.mudar_peca(|evolucao| evolucao.compra().map(Some))
    }

    /// Troca o atributo do `lugar`, a partir de 0, na nave escolhida. Devolve como em
    /// `evoluir_peca`.
    #[func]
    fn trocar_atributo(&mut self, lugar: i64, letra: GString) -> GString {
        let letra = letra.to_string();
        self.mudar_peca(|evolucao| evolucao.troca(crate::evolucao::indice(lugar), &letra))
    }

    fn mudar_peca(
        &mut self,
        decidir: impl FnOnce(&Evolucao) -> Result<Option<Mudanca>, ErroDeEvolucao>,
    ) -> GString {
        let Some(evolucao) = self.evolucao.clone() else {
            return GString::new();
        };
        if self.evoluindo {
            return GString::new();
        }
        let evolucao = evolucao.bind();
        match decidir(evolucao.evolucao()) {
            Err(erro) => evolucao.frase(erro),
            Ok(None) => GString::new(),
            Ok(Some(mudanca)) => {
                self.evoluindo = true;
                let ordem = self.proxima_ordem();
                self.pedir(
                    move |conexao| async move { conexao.evoluir(&mudanca).await },
                    move |jogador| Resposta::Peca { ordem, jogador },
                );
                GString::new()
            }
        }
    }

    /// As próximas lutas são da Arena, com prêmio, ou de treino, com a última força escolhida.
    #[func]
    fn escolher_arena(&mut self, arena: bool) {
        self.escolha = if arena {
            Escolha::Arena
        } else {
            Escolha::Treino(self.forca)
        };
    }

    /// As próximas lutas são de treino. `forca` é `facil`, `parecido` ou `dificil`.
    #[func]
    fn escolher_treino(&mut self, forca: GString) {
        self.forca = match forca.to_string().as_str() {
            "facil" => ForcaDoTreino::Facil,
            "parecido" => ForcaDoTreino::Parecido,
            "dificil" => ForcaDoTreino::Dificil,
            outra => {
                godot_error!("o treino não tem a força {outra}");
                return;
            }
        };
        self.escolha = Escolha::Treino(self.forca);
    }

    /// As próximas lutas são do campo de provas, entre duas vagas do mesmo rank. A do
    /// jogador vem primeiro.
    #[func]
    fn escolher_provas(&mut self, rank: i32, vaga: i32, rival: i32) {
        self.escolha = Escolha::Provas { rank, vaga, rival };
    }

    /// No campo de provas, a próxima luta é a mesma, com os lados trocados.
    #[func]
    fn trocar_lados(&mut self) {
        self.escolha = self.escolha.com_lados_trocados();
    }

    /// As próximas lutas são da lição, com esta resposta. Os números são os do contrato.
    #[func]
    fn escolher_licao(&mut self, licao: i32, opcao: i32) {
        self.escolha = Escolha::Licao { licao, opcao };
    }

    /// As próximas lutas são da missão escolhida na campanha, e a oficina abre a frota do rank dela.
    #[func]
    fn escolher_missao(&mut self) {
        let Some(campanha) = &self.campanha else {
            return;
        };
        let (missao, rank) = {
            let campanha = campanha.bind();
            let missao = campanha.campanha().escolhida();
            (missao.numero, missao.rank)
        };
        self.escolha = Escolha::Missao { missao };
        self.rank_a_abrir = Some(rank);
        self.abrir_o_rank();
    }

    /// Lutas com prêmio que restam hoje, ou -1 se o servidor ainda não disse.
    #[func]
    fn lutas_restantes(&self) -> i64 {
        self.lutas_restantes.map_or(-1, i64::from)
    }

    /// Verdadeiro se uma luta da Arena ficou sem resposta: pedir de novo busca a mesma.
    #[func]
    fn tem_luta_da_arena_pendente(&self) -> bool {
        self.pendente.tem(Escolha::Arena)
    }

    /// Guarda a luta para a tela de resultado, que vem depois da batalha.
    #[func]
    fn guardar_luta_vista(&mut self, leitor: Gd<LeitorDaLuta>) {
        self.luta_vista = Some(leitor);
    }

    #[func]
    fn luta_vista(&self) -> Option<Gd<LeitorDaLuta>> {
        self.luta_vista.clone()
    }

    /// Pede uma luta, como foi escolhida: Arena, treino, lição, missão ou campo de provas.
    /// Depois de falha de rede, chamar de novo busca a mesma luta. Devolve a `chave` do pedido.
    #[func]
    fn lutar(&mut self) -> GString {
        let pedido = self.pendente.pedir(self.escolha);
        self.enviar(pedido);
        GString::from(pedido.chave.to_string().as_str())
    }

    /// Busca de novo a luta de treino que já tem esta `chave`.
    #[func]
    fn repetir_luta(&mut self, chave: GString) {
        match Uuid::parse_str(&chave.to_string()) {
            Ok(chave) => self.enviar(PedidoDeLuta {
                chave,
                escolha: Escolha::Treino(ForcaDoTreino::Parecido),
            }),
            Err(erro) => self.responder(Resposta::Luta {
                pedido: None,
                luta: Box::new(Err(Erro::Configuracao(format!("chave: {erro}")))),
            }),
        }
    }

    fn enviar(&self, pedido: PedidoDeLuta) {
        self.pedir(
            move |conexao| async move { conexao.lutar(pedido).await },
            move |luta| Resposta::Luta {
                pedido: Some(pedido),
                luta: Box::new(luta),
            },
        );
    }

    /// Faz o pedido na thread da rede. A resposta sai no próximo quadro, mesmo sem rede aberta.
    fn pedir<T, F>(
        &self,
        chamar: impl FnOnce(Conexao) -> F,
        embrulhar: impl FnOnce(Result<T, Erro>) -> Resposta + Send + 'static,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, Erro>> + Send + 'static,
    {
        let Some(rede) = &self.rede else {
            self.responder(embrulhar(Err(rede_fechada())));
            return;
        };
        let pedido = chamar(rede.conexao.clone());
        let respostas = self.respostas.0.clone();
        rede.tokio.spawn(async move {
            // Em tarefa própria: se ela entrar em pânico, a tela ainda recebe resposta.
            let resultado = tokio::spawn(pedido)
                .await
                .unwrap_or_else(|erro| Err(Erro::Interno(erro.to_string())));
            // Só falha se o nó já saiu, e aí não há quem avisar.
            let _ = respostas.send(embrulhar(resultado));
        });
    }

    /// Sai no próximo quadro, como as respostas da rede.
    fn responder(&self, resposta: Resposta) {
        let _ = self.respostas.0.send(resposta);
    }

    fn abrir_conta(&mut self) -> Result<(), Erro> {
        let Some(rede) = &self.rede else {
            return Ok(());
        };
        match rede.cofre.ler()? {
            Some(token) => self.entrar(&token),
            None => Ok(()),
        }
    }

    /// Os próximos pedidos são em nome do dono deste token.
    fn entrar(&mut self, token: &Token) -> Result<(), Erro> {
        let Some(rede) = &mut self.rede else {
            return Err(rede_fechada());
        };
        rede.conexao = rede.conexao.clone().com_token(token)?;
        self.tem_conta = true;
        // A chave pendente era da conta anterior.
        self.pendente = LutaPendente::default();
        self.oficina = None;
        self.evolucao = None;
        self.lutas_restantes = None;
        self.luta_vista = None;
        self.jogador = None;
        self.guardando = false;
        self.primeira_luta = false;
        self.academia = None;
        self.campanha = None;
        self.rank_a_abrir = None;
        self.ordem_recebida = self.proxima_ordem();
        self.ordem_da_academia = self.ordem_recebida;
        self.ordem_da_campanha = self.ordem_recebida;
        self.ordem_da_conta = self.ordem_recebida;
        Ok(())
    }

    fn proxima_ordem(&mut self) -> u64 {
        self.ordem += 1;
        self.ordem
    }

    fn guardar_jogador(&mut self, ordem: u64, jogador: Jogador) {
        if ordem < self.ordem_recebida {
            return;
        }
        self.ordem_recebida = ordem;
        self.lutas_restantes = Some(jogador.lutas_restantes);
        self.primeira_luta = jogador.primeira_luta;
        self.jogador = Some(jogador.clone());
        match &mut self.evolucao {
            Some(evolucao) => evolucao.bind_mut().atualizar(jogador.clone()),
            None => {
                self.evolucao = Evolucao::nova(jogador.clone()).map(EvolucaoDasPecas::nova);
            }
        }
        match &mut self.oficina {
            Some(oficina) => oficina.bind_mut().atualizar(jogador),
            None => self.oficina = Oficina::nova(jogador).map(OficinaDaFrota::nova),
        }
        self.abrir_o_rank();
    }

    /// Com o rank já aberto, fica a vaga em que o jogador estava.
    fn abrir_o_rank(&mut self) {
        let (Some(rank), Some(oficina)) = (self.rank_a_abrir, &mut self.oficina) else {
            return;
        };
        let mut oficina = oficina.bind_mut();
        if oficina.rank() == rank || oficina.abrir_rank(rank) {
            self.rank_a_abrir = None;
        }
    }

    fn receber_conta(&mut self, conta: Result<Token, Erro>) {
        match conta.and_then(|token| self.entrar(&token)) {
            Ok(()) => {
                // Conta nova nunca venceu a lição 1, mesmo se `VerEu` falhar a seguir.
                self.primeira_luta = true;
                self.signals().conta_criada().emit();
            }
            Err(erro) => {
                let (codigo, mensagem) = explicar("conta", &erro);
                self.signals().conta_falhou().emit(&codigo, &mensagem);
            }
        }
    }

    fn guardar_academia(&mut self, nova: Academia) {
        match &mut self.academia {
            Some(academia) => academia.bind_mut().atualizar(nova),
            None => self.academia = Some(AcademiaDoJogador::nova(nova)),
        }
    }

    fn guardar_campanha(&mut self, nova: Campanha) {
        match &mut self.campanha {
            Some(campanha) => campanha.bind_mut().atualizar(nova),
            None => self.campanha = Some(CampanhaDoJogador::nova(nova)),
        }
    }

    fn receber_base(&mut self, ordem: u64, base: Result<(Academia, Campanha), Erro>) {
        // Outra tela já pediu de novo uma das duas.
        if ordem != self.ordem_da_academia || ordem != self.ordem_da_campanha {
            return;
        }
        match base {
            Ok((academia, campanha)) => {
                self.guardar_academia(academia);
                self.guardar_campanha(campanha);
                self.signals().base_recebida().emit();
            }
            Err(erro) => {
                let (codigo, mensagem) = explicar("Base", &erro);
                self.signals().base_falhou().emit(&codigo, &mensagem);
            }
        }
    }

    fn receber_academia(&mut self, ordem: u64, academia: Result<Academia, Erro>) {
        if ordem != self.ordem_da_academia {
            return;
        }
        match academia {
            Ok(nova) => {
                self.guardar_academia(nova);
                self.signals().academia_recebida().emit();
            }
            Err(erro) => {
                let (codigo, mensagem) = explicar("Academia", &erro);
                self.signals().academia_falhou().emit(&codigo, &mensagem);
            }
        }
    }

    fn receber_campanha(&mut self, ordem: u64, campanha: Result<Campanha, Erro>) {
        if ordem != self.ordem_da_campanha {
            return;
        }
        match campanha {
            Ok(nova) => {
                self.guardar_campanha(nova);
                self.signals().campanha_recebida().emit();
            }
            Err(erro) => {
                let (codigo, mensagem) = explicar("campanha", &erro);
                self.signals().campanha_falhou().emit(&codigo, &mensagem);
            }
        }
    }

    fn receber_luta(&mut self, pedido: Option<PedidoDeLuta>, luta: Result<Luta, Erro>) {
        if let Some(pedido) = pedido {
            self.pendente.responder(pedido.chave, &luta);
        }
        let chave = pedido.map_or_else(GString::new, |pedido| {
            GString::from(pedido.chave.to_string().as_str())
        });
        let escolha = pedido.map(|pedido| pedido.escolha);
        match luta {
            Ok(luta) => {
                if let Some(restam) = luta.resumo.lutas_restantes {
                    self.lutas_restantes = Some(restam);
                }
                let da_licao = matches!(escolha, Some(Escolha::Licao { .. }));
                if da_licao && luta.resultado == Resultado::Vitoria {
                    self.primeira_luta = false;
                }
                if luta.resumo.pagou() {
                    // Experiência, moedas e, com elas, o nível.
                    self.ver_jogador();
                }
                let leitor = LeitorDaLuta::novo(Leitor::novo(luta), chave, escolha);
                self.signals().luta_recebida().emit(&leitor);
            }
            Err(erro) => {
                let (codigo, mensagem) = explicar("luta", &erro);
                self.signals()
                    .luta_falhou()
                    .emit(&chave, &codigo, &mensagem);
            }
        }
    }
}

fn rede_fechada() -> Erro {
    Erro::Configuracao("a rede não abriu".to_owned())
}

/// Registra a falha e devolve o que a tela usa: o código curto e a frase do servidor.
fn explicar(pedido: &str, erro: &Erro) -> (GString, GString) {
    godot_print!("pedido de {pedido}: {erro}");
    (
        GString::from(erro.codigo()),
        GString::from(erro.mensagem().unwrap_or_default()),
    )
}
