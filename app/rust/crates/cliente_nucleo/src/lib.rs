//! Lógica do cliente, sem Godot: conversa com o servidor e lê a luta recebida.
//!
//! Nada aqui calcula dano, vencedor ou prêmio: isso chega pronto do servidor.

mod academia;
mod campanha;
mod conta;
mod destino;
mod erro;
mod evolucao;
mod frota;
mod leitor;
mod luta;
mod passo;
mod pedido;
mod placas;
mod rede;
mod resumo;
mod vinculo;

pub use academia::{Academia, Licao, Opcao};
pub use campanha::{Campanha, Capitulo, Missao};
pub use conta::{Cofre, Token};
pub use destino::Destino;
pub use erro::Erro;
pub use evolucao::{ErroDeEvolucao, Evolucao, Modelo, Mudanca, PecaDoJogo};
pub use frota::{
    ErroDeMontagem, EstadoDaVaga, Formacao, FormacaoSalva, Jogador, LimitesDoRank, ModuloLiberado,
    NaveMontada, Oficina, Recusa, Vaga,
};
pub use leitor::Leitor;
pub use luta::{
    Acao, Celula, Disparo, Evento, Lado, Luta, LutaInvalida, Peca, Provas, Resultado, Rival,
};
pub use passo::Passo;
pub use pedido::{Escolha, ForcaDoTreino, LutaPendente, PedidoDeLuta};
pub use placas::{Area, Corpo, Placa, arrumar};
pub use rede::{Conexao, Plataforma};
pub use resumo::{MotivoDoRival, NaveDaFrota, Resumo};
pub use vinculo::CodigoDeVinculo;
