//! Limites contra excesso de pedidos e de contas, da parte 18 da especificação.
//!
//! Quase todos ficam na memória: há um servidor só, e assim o endereço do jogador nunca vai
//! para o banco. Reiniciar o servidor zera a contagem.

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use uuid::Uuid;

use crate::conta::HashDoToken;
use crate::vinculo::VALIDADE_EM_SEGUNDOS;

const PEDIDOS_POR_MINUTO: usize = 60;
const FALHAS_PARA_AVISAR: u32 = 30;
const CONTAS_POR_DIA: u32 = 5;
/// Códigos errados por endereço, no tempo que um código vale.
const TENTATIVAS_DE_CODIGO: usize = 5;
const JANELA_DAS_TENTATIVAS: Duration = Duration::from_secs(VALIDADE_EM_SEGUNDOS as u64);
/// De quem não provou ter conta: token desconhecido e conta nova.
const ANONIMOS_POR_MINUTO: u32 = 120;
/// Tetos de memória contra quem tem muitos endereços ou contas.
const ENDERECOS_NA_MEMORIA: usize = 50_000;
const TOKENS_NA_MEMORIA: usize = 20_000;

// Estes quatro são contados no banco, por quem os usa. Protegem o disco, e não o
// equilíbrio do jogo: ninguém que joga chega perto.
pub(crate) const CONTAS_POR_DIA_NO_SERVIDOR: i64 = 1000;
/// Por conta, somados treinos, lições e missões.
pub(crate) const LUTAS_SEM_PREMIO_POR_DIA: i32 = 500;
/// Por conta. Mais que as lutas que cabem em um minuto e meio.
pub(crate) const LUTAS_SEM_PREMIO_GUARDADAS: i64 = 100;
/// Aparelhos por conta. Passou, sai o que está parado há mais tempo.
pub(crate) const SESSOES_GUARDADAS: i64 = 20;

const ENTRE_LUTAS: Duration = Duration::from_secs(1);
const MINUTO: Duration = Duration::from_secs(60);

/// Os dados seguem válidos depois de um pânico: cada mudança é uma operação só.
fn travar<T>(dados: &Mutex<T>) -> MutexGuard<'_, T> {
    dados.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Quando cada chave apareceu no último minuto.
struct UltimoMinuto<K> {
    por_chave: HashMap<K, VecDeque<Instant>>,
    limpeza: Option<Instant>,
}

impl<K> Default for UltimoMinuto<K> {
    fn default() -> Self {
        Self {
            por_chave: HashMap::new(),
            limpeza: None,
        }
    }
}

impl<K: Eq + Hash> UltimoMinuto<K> {
    fn da_chave(&mut self, chave: K, agora: Instant) -> &mut VecDeque<Instant> {
        let recente = |quando: &Instant| agora.duration_since(*quando) < MINUTO;

        // Sem isto, quem saiu do jogo ocuparia memória até o servidor reiniciar.
        if !self.limpeza.as_ref().is_some_and(recente) {
            self.por_chave
                .retain(|_, quando| quando.back().is_some_and(recente));
            self.limpeza = Some(agora);
        }

        let da_chave = self.por_chave.entry(chave).or_default();
        while da_chave.front().is_some_and(|quando| !recente(quando)) {
            da_chave.pop_front();
        }
        da_chave
    }
}

/// No máximo 60 pedidos aceitos por conta em qualquer intervalo de um minuto.
#[derive(Default)]
pub struct PorMinuto(Mutex<UltimoMinuto<Uuid>>);

impl PorMinuto {
    /// Pedido recusado não conta.
    pub fn permitir(&self, conta: Uuid, agora: Instant) -> bool {
        let mut pedidos = travar(&self.0);
        let da_conta = pedidos.da_chave(conta, agora);
        if da_conta.len() >= PEDIDOS_POR_MINUTO {
            return false;
        }
        da_conta.push_back(agora);
        true
    }
}

/// Uma luta por segundo por conta. Repetir a mesma chave é livre, para o jogo
/// recuperar logo a resposta que se perdeu.
#[derive(Default)]
pub struct UmaLutaPorSegundo(Mutex<HashMap<Uuid, Segundo>>);

/// O segundo ocupado por uma chave.
struct Segundo {
    desde: Instant,
    chave: Uuid,
    em_andamento: usize,
    /// Algum pedido da chave lutou, ou parou sem dizer que não.
    lutou: bool,
}

