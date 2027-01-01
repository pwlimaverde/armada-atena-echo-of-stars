//! Academia e campanha: o que está aberto, as lutas, o prêmio da primeira
//! vitória e as estrelas.
//!
//! Aqui não há segredo: a frota inimiga pode sair antes da luta.

use std::time::SystemTime;

use motor::Peca;
use motor::batalha::Vencedor;
use sqlx::PgTransaction;
use sqlx::types::Json;
use uuid::Uuid;

use crate::conteudo::{Conteudo, Missao};
use crate::erro::{Erro, Motivo};
use crate::luta::{self, Luta, Nova, Recursos, Rival, TipoGravado};
use crate::moedas::Saldo;
use crate::progresso::{self, NivelEPontos, Pagamento};
use crate::regras::Premio;
use crate::{formacoes, moedas, time};

/// As frotas das lições têm a nave-mãe do Bronze, e não a do jogador.
const NIVEL_DA_LICAO: i16 = 1;

#[derive(Debug, Clone, Copy)]
pub struct PedidoDeLicao {
    /// Do jogo, uma por luta: repetir devolve a luta guardada.
    pub chave: Uuid,
    pub licao: i32,
    /// A partir de 1, na ordem do conteúdo.
    pub opcao: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct PedidoDeMissao {
    /// Como em [`PedidoDeLicao`].
    pub chave: Uuid,
    pub missao: i32,
}

/// O que o jogador já fez e o que pode fazer agora.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Progresso {
    nivel: u8,
    licoes: Vec<i16>,
    /// Número da missão e a melhor marca de estrelas.
    missoes: Vec<(i16, i16)>,
    /// Cópia da frota do jogador, o inimigo da última missão.
    pub eco: Option<Vec<Peca>>,
}

impl Progresso {
    pub fn fez_a_licao(&self, numero: i16) -> bool {
        self.licoes.contains(&numero)
    }

    /// Zero em missão ainda não vencida.
    pub fn estrelas(&self, numero: i16) -> i16 {
        let missao = self.missoes.iter().find(|(missao, _)| *missao == numero);
        missao.map_or(0, |(_, estrelas)| *estrelas)
    }

    pub fn licao_aberta(&self, numero: i16) -> bool {
        numero == 1 || self.fez_a_licao(numero - 1)
    }

    pub fn missao_aberta(&self, missao: &Missao) -> bool {
        self.nivel >= missao.nivel_minimo && self.venceu_a_anterior(missao)
    }

    fn venceu_a_anterior(&self, missao: &Missao) -> bool {
        missao.numero == 1 || self.estrelas(missao.numero - 1) > 0
    }
}

/// Repetir não muda nada, a não ser na chegada à última missão: aí a frota do
/// jogador é copiada, uma vez só.
pub async fn ver(recursos: Recursos<'_>, jogador: Uuid) -> Result<Progresso, Erro> {
    let mut transacao = recursos.banco.begin().await?;
    let mut progresso = progresso_do(&mut transacao, jogador).await?;
    if progresso.eco.is_none() && chegou_ao_eco(recursos.conteudo, &progresso) {
        // A mesma trava de mudar peça ou formação: a cópia é de um instante só.
        moedas::travar(&mut transacao, jogador).await?;
        let (k, nivel) = (recursos.motor.constantes(), progresso.nivel);
        match formacoes::time_ativo(&mut transacao, k, jogador, nivel).await {
            Ok(time) => progresso.eco = Some(copiar_eco(&mut transacao, jogador, &time).await?),
            // Sem formação completa ainda não há o que copiar.
            Err(Erro::Recusa { .. }) => {}
            Err(falha) => return Err(falha),
        }
    }
    transacao.commit().await?;
    Ok(progresso)
}

/// Para a Academia e a Base: nenhuma das duas é chegar à última missão.
pub async fn ver_sem_copiar(recursos: Recursos<'_>, jogador: Uuid) -> Result<Progresso, Erro> {
    let mut transacao = recursos.banco.begin().await?;
    let progresso = progresso_do(&mut transacao, jogador).await?;
    transacao.commit().await?;
    Ok(progresso)
}

fn chegou_ao_eco(conteudo: &Conteudo, progresso: &Progresso) -> bool {
    let mut missoes = conteudo.missoes.iter();
    missoes.any(|missao| missao.frota.is_none() && progresso.missao_aberta(missao))
}

