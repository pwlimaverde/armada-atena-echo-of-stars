//! Um registro por pedido, com código de rastreio.
//!
//! Nada do que se grava é texto de quem pede, e a quantidade por minuto tem teto: o
//! registro divide o disco com outros sistemas.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use axum::extract::{Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::Response;
use tracing::Instrument;
use uuid::Uuid;

/// Bem mais que o jogo usa hoje. O que passar é só contado.
const LINHAS_POR_MINUTO: u32 = 300;
const MINUTO: Duration = Duration::from_secs(60);

/// Os métodos do contrato, que um teste confere, e a verificação de saúde.
const CAMINHOS: [&str; 16] = [
    "/armada.v1.Jogo/CriarConta",
    "/armada.v1.Jogo/VerEu",
    "/armada.v1.Jogo/AlterarEu",
    "/armada.v1.Jogo/LiberarModelo",
    "/armada.v1.Jogo/SubirModelo",
    "/armada.v1.Jogo/TrocarAtributos",
    "/armada.v1.Jogo/SalvarFormacao",
    "/armada.v1.Jogo/AtivarFormacao",
    "/armada.v1.Jogo/Lutar",
    "/armada.v1.Jogo/VerCampanha",
    "/armada.v1.Jogo/LutarLicao",
    "/armada.v1.Jogo/LutarMissao",
    "/armada.v1.Jogo/CriarCodigo",
    "/armada.v1.Jogo/EntrarComCodigo",
    "/armada.v1.Jogo/LutarProvas",
    "/saude",
];

fn caminho_conhecido(caminho: &str) -> &'static str {
    let conhecido = CAMINHOS.into_iter().find(|conhecido| *conhecido == caminho);
    conhecido.unwrap_or("desconhecido")
}

fn metodo_conhecido(metodo: &Method) -> &'static str {
    match *metodo {
        Method::GET => "GET",
        Method::POST => "POST",
        _ => "outro",
    }
}

/// Quantas linhas ainda cabem no minuto.
#[derive(Default)]
pub struct Orcamento(Mutex<Gasto>);

#[derive(Default)]
struct Gasto {
    desde: Option<Instant>,
    linhas: u32,
    omitidos: u64,
}

impl Orcamento {
    /// `None` se o pedido fica sem registro. Senão, quantos ficaram desde a última
    /// linha.
    fn gastar(&self, agora: Instant) -> Option<u64> {
        let mut gasto = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let recente = |desde| agora.saturating_duration_since(desde) < MINUTO;
        if !gasto.desde.is_some_and(recente) {
            gasto.desde = Some(agora);
            gasto.linhas = 0;
        }
        if gasto.linhas >= LINHAS_POR_MINUTO {
            gasto.omitidos += 1;
            return None;
        }
        gasto.linhas += 1;
        Some(std::mem::take(&mut gasto.omitidos))
    }
}

/// Só grava método, caminho, resultado e duração. Cabeçalho e corpo ficam fora:
/// levam o token e a formação. O que for registrado durante o pedido sai com o
/// mesmo `rastreio`.
pub async fn registrar(
    State(orcamento): State<Arc<Orcamento>>,
    pedido: Request,
    seguinte: Next,
) -> Response {
    let trecho = tracing::info_span!(
        "pedido",
        rastreio = %Uuid::new_v4(),
        metodo = metodo_conhecido(pedido.method()),
        caminho = caminho_conhecido(pedido.uri().path()),
    );
    async move {
        let inicio = Instant::now();
        let resposta = seguinte.run(pedido).await;
        let Some(omitidos) = orcamento.gastar(Instant::now()) else {
            return resposta;
        };
        if omitidos > 0 {
            tracing::warn!(omitidos, "pedidos demais: estes ficaram sem registro");
        }
        // No gRPC, o HTTP é sempre 200. O erro vem neste cabeçalho.
        let grpc = resposta
            .headers()
            .get("grpc-status")
            .and_then(|valor| valor.to_str().ok());
        tracing::info!(
            http = resposta.status().as_u16(),
            grpc,
            duracao = ?inicio.elapsed(),
            "pedido atendido"
        );
        resposta
    }
    .instrument(trecho)
    .await
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Método novo no contrato entra na lista, senão o registro não diria qual é.
    #[test]
    fn todo_metodo_do_contrato_e_conhecido() {
        let contrato = include_str!("../../contrato/proto/armada/v1/jogo.proto");
        let metodos: Vec<_> = contrato
            .lines()
            .filter_map(|linha| linha.trim().strip_prefix("rpc "))
            .filter_map(|linha| linha.split('(').next())
            .map(|metodo| format!("/armada.v1.Jogo/{metodo}"))
            .collect();

        assert_eq!(metodos, CAMINHOS[..CAMINHOS.len() - 1]);
    }

    #[test]
    fn texto_de_quem_pede_nao_vira_nome() {
        for caminho in ["/", "/armada.v1.Jogo/Lutar/x", "/armada.v1.Jogo/", "/SAUDE"] {
            assert_eq!(caminho_conhecido(caminho), "desconhecido");
        }
        assert_eq!(caminho_conhecido("/saude"), "/saude");
        assert_eq!(
            metodo_conhecido(&Method::from_bytes(b"XXXX").unwrap()),
            "outro"
        );
    }

    #[test]
    fn acima_do_teto_do_minuto_so_conta() {
        let orcamento = Orcamento::default();
        let inicio = Instant::now();
        for _ in 0..LINHAS_POR_MINUTO {
            assert_eq!(orcamento.gastar(inicio), Some(0));
        }

        assert_eq!(orcamento.gastar(inicio), None);
        assert_eq!(orcamento.gastar(inicio), None);

        assert_eq!(orcamento.gastar(inicio + MINUTO), Some(2));
        assert_eq!(orcamento.gastar(inicio + MINUTO), Some(0));
    }
}