impl UmaLutaPorSegundo {
    /// `None` se outra chave ocupa o segundo da conta.
    pub fn ocupar(&self, conta: Uuid, chave: Uuid, agora: Instant) -> Option<Vez<'_>> {
        let mut lutas = travar(&self.0);
        lutas.retain(|_, segundo| agora.duration_since(segundo.desde) < ENTRE_LUTAS);
        let segundo = lutas.entry(conta).or_insert(Segundo {
            desde: agora,
            chave,
            em_andamento: 0,
            lutou: false,
        });
        if segundo.chave != chave {
            return None;
        }
        segundo.em_andamento += 1;
        Some(Vez {
            limite: self,
            conta,
            chave,
            desde: segundo.desde,
            recusada: false,
        })
    }
}

/// Um pedido de luta em andamento.
pub struct Vez<'a> {
    limite: &'a UmaLutaPorSegundo,
    conta: Uuid,
    chave: Uuid,
    desde: Instant,
    recusada: bool,
}

impl Vez<'_> {
    /// O pedido não lutou. O segundo só fica livre se nenhum outro pedido da
    /// mesma chave lutou nem está em andamento: senão, um pedido inválido com a
    /// chave de uma luta que valeu abriria vaga para outra.
    pub fn recusar(mut self) {
        self.recusada = true;
    }
}

impl Drop for Vez<'_> {
    fn drop(&mut self) {
        let mut lutas = travar(&self.limite.0);
        // O segundo pode ter passado, e a conta, começado outro.
        let Some(segundo) = lutas
            .get_mut(&self.conta)
            .filter(|segundo| segundo.chave == self.chave && segundo.desde == self.desde)
        else {
            return;
        };
        segundo.em_andamento = segundo.em_andamento.saturating_sub(1);
        segundo.lutou |= !self.recusada;
        if segundo.em_andamento == 0 && !segundo.lutou {
            lutas.remove(&self.conta);
        }
    }
}

/// Pedidos de quem não provou ter conta, por endereço, a cada minuto. Barra antes
/// de tocar no banco.
#[derive(Default)]
pub struct Anonimos(Mutex<Minuto>);

#[derive(Default)]
struct Minuto {
    desde: Option<Instant>,
    por_endereco: HashMap<IpAddr, Contagem>,
    /// Tokens que já valeram, e de quem são. Redes de celular dividem um endereço: quem já joga não
    /// pode ser barrado por causa de um vizinho.
    conhecidos: HashMap<HashDoToken, Uuid>,
}

#[derive(Default)]
struct Contagem {
    pedidos: u32,
    falhas: u32,
}

impl Minuto {
    fn do_endereco(&mut self, endereco: IpAddr, agora: Instant) -> Option<&mut Contagem> {
        let recente = |desde: Instant| agora.saturating_duration_since(desde) < MINUTO;
        if !self.desde.is_some_and(recente) {
            self.desde = Some(agora);
            // Uma memória nova: a de um ataque não fica ocupada depois dele.
            self.por_endereco = HashMap::new();
        }
        let endereco = agrupar(endereco);
        if self.por_endereco.len() >= ENDERECOS_NA_MEMORIA
            && !self.por_endereco.contains_key(&endereco)
        {
            return None;
        }
        Some(self.por_endereco.entry(endereco).or_default())
    }
}

impl Anonimos {
    /// Conta o pedido antes de atender, para os simultâneos não passarem do limite.
    /// Com a memória cheia, deixa passar: barrar todos seria pior.
    pub fn ocupar(&self, endereco: IpAddr, agora: Instant) -> bool {
        let mut minuto = travar(&self.0);
        let Some(contagem) = minuto.do_endereco(endereco, agora) else {
            return true;
        };
        if contagem.pedidos >= ANONIMOS_POR_MINUTO {
            return false;
        }
        contagem.pedidos += 1;
        true
    }

    /// O pedido não era de um anônimo, ou o servidor é que falhou: não conta.
    pub fn devolver(&self, endereco: IpAddr, agora: Instant) {
        if let Some(contagem) = travar(&self.0).do_endereco(endereco, agora) {
            contagem.pedidos = contagem.pedidos.saturating_sub(1);
        }
    }

    /// Token inválido. Diz se é hora de avisar: a cada 30 do endereço em um minuto.
    pub fn falhou(&self, endereco: IpAddr, agora: Instant) -> bool {
        let mut minuto = travar(&self.0);
        let Some(contagem) = minuto.do_endereco(endereco, agora) else {
            return false;
        };
        contagem.falhas += 1;
        contagem.falhas.is_multiple_of(FALHAS_PARA_AVISAR)
    }

