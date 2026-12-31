//! O serviço do contrato, só com `Lutar` e uma conta de mentira, igual para todos.

use contrato::v1;
use contrato::v1::jogo_server::Jogo;
use tonic::metadata::MetadataValue;
use tonic::{Request, Response, Status};
use uuid::Uuid;

use crate::CASO_PADRAO;

/// Chave que escolhe a luta: os 12 últimos dígitos são o número do caso.
const ESCOLHE_O_CASO: &str = "00000000-0000-4000-8000-";

/// Não protege nada: este servidor só atende a própria máquina.
const TOKEN: &str = "conta-de-mentira-do-servidor-minimo";

pub struct LutaGravada {
    lutas: Vec<v1::Luta>,
}

impl LutaGravada {
    pub fn nova(lutas: Vec<v1::Luta>) -> Self {
        Self { lutas }
    }

    fn luta(&self, chave: &str) -> Result<v1::Luta, Status> {
        let chave = Uuid::parse_str(chave)
            .map_err(|_| recusa("chave_invalida", "O jogo não identificou a luta."))?;
        let caso = match chave.to_string().strip_prefix(ESCOLHE_O_CASO) {
            Some(numero) => numero.parse().ok(),
            None => Some(CASO_PADRAO),
        };
        let gravada = caso
            .and_then(|caso: usize| self.lutas.get(caso))
            .ok_or_else(|| recusa("caso_invalido", "Esta luta gravada não existe."))?;
        Ok(v1::Luta {
            // Como no servidor do jogo: não é a chave, e a mesma chave traz o mesmo id.
            id: Uuid::from_u128(!chave.as_u128()).to_string(),
            ..gravada.clone()
        })
    }
}

/// Como no servidor do jogo: o código curto vai no metadado `erro`.
fn recusa(codigo: &'static str, mensagem: &str) -> Status {
    let mut status = Status::invalid_argument(mensagem);
    status
        .metadata_mut()
        .insert("erro", MetadataValue::from_static(codigo));
    status
}

fn so_no_servidor_do_jogo<T>() -> Result<Response<T>, Status> {
    Err(Status::unimplemented(
        "O servidor mínimo só tem a luta gravada.",
    ))
}

#[tonic::async_trait]
impl Jogo for LutaGravada {
    async fn lutar(&self, pedido: Request<v1::LutarPedido>) -> Result<Response<v1::Luta>, Status> {
        self.luta(&pedido.into_inner().chave).map(Response::new)
    }

    async fn criar_conta(
        &self,
        _: Request<v1::CriarContaPedido>,
    ) -> Result<Response<v1::CriarContaResposta>, Status> {
        Ok(Response::new(v1::CriarContaResposta {
            token: TOKEN.to_owned(),
        }))
    }

    async fn ver_eu(&self, pedido: Request<v1::VerEuPedido>) -> Result<Response<v1::Eu>, Status> {
        let autorizacao = pedido.metadata().get("authorization");
        if autorizacao.is_none_or(|valor| valor != format!("Bearer {TOKEN}").as_str()) {
            let mut status = Status::unauthenticated("Entre de novo na sua conta.");
            status
                .metadata_mut()
                .insert("erro", MetadataValue::from_static("token_invalido"));
            return Err(status);
        }
        Ok(Response::new(v1::Eu {
            apelido: "Luta gravada".to_owned(),
            ..v1::Eu::default()
        }))
    }

    async fn alterar_eu(
        &self,
        _: Request<v1::AlterarEuPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn liberar_modelo(
        &self,
        _: Request<v1::LiberarModeloPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn subir_modelo(
        &self,
        _: Request<v1::SubirModeloPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn trocar_atributos(
        &self,
        _: Request<v1::TrocarAtributosPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn salvar_formacao(
        &self,
        _: Request<v1::SalvarFormacaoPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn ativar_formacao(
        &self,
        _: Request<v1::AtivarFormacaoPedido>,
    ) -> Result<Response<v1::Eu>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn ver_campanha(
        &self,
        _: Request<v1::VerCampanhaPedido>,
    ) -> Result<Response<v1::Campanha>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn lutar_licao(
        &self,
        _: Request<v1::LutarLicaoPedido>,
    ) -> Result<Response<v1::Luta>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn lutar_missao(
        &self,
        _: Request<v1::LutarMissaoPedido>,
    ) -> Result<Response<v1::Luta>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn criar_codigo(
        &self,
        _: Request<v1::CriarCodigoPedido>,
    ) -> Result<Response<v1::CriarCodigoResposta>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn entrar_com_codigo(
        &self,
        _: Request<v1::EntrarComCodigoPedido>,
    ) -> Result<Response<v1::EntrarComCodigoResposta>, Status> {
        so_no_servidor_do_jogo()
    }

    async fn lutar_provas(
        &self,
        _: Request<v1::LutarProvasPedido>,
    ) -> Result<Response<v1::Provas>, Status> {
        so_no_servidor_do_jogo()
    }
}