async fn progresso_do(transacao: &mut PgTransaction<'_>, jogador: Uuid) -> Result<Progresso, Erro> {
    let dados = sqlx::query!(
        r#"SELECT nivel_por_xp(xp) AS "nivel!", eco AS "eco: Json<Vec<Peca>>",
                  ARRAY(SELECT licao FROM licao_feita WHERE jogador_id = $1) AS "licoes!"
           FROM jogador WHERE id = $1"#,
        jogador
    )
    .fetch_one(&mut **transacao)
    .await?;
    let missoes = sqlx::query!(
        "SELECT missao, estrelas FROM missao_feita WHERE jogador_id = $1",
        jogador
    )
    .fetch_all(&mut **transacao)
    .await?;
    Ok(Progresso {
        nivel: u8::try_from(dados.nivel).map_err(|erro| Erro::Interno(erro.to_string()))?,
        licoes: dados.licoes,
        missoes: missoes.iter().map(|x| (x.missao, x.estrelas)).collect(),
        eco: dados.eco.map(|eco| eco.0),
    })
}

/// Grava a cópia só se ainda não houver, e devolve a que vale.
async fn copiar_eco(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    time: &[Peca],
) -> Result<Vec<Peca>, Erro> {
    let eco = sqlx::query_scalar!(
        r#"UPDATE jogador SET eco = COALESCE(eco, $2) WHERE id = $1
           RETURNING eco AS "eco!: Json<Vec<Peca>>""#,
        jogador,
        time::para_json(time)
    )
    .fetch_one(&mut **transacao)
    .await?;
    Ok(eco.0)
}

pub async fn lutar_licao(
    recursos: Recursos<'_>,
    jogador: Uuid,
    pedido: &PedidoDeLicao,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let Recursos {
        regras, conteudo, ..
    } = recursos;
    let malformado =
        |codigo, mensagem: &str| Erro::recusa(Motivo::PedidoMalformado, codigo, mensagem);
    let licao = conteudo
        .licao(pedido.licao)
        .ok_or_else(|| malformado("licao_invalida", "Esta lição não existe."))?;
    let opcao = usize::try_from(pedido.opcao)
        .ok()
        .and_then(|opcao| licao.opcoes.get(opcao.checked_sub(1)?))
        .ok_or_else(|| malformado("opcao_invalida", "Escolha uma das respostas da lição."))?;
    let versao = recursos.motor.versao(recursos.banco).await?;

    let mut transacao = recursos.banco.begin().await?;
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    if let Some(repetida) =
        luta::repetir(&mut transacao, recursos, jogador, pedido.chave, agora).await?
    {
        return Ok(repetida);
    }
    let progresso = progresso_do(&mut transacao, jogador).await?;
    if !progresso.licao_aberta(licao.numero) {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "licao_fechada",
            "Vença a lição anterior para abrir esta.",
        ));
    }
    luta::contar_sem_premio(&mut transacao, jogador, agora).await?;

    let calculo = recursos.motor.simular(&opcao.frota, &licao.rival).await?;
    let primeira = calculo.resultado.vencedor == Vencedor::A
        && sqlx::query!(
            "INSERT INTO licao_feita (jogador_id, licao) VALUES ($1, $2) ON CONFLICT DO NOTHING",
            jogador,
            licao.numero
        )
        .execute(&mut *transacao)
        .await?
        .rows_affected()
            == 1;
    let (apelido, tema) = conteudo
        .rival_da_licao(&regras.rivais_do_conteudo, licao.numero)
        .ok_or_else(|| Erro::Interno("lição sem rival".to_owned()))?;
    let nova = Nova {
        chave: pedido.chave,
        motor: versao,
        tipo: TipoGravado::Licao,
        computador: None,
        etapa: Some(licao.numero),
        rival: Rival {
            apelido,
            nivel: NIVEL_DA_LICAO,
            nivel_medio: time::nivel_medio(&licao.rival),
            tema,
        },
        time_a: opcao.frota.clone(),
        time_b: licao.rival.clone(),
        calculo,
        ganhou: premio_se(primeira, licao.premio()),
    };
    concluir(transacao, recursos, jogador, saldo, nova, agora).await
}