    /// De quem é o token, se ele já valeu. Só escolhe o limite: quem autentica é o banco.
    pub fn dono(&self, token: &HashDoToken) -> Option<Uuid> {
        travar(&self.0).conhecidos.get(token).copied()
    }

    pub fn lembrar(&self, token: HashDoToken, jogador: Uuid) {
        let conhecidos = &mut travar(&self.0).conhecidos;
        if conhecidos.len() >= TOKENS_NA_MEMORIA {
            conhecidos.clear();
        }
        conhecidos.insert(token, jogador);
    }

    /// O token deixou de valer, ou a conta foi suspensa.
    pub fn esquecer(&self, token: &HashDoToken) {
        travar(&self.0).conhecidos.remove(token);
    }
}

/// No máximo 5 códigos errados por endereço em qualquer intervalo de 10 minutos. O
/// código errado não diz de que conta é, e por isso não dá para contar por conta.
#[derive(Default)]
pub struct TentativasDeCodigo(Mutex<HashMap<IpAddr, Vec<Instant>>>);

impl TentativasDeCodigo {
    /// Conta antes de conferir, para as simultâneas não passarem do limite. Com a
    /// memória cheia, deixa passar: barrar todos seria pior.
    pub fn ocupar(&self, endereco: IpAddr, agora: Instant) -> bool {
        let recente =
            |quando: &Instant| agora.saturating_duration_since(*quando) < JANELA_DAS_TENTATIVAS;
        let endereco = agrupar(endereco);
        let mut tentativas = travar(&self.0);
        if tentativas.len() >= ENDERECOS_NA_MEMORIA && !tentativas.contains_key(&endereco) {
            tentativas.retain(|_, quando| quando.iter().any(recente));
            if tentativas.len() >= ENDERECOS_NA_MEMORIA {
                return true;
            }
        }
        let do_endereco = tentativas.entry(endereco).or_default();
        do_endereco.retain(recente);
        if do_endereco.len() >= TENTATIVAS_DE_CODIGO {
            return false;
        }
        do_endereco.push(agora);
        true
    }

    /// O código estava certo, ou o servidor é que falhou. `quando` é o de [`Self::ocupar`].
    pub fn devolver(&self, endereco: IpAddr, quando: Instant) {
        let endereco = agrupar(endereco);
        let mut tentativas = travar(&self.0);
        if let Some(do_endereco) = tentativas.get_mut(&endereco) {
            if let Some(i) = do_endereco.iter().position(|outra| *outra == quando) {
                do_endereco.remove(i);
            }
            if do_endereco.is_empty() {
                tentativas.remove(&endereco);
            }
        }
    }
}

/// No máximo 5 contas novas por endereço, por dia de Brasília.
#[derive(Default)]
pub struct ContasPorDia(Mutex<Contas>);

#[derive(Default)]
struct Contas {
    dia: i32,
    por_endereco: HashMap<IpAddr, u32>,
}

impl ContasPorDia {
    /// Guarda a vaga antes de criar, para pedidos simultâneos não passarem do limite.
    pub fn reservar(&self, endereco: IpAddr, dia: i32) -> Option<Reserva<'_>> {
        let endereco = agrupar(endereco);
        let mut contas = travar(&self.0);
        if dia > contas.dia {
            contas.dia = dia;
            contas.por_endereco.clear();
        }
        let usadas = contas.por_endereco.entry(endereco).or_default();
        if *usadas >= CONTAS_POR_DIA {
            return None;
        }
        *usadas += 1;
        Some(Reserva {
            contas: self,
            endereco,
            dia: contas.dia,
            confirmada: false,
        })
    }
}

/// Vaga de conta nova. Volta sozinha se a conta não for criada.
pub struct Reserva<'a> {
    contas: &'a ContasPorDia,
    endereco: IpAddr,
    dia: i32,
    confirmada: bool,
}

impl Reserva<'_> {
    pub fn confirmar(mut self) {
        self.confirmada = true;
    }
}

impl Drop for Reserva<'_> {
    fn drop(&mut self) {
        if self.confirmada {
            return;
        }
        let mut contas = travar(&self.contas.0);
        if contas.dia == self.dia
            && let Some(usadas) = contas.por_endereco.get_mut(&self.endereco)
        {
            *usadas = usadas.saturating_sub(1);
            if *usadas == 0 {
                contas.por_endereco.remove(&self.endereco);
            }
        }
    }
}

