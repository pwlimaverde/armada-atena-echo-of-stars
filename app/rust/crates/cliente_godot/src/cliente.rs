use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use cliente_nucleo::{
    Conexao, Erro, Escolha, ForcaDoTreino, Leitor, Luta, LutaPendente, PedidoDeLuta,
};
use godot::classes::ProjectSettings;
use godot::prelude::*;
use tokio::runtime::{Builder, Runtime};
use uuid::Uuid;

use crate::leitor::LeitorDaLuta;

/// Em `project.godot`. Um `override.cfg` ao lado do executável troca o valor.
const ENDERECO: &str = "armada/servidor/endereco";
const VERSAO: &str = "application/config/version";

/// A chave é a do pedido. Só falta quando ele nem chegou a ter uma.
struct Resposta {
    chave: Option<Uuid>,
    luta: Result<Luta, Erro>,
}

/// A ligação do app com o servidor: uma só, no autoload `Servidor`.
///
/// Cada pedido termina em um sinal, sempre na thread principal.
#[derive(GodotClass)]
#[class(init, base = Node)]
pub struct ClienteDoJogo {
    rede: Option<Rede>,
    pendente: LutaPendente,
    /// A rede roda em outra thread, e o Godot só pode ser tocado na principal.
    #[init(val = channel())]
    respostas: (Sender<Resposta>, Receiver<Resposta>),
    base: Base<Node>,
}

struct Rede {
    tokio: Runtime,
    conexao: Conexao,
}

impl Rede {
    fn abrir() -> Result<Self, Erro> {
        let tokio = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("rede")
            .enable_all()
            .build()
            .map_err(|erro| Erro::Interno(erro.to_string()))?;
        let conexao = {
            let _dentro = tokio.enter();
            Conexao::nova(&configuracao(ENDERECO)?, &configuracao(VERSAO)?)?
        };
        Ok(Self { tokio, conexao })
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
            Err(erro) => godot_error!("{erro}"),
        }
    }

    fn process(&mut self, _delta: f64) {
        while let Ok(resposta) = self.respostas.1.try_recv() {
            if let Some(chave) = resposta.chave {
                self.pendente.responder(chave, &resposta.luta);
            }
            let chave = resposta.chave.map_or_else(GString::new, |chave| {
                GString::from(chave.to_string().as_str())
            });
            match resposta.luta {
                Ok(luta) => {
                    let leitor = LeitorDaLuta::novo(Leitor::novo(luta), chave);
                    self.signals().luta_recebida().emit(&leitor);
                }
                Err(erro) => {
                    godot_print!("pedido de luta: {erro}");
                    let codigo = GString::from(erro.codigo());
                    let mensagem = GString::from(erro.mensagem().unwrap_or_default());
                    self.signals()
                        .luta_falhou()
                        .emit(&chave, &codigo, &mensagem);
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

    /// Os próximos pedidos são em nome do dono deste token.
    #[func]
    fn entrar(&mut self, token: GString) {
        let Some(rede) = &mut self.rede else {
            return;
        };
        match rede.conexao.clone().com_token(&token.to_string()) {
            Ok(conexao) => rede.conexao = conexao,
            Err(erro) => godot_error!("{erro}"),
        }
    }

    /// Pede uma luta de treino contra um rival parecido. Depois de falha de rede,
    /// chamar de novo busca a mesma luta. Devolve a `chave` do pedido.
    #[func]
    fn treinar(&mut self) -> GString {
        let pedido = self
            .pendente
            .pedir(Escolha::Treino(ForcaDoTreino::Parecido));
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
            Err(erro) => self.falhar(None, Erro::Configuracao(format!("chave: {erro}"))),
        }
    }

    fn enviar(&mut self, pedido: PedidoDeLuta) {
        let Some(rede) = &self.rede else {
            self.falhar(
                Some(pedido.chave),
                Erro::Configuracao("a rede não abriu".to_owned()),
            );
            return;
        };
        let conexao = rede.conexao.clone();
        let respostas = self.respostas.0.clone();
        rede.tokio.spawn(async move {
            // Em tarefa própria: se ela entrar em pânico, a tela ainda recebe resposta.
            let luta = tokio::spawn(async move { conexao.lutar(pedido).await })
                .await
                .unwrap_or_else(|erro| Err(Erro::Interno(erro.to_string())));
            // Só falha se o nó já saiu, e aí não há quem avisar.
            let _ = respostas.send(Resposta {
                chave: Some(pedido.chave),
                luta,
            });
        });
    }

    /// Sai no próximo quadro, como as respostas da rede.
    fn falhar(&self, chave: Option<Uuid>, erro: Erro) {
        let _ = self.respostas.0.send(Resposta {
            chave,
            luta: Err(erro),
        });
    }
}