pub async fn lutar_missao(
    recursos: Recursos<'_>,
    jogador: Uuid,
    pedido: &PedidoDeMissao,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let Recursos {
        motor,
        regras,
        conteudo,
        ..
    } = recursos;
    let (missao, capitulo) = conteudo.missao(pedido.missao).ok_or_else(|| {
        Erro::recusa(
            Motivo::PedidoMalformado,
            "missao_invalida",
            "Esta missão não existe.",
        )
    })?;
    let versao = motor.versao(recursos.banco).await?;

    let mut transacao = recursos.banco.begin().await?;
    let saldo = moedas::travar(&mut transacao, jogador).await?;
    if let Some(repetida) =
        luta::repetir(&mut transacao, recursos, jogador, pedido.chave, agora).await?
    {
        return Ok(repetida);
    }
    let progresso = progresso_do(&mut transacao, jogador).await?;
    conferir_missao(&progresso, missao)?;
    luta::contar_sem_premio(&mut transacao, jogador, agora).await?;

    let nivel = formacoes::no_rank(progresso.nivel, capitulo.rank);
    let time_a = formacoes::time_ativo(&mut transacao, motor.constantes(), jogador, nivel).await?;
    let time_b = match &missao.frota {
        Some(frota) => frota.clone(),
        // Quem lutou sem abrir a campanha chega agora.
        None => copiar_eco(&mut transacao, jogador, &time_a).await?,
    };
    let calculo = motor.simular(&time_a, &time_b).await?;
    let estrelas = luta::estrelas(TipoGravado::Missao, &time_a, &calculo.resultado);
    let primeira =
        estrelas > 0 && guardar_estrelas(&mut transacao, jogador, missao.numero, estrelas).await?;
    let (apelido, tema) = conteudo
        .rival_da_missao(&regras.rivais_do_conteudo, missao.numero)
        .ok_or_else(|| Erro::Interno("missão sem rival".to_owned()))?;
    let nova = Nova {
        chave: pedido.chave,
        motor: versao,
        tipo: TipoGravado::Missao,
        computador: None,
        etapa: Some(missao.numero),
        rival: Rival {
            apelido,
            nivel: missao.nivel_minimo.into(),
            nivel_medio: time::nivel_medio(&time_b),
            tema,
        },
        time_a,
        time_b,
        calculo,
        ganhou: premio_se(primeira, capitulo.premio()),
    };
    concluir(transacao, recursos, jogador, saldo, nova, agora).await
}

fn conferir_missao(progresso: &Progresso, missao: &Missao) -> Result<(), Erro> {
    if progresso.nivel < missao.nivel_minimo {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "nivel_insuficiente",
            format!("Esta missão abre no nível {}.", missao.nivel_minimo),
        ));
    }
    if !progresso.venceu_a_anterior(missao) {
        return Err(Erro::recusa(
            Motivo::CondicaoNaoAtendida,
            "missao_fechada",
            "Vença a missão anterior para abrir esta.",
        ));
    }
    Ok(())
}

/// Fica a melhor marca. Diz se é a primeira vitória, a única que paga.
async fn guardar_estrelas(
    transacao: &mut PgTransaction<'_>,
    jogador: Uuid,
    missao: i16,
    estrelas: i16,
) -> Result<bool, sqlx::Error> {
    let inserida = sqlx::query!(
        "INSERT INTO missao_feita (jogador_id, missao, estrelas) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING",
        jogador,
        missao,
        estrelas
    )
    .execute(&mut **transacao)
    .await?;
    if inserida.rows_affected() == 1 {
        return Ok(true);
    }
    sqlx::query!(
        "UPDATE missao_feita SET estrelas = GREATEST(estrelas, $3)
         WHERE jogador_id = $1 AND missao = $2",
        jogador,
        missao,
        estrelas
    )
    .execute(&mut **transacao)
    .await?;
    Ok(false)
}

fn premio_se(primeira: bool, premio: Premio) -> Premio {
    if primeira { premio } else { Premio::default() }
}

/// Grava a luta, paga se houver prêmio e encerra a transação.
async fn concluir(
    mut transacao: PgTransaction<'_>,
    recursos: Recursos<'_>,
    jogador: Uuid,
    saldo: Saldo,
    nova: Nova,
    agora: SystemTime,
) -> Result<Luta, Erro> {
    let regras = recursos.regras;
    let id = luta::gravar(&mut transacao, jogador, &nova, agora).await?;
    if nova.ganhou != Premio::default() {
        // Fora da Arena, a pontuação só muda se o jogador subir de nível.
        let NivelEPontos { pontos, .. } =
            progresso::nivel_e_pontos(&mut transacao, jogador).await?;
        let pagamento = Pagamento {
            premio: nova.ganhou,
            pontos,
            motivo: nova.tipo.como_texto(),
            referencia: nova.etapa.unwrap_or_default().to_string(),
        };
        let (k, pontuacao) = (recursos.motor.constantes(), &regras.arena.pontuacao);
        progresso::premiar(&mut transacao, k, pontuacao, saldo, pagamento).await?;
    }
    let eu = luta::placar(&mut transacao, regras, jogador, agora).await?;
    transacao.commit().await?;
    Ok(nova.concluida(id, eu))
}
