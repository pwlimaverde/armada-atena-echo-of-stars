//! Limites contra excesso de pedidos e de contas, da parte 18 da especificação.
//!
//! Ficam na memória: há um servidor só, e assim o endereço do jogador nunca vai
//! para o banco. Reiniciar o servidor zera a contagem.

use std::collections::{HashMap, VecDeque};
use std::net::{IpAddr, Ipv6Addr};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use uuid::Uuid;

const PEDIDOS_POR_MINUTO: usize = 60;
const CONTAS_POR_DIA: u32 = 5;
const MINUTO: Duration = Duration::from_secs(60);

/// Os dados seguem válidos depois de um pânico: cada mudança é uma operação só.
fn travar<T>(dados: &Mutex<T>) -> MutexGuard<'_, T> {
    dados.lock().unwrap_or_else(PoisonError::into_inner)
}

/// No máximo 60 pedidos aceitos por conta em qualquer intervalo de um minuto.
#[derive(Default)]
pub struct PorMinuto(Mutex<Pedidos>);

#[derive(Default)]
struct Pedidos {
    por_conta: HashMap<Uuid, VecDeque<Instant>>,
    limpeza: Option<Instant>,
}

impl PorMinuto {
    /// Pedido recusado não conta.
    pub fn permitir(&self, conta: Uuid, agora: Instant) -> bool {
        let recente = |quando: &Instant| agora.duration_since(*quando) < MINUTO;
        let mut pedidos = travar(&self.0);

        // Sem isto, quem saiu do jogo ocuparia memória até o servidor reiniciar.
        if !pedidos.limpeza.as_ref().is_some_and(recente) {
            pedidos
                .por_conta
                .retain(|_, quando| quando.back().is_some_and(recente));
            pedidos.limpeza = Some(agora);
        }

        let da_conta = pedidos.por_conta.entry(conta).or_default();
        while da_conta.front().is_some_and(|quando| !recente(quando)) {
            da_conta.pop_front();
        }
        if da_conta.len() >= PEDIDOS_POR_MINUTO {
            return false;
        }
        da_conta.push_back(agora);
        true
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
    fn conta_parada_sai_da_memoria() {
        let limite = PorMinuto::default();
        let inicio = Instant::now();
        limite.permitir(Uuid::from_u128(1), inicio);

        limite.permitir(Uuid::from_u128(2), inicio + MINUTO);

        assert_eq!(travar(&limite.0).por_conta.len(), 1);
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
