use std::time::Duration;

use contrato::v1::jogo_client::JogoClient;
use tokio::time::{sleep, timeout};
use tonic::codec::CompressionEncoding;
use tonic::metadata::{Ascii, MetadataValue};
use tonic::transport::{Channel, ClientTlsConfig, Endpoint};
use tonic::{Request, Response, Status};

use crate::erro::Erro;
use crate::luta::Luta;
use crate::pedido::PedidoDeLuta;

const PRAZO_DA_CONEXAO: Duration = Duration::from_secs(5);
/// Um pouco mais que o do servidor, que é de 10 s: quem desiste primeiro é ele.
const PRAZO_DO_PEDIDO: Duration = Duration::from_secs(12);
const TENTATIVAS: u32 = 3;
const ESPERA_ENTRE_TENTATIVAS: Duration = Duration::from_millis(500);
/// Vale duas vezes, no intervalo e na espera: a conexão que morreu com o app em
/// segundo plano cai antes do prazo do pedido, e a repetição já abre outra.
const CONFERIR_CONEXAO: Duration = Duration::from_secs(4);

/// O canal do app com o servidor: um só, reaproveitado, que reconecta sozinho.
#[derive(Debug, Clone)]
pub struct Conexao {
    cliente: JogoClient<Channel>,
    versao: MetadataValue<Ascii>,
    prazo: Duration,
}

impl Conexao {
    /// Não espera a rede: a conexão abre no primeiro pedido. Chame dentro do tokio.
    pub fn nova(endereco: &str, versao: &str) -> Result<Self, Erro> {
        let invalida = |motivo: String| Erro::Configuracao(format!("{endereco}: {motivo}"));
        let mut ponto = Endpoint::from_shared(endereco.to_owned())
            .map_err(|erro| invalida(erro.to_string()))?
            .connect_timeout(PRAZO_DA_CONEXAO)
            .http2_keep_alive_interval(CONFERIR_CONEXAO)
            .keep_alive_timeout(CONFERIR_CONEXAO);
        match ponto.uri().scheme_str() {
            Some("http") => {}
            Some("https") => {
                ponto = ponto
                    .tls_config(ClientTlsConfig::new().with_webpki_roots())
                    .map_err(|erro| invalida(erro.to_string()))?;
            }
            _ => return Err(invalida("precisa começar com http:// ou https://".into())),
        }
        let versao = MetadataValue::try_from(versao)
            .map_err(|_| Erro::Configuracao(format!("versão do app: {versao:?}")))?;
        Ok(Self {
            cliente: JogoClient::new(ponto.connect_lazy())
                .accept_compressed(CompressionEncoding::Gzip),
            versao,
            prazo: PRAZO_DO_PEDIDO,
        })
    }

    pub fn com_prazo(self, prazo: Duration) -> Self {
        Self { prazo, ..self }
    }

    /// Repete sozinho quando a rede falha: a `chave` impede pagar duas vezes.
    pub async fn lutar(&self, pedido: PedidoDeLuta) -> Result<Luta, Erro> {
        let resposta = self
            .repetir(|| {
                let mut cliente = self.cliente.clone();
                let pedido = self.montar(pedido.into());
                async move { cliente.lutar(pedido).await }
            })
            .await?;
        Ok(Luta::try_from(resposta)?)
    }

    fn montar<T>(&self, corpo: T) -> Request<T> {
        let mut pedido = Request::new(corpo);
        pedido
            .metadata_mut()
            .insert("x-versao", self.versao.clone());
        pedido
    }

    /// Só para leitura ou pedido com `chave`.
    async fn repetir<T, R>(&self, chamar: impl Fn() -> R) -> Result<T, Erro>
    where
        R: Future<Output = Result<Response<T>, Status>>,
    {
        let mut tentativa = 1;
        loop {
            let erro = match timeout(self.prazo, chamar()).await {
                Ok(Ok(resposta)) => return Ok(resposta.into_inner()),
                Ok(Err(status)) => Erro::from(status),
                Err(_) => Erro::Prazo,
            };
            if tentativa == TENTATIVAS || !erro.vale_repetir() {
                return Err(erro);
            }
            sleep(ESPERA_ENTRE_TENTATIVAS * tentativa).await;
            tentativa += 1;
        }
    }
}