/// Em IPv6, uma casa recebe um bloco /64 inteiro: conta o bloco, não o endereço.
fn agrupar(endereco: IpAddr) -> IpAddr {
    match endereco.to_canonical() {
        IpAddr::V6(v6) => Ipv6Addr::from_bits(v6.to_bits() >> 64 << 64).into(),
        v4 => v4,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn pedido_61_no_minuto_e_recusado_ate_o_primeiro_vencer() {
        let limite = PorMinuto::default();
        let conta = Uuid::from_u128(1);
        let inicio = Instant::now();
        for i in 0..60 {
            assert!(limite.permitir(conta, inicio + Duration::from_millis(i * 100)));
        }

        assert!(!limite.permitir(conta, inicio + Duration::from_millis(59_999)));
        assert!(limite.permitir(Uuid::from_u128(2), inicio + Duration::from_millis(59_999)));
        assert!(limite.permitir(conta, inicio + MINUTO));
        assert!(!limite.permitir(conta, inicio + MINUTO));
    }

    #[test]
    fn segunda_luta_no_segundo_e_recusada_mas_repetir_a_chave_nao() {
        let limite = UmaLutaPorSegundo::default();
        let (conta, outra) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let (chave, nova) = (Uuid::from_u128(3), Uuid::from_u128(4));
        let inicio = Instant::now();
        let lutar = |conta, chave, agora| limite.ocupar(conta, chave, agora).is_some();

        assert!(lutar(conta, chave, inicio));
        assert!(lutar(conta, chave, inicio));
        assert!(!lutar(conta, nova, inicio + Duration::from_millis(999)));
        assert!(lutar(outra, nova, inicio));
        assert!(lutar(conta, nova, inicio + ENTRE_LUTAS));
    }

    #[test]
    fn recusa_so_libera_o_segundo_se_ninguem_com_a_chave_lutou_nem_esta_lutando() {
        let conta = Uuid::from_u128(1);
        let (chave, nova) = (Uuid::from_u128(3), Uuid::from_u128(4));
        let agora = Instant::now();
        // Dois pedidos simultâneos com a mesma chave: o segundo é recusado, e o
        // primeiro luta, é recusado ou é interrompido, antes ou depois.
        for (primeiro_recusado, primeiro_acaba_antes, livre) in [
            (true, true, true),
            (true, false, true),
            (false, true, false),
            (false, false, false),
        ] {
            let limite = UmaLutaPorSegundo::default();
            let primeiro = limite.ocupar(conta, chave, agora).unwrap();
            let segundo = limite.ocupar(conta, chave, agora).unwrap();
            let acabar = |vez: Vez<'_>, recusado| if recusado { vez.recusar() } else { drop(vez) };

            if primeiro_acaba_antes {
                acabar(primeiro, primeiro_recusado);
                assert!(limite.ocupar(conta, nova, agora).is_none());
                acabar(segundo, true);
            } else {
                acabar(segundo, true);
                assert!(limite.ocupar(conta, nova, agora).is_none());
                acabar(primeiro, primeiro_recusado);
            }

            assert_eq!(limite.ocupar(conta, nova, agora).is_some(), livre);
        }
    }

    #[test]
    fn recusa_atrasada_nao_mexe_no_segundo_seguinte() {
        let limite = UmaLutaPorSegundo::default();
        let conta = Uuid::from_u128(1);
        let (chave, nova) = (Uuid::from_u128(3), Uuid::from_u128(4));
        let inicio = Instant::now();
        let depois = inicio + ENTRE_LUTAS;
        let atrasada = limite.ocupar(conta, chave, inicio).unwrap();
        let atual = limite.ocupar(conta, chave, depois).unwrap();

        atrasada.recusar();

        assert!(limite.ocupar(conta, nova, depois).is_none());
        atual.recusar();
        assert!(limite.ocupar(conta, nova, depois).is_some());
    }

    #[test]
    fn conta_parada_sai_da_memoria() {
        let limite = PorMinuto::default();
        let inicio = Instant::now();
        limite.permitir(Uuid::from_u128(1), inicio);

        limite.permitir(Uuid::from_u128(2), inicio + MINUTO);

        assert_eq!(travar(&limite.0).por_chave.len(), 1);
    }

    #[test]
    fn aviso_sai_na_falha_30_do_endereco_no_mesmo_minuto() {
        let anonimos = Anonimos::default();
        let inicio = Instant::now();
        let (um, outro) = ([192, 0, 2, 1].into(), [192, 0, 2, 2].into());
        for _ in 0..29 {
            assert!(!anonimos.falhou(um, inicio));
        }

        assert!(!anonimos.falhou(outro, inicio));
        assert!(anonimos.falhou(um, inicio));
        assert!(!anonimos.falhou(um, inicio), "um aviso a cada 30 falhas");
    }

    #[test]
    fn falhas_espalhadas_por_mais_de_um_minuto_nao_avisam() {
        let anonimos = Anonimos::default();
        let inicio = Instant::now();
        for i in 0..60 {
            let agora = inicio + Duration::from_secs(i * 3);
            assert!(!anonimos.falhou([192, 0, 2, 1].into(), agora));
        }
    }

    #[test]
    fn anonimo_121_do_endereco_e_barrado_ate_o_minuto_seguinte() {
        let anonimos = Anonimos::default();
        let inicio = Instant::now();
        let (um, outro) = ([192, 0, 2, 1].into(), [192, 0, 2, 2].into());
        for _ in 0..120 {
            assert!(anonimos.ocupar(um, inicio));
        }

        assert!(!anonimos.ocupar(um, inicio));
        assert!(anonimos.ocupar(outro, inicio));
        anonimos.devolver(um, inicio);
        assert!(anonimos.ocupar(um, inicio), "a vaga devolvida vale");
        assert!(!anonimos.ocupar(um, inicio));
        assert!(anonimos.ocupar(um, inicio + MINUTO));
    }

    #[test]
    fn enxurrada_de_enderecos_nao_cresce_a_memoria_sem_fim() {
        let anonimos = Anonimos::default();
        let inicio = Instant::now();
        for i in 0..60_000 {
            assert!(anonimos.ocupar(std::net::Ipv4Addr::from_bits(i).into(), inicio));
        }

        assert_eq!(travar(&anonimos.0).por_endereco.len(), ENDERECOS_NA_MEMORIA);
        anonimos.ocupar([192, 0, 2, 1].into(), inicio + MINUTO);
        assert_eq!(travar(&anonimos.0).por_endereco.len(), 1);
    }

    #[test]
    fn sexto_codigo_errado_do_endereco_espera_o_primeiro_completar_10_minutos() {
        let tentativas = TentativasDeCodigo::default();
        let inicio = Instant::now();
        let (um, outro) = ([192, 0, 2, 1].into(), [192, 0, 2, 2].into());
        let janela = Duration::from_secs(600);
        for i in 0..5 {
            assert!(tentativas.ocupar(um, inicio + Duration::from_secs(i)));
        }

        let quase = inicio + janela - Duration::from_millis(1);
        assert!(!tentativas.ocupar(um, quase));
        assert!(tentativas.ocupar(outro, quase));
        assert!(tentativas.ocupar(um, inicio + janela));
        assert!(!tentativas.ocupar(um, inicio + janela));
    }

    #[test]
    fn codigo_certo_devolve_a_tentativa_e_nao_ocupa_memoria() {
        let tentativas = TentativasDeCodigo::default();
        let agora = Instant::now();
        let endereco = [192, 0, 2, 1].into();
        for _ in 0..6 {
            assert!(tentativas.ocupar(endereco, agora));
            tentativas.devolver(endereco, agora);
        }

        assert!(travar(&tentativas.0).is_empty());
    }

    fn criar(contas: &ContasPorDia, endereco: &str, dia: i32) -> bool {
        contas
            .reservar(endereco.parse().unwrap(), dia)
            .map(Reserva::confirmar)
            .is_some()
    }

    #[test]
    fn sexta_conta_do_dia_e_recusada_e_o_dia_seguinte_libera() {
        let contas = ContasPorDia::default();
        for _ in 0..5 {
            assert!(criar(&contas, "192.0.2.1", 10));
        }

        assert!(!criar(&contas, "192.0.2.1", 10));
        assert!(criar(&contas, "192.0.2.2", 10));
        assert!(criar(&contas, "192.0.2.1", 11));
    }

    #[test]
    fn reserva_sem_confirmacao_devolve_a_vaga() {
        let contas = ContasPorDia::default();
        for _ in 0..6 {
            assert!(contas.reservar("192.0.2.1".parse().unwrap(), 10).is_some());
        }
        assert!(travar(&contas.0).por_endereco.is_empty());
    }

    #[test]
    fn ipv6_conta_por_bloco_e_ipv4_mapeado_conta_como_ipv4() {
        let contas = ContasPorDia::default();
        for i in 0..5 {
            assert!(criar(&contas, &format!("2001:db8::{i}"), 10));
            assert!(criar(&contas, "::ffff:192.0.2.1", 10));
        }

        assert!(!criar(&contas, "2001:db8::ffff", 10));
        assert!(criar(&contas, "2001:db8:0:1::1", 10));
        assert!(!criar(&contas, "192.0.2.1", 10));
    }
}
