use crate::luta::{Evento, Luta};

const PASSOS_POR_SEGUNDO: f64 = 10.0;

/// Entrega cada evento da luta quando chega a hora dele. Só repassa o que recebeu.
#[derive(Debug, Clone)]
pub struct Leitor {
    luta: Luta,
    /// Em passos.
    relogio: f64,
    proximo: usize,
    velocidade: f64,
    pausado: bool,
}

impl Leitor {
    pub fn novo(luta: Luta) -> Self {
        Self {
            luta,
            relogio: 0.0,
            proximo: 0,
            velocidade: 1.0,
            pausado: false,
        }
    }

    pub fn luta(&self) -> &Luta {
        &self.luta
    }

    /// Anda o tempo real, em segundos, e devolve os eventos que aconteceram nele.
    pub fn avancar(&mut self, segundos: f64) -> &[Evento] {
        if !self.pausado && segundos.is_finite() && segundos > 0.0 {
            self.relogio += segundos * self.velocidade * PASSOS_POR_SEGUNDO;
        }
        self.entregar()
    }

    /// Vai ao fim e devolve tudo o que faltava, mesmo com a luta pausada.
    pub fn pular(&mut self) -> &[Evento] {
        self.relogio = f64::INFINITY;
        self.entregar()
    }

    pub fn pausar(&mut self, pausado: bool) {
        self.pausado = pausado;
    }

    /// Velocidade que não for maior que zero é ignorada: parar é `pausar`.
    pub fn mudar_velocidade(&mut self, velocidade: f64) {
        if velocidade.is_finite() && velocidade > 0.0 {
            self.velocidade = velocidade;
        }
    }

    pub fn velocidade(&self) -> f64 {
        self.velocidade
    }

    /// Tempo da luta já mostrado.
    pub fn segundos(&self) -> f64 {
        self.relogio.min(self.luta.passos.into()) / PASSOS_POR_SEGUNDO
    }

    pub fn terminou(&self) -> bool {
        self.proximo == self.luta.eventos.len() && self.relogio >= self.luta.passos.into()
    }

    fn entregar(&mut self) -> &[Evento] {
        let inicio = self.proximo;
        let agora = self.relogio;
        self.proximo +=
            self.luta.eventos[inicio..].partition_point(|evento| f64::from(evento.passo) <= agora);
        &self.luta.eventos[inicio..self.proximo]
    }
}

#[cfg(test)]
mod testes {
    use contrato::v1::TipoDeEvento::{Dano, Destruicao, Queda};

    use super::*;
    use crate::luta::testes::recebida;

    fn leitor() -> Leitor {
        let luta = recebida(&[
            (0, Dano, 1, 90.0),
            (10, Dano, 1, 50.0),
            (10, Queda, 1, 0.0),
            (20, Destruicao, 3, 0.0),
        ]);
        Leitor::novo(Luta::try_from(luta).unwrap())
    }

    fn passos(eventos: &[Evento]) -> Vec<i32> {
        eventos.iter().map(|evento| evento.passo).collect()
    }

    #[test]
    fn cada_evento_sai_uma_vez_na_hora_dele() {
        let mut leitor = leitor();

        assert_eq!(passos(leitor.avancar(0.0)), [0]);
        assert_eq!(passos(leitor.avancar(0.75)), [0; 0]);
        assert_eq!(passos(leitor.avancar(0.25)), [10, 10]);
        assert!(!leitor.terminou());
        assert_eq!(passos(leitor.avancar(5.0)), [20]);
        assert_eq!(passos(leitor.avancar(5.0)), [0; 0]);
        assert!(leitor.terminou());
        assert_eq!(leitor.segundos(), 2.0);
    }

    #[test]
    fn velocidade_muda_o_tempo_e_pausa_para_ele() {
        let mut leitor = leitor();
        leitor.mudar_velocidade(2.0);
        leitor.mudar_velocidade(0.0);
        leitor.mudar_velocidade(f64::NAN);
        assert_eq!(leitor.velocidade(), 2.0);

        assert_eq!(passos(leitor.avancar(0.5)), [0, 10, 10]);
        leitor.pausar(true);
        assert_eq!(passos(leitor.avancar(60.0)), [0; 0]);
        leitor.pausar(false);
        assert_eq!(passos(leitor.avancar(0.5)), [20]);
    }

    #[test]
    fn pular_entrega_o_que_falta_na_ordem() {
        let mut leitor = leitor();
        leitor.avancar(0.1);
        leitor.pausar(true);

        assert_eq!(passos(leitor.pular()), [10, 10, 20]);
        assert!(leitor.terminou());
        assert_eq!(leitor.segundos(), 2.0);
    }
}
