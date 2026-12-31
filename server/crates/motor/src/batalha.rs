//! Laço da batalha: conserto, volta pelo Hangar, alvo, tiro, avanço, dano e fim.
//!
//! Tradução de `sim` da referência, na mesma ordem de operações. Todos decidem
//! com o mesmo mapa, os avanços saem juntos e só depois vem o dano.

use crate::caminho::{Lado, primeiro_passo};
use crate::constantes::{Arma, Constantes, Faccao, FichaNave, Modulo, Movimento, Nave};
use crate::formacao::{Atributos, Codigo, ErroFormacao, Peca, conferir};
use crate::mapa::{COLUNAS, Celula, Mapa, POR_SETOR, QUADRANTES, posicao};

/// Sobra de dano que conta como zero depois do defletor, igual à da referência.
/// É técnica, e não número do jogo: por isso não está em `constantes.json`.
const FOLGA: f64 = 1e-9;

/// Calcula a batalha inteira. As mesmas formações dão sempre o mesmo resultado.
///
/// Os limites de montagem não são conferidos aqui: isso é de quem chama.
pub fn simular(
    k: &Constantes,
    mapa: &Mapa,
    a: &[Peca],
    b: &[Peca],
) -> Result<Resultado, ErroFormacao> {
    let mut batalha = Batalha::nova(k, mapa, a, b)?;
    while batalha.passo < k.batalha.duracao {
        if let Some(vencedor) = batalha.avancar_um_passo() {
            return Ok(batalha.encerrar(vencedor, Fim::NaveMaeDestruida));
        }
    }
    let vencedor = batalha.decidir_por_tempo();
    Ok(batalha.encerrar(vencedor, Fim::Tempo))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vencedor {
    A,
    B,
    Empate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fim {
    NaveMaeDestruida,
    Tempo,
}

/// O que saiu de uma peça: tiro de uma arma, ou o pulso da nave-mãe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disparo {
    Arma(Arma),
    Pulso,
}

/// Um acontecimento da luta. `peca` é a posição da peça na luta: as do lado A e
/// depois as do B, na ordem da formação e sem contar os módulos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Evento {
    /// Um passo é 0,1 segundo. Começa em 1.
    pub passo: i32,
    pub peca: usize,
    pub tipo: TipoDeEvento,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TipoDeEvento {
    Avanco {
        celula: Celula,
    },
    Tiro {
        alvo: usize,
        disparo: Disparo,
    },
    /// Vida depois do dano, nunca abaixo de 0.
    Dano {
        vida: f64,
    },
    Conserto {
        vida: f64,
    },
    /// Carga que sobrou no defletor depois de segurar um tiro.
    Defletor {
        carga: f64,
    },
    /// Nave que caiu e ainda volta pelo Hangar.
    Queda,
    Volta {
        vida: f64,
        celula: Celula,
    },
    Destruicao,
}

/// Resultado da luta. As listas de dois valores são do lado A e do lado B.
#[derive(Debug, Clone, PartialEq)]
pub struct Resultado {
    pub vencedor: Vencedor,
    pub fim: Fim,
    /// Último passo calculado.
    pub passos: i32,
    pub eventos: Vec<Evento>,
    pub dano_por_disparo: [DanoPorDisparo; 2],
    /// Dano causado à nave-mãe rival.
    pub dano_na_nave_mae: [f64; 2],
    /// Dano causado às naves rivais.
    pub dano_nas_naves: [f64; 2],
    /// Dano segurado por defletor.
    pub segurado_por_defletor: [f64; 2],
    /// Dano segurado por escudo.
    pub segurado_por_escudo: [f64; 2],
    pub consertado: [f64; 2],
    pub naves_vivas: [usize; 2],
    /// Vida final da nave-mãe, em fração.
    pub vida_da_nave_mae: [f64; 2],
    /// Parte do dano nas naves, dos dois lados, que veio do pulso.
    pub parte_do_pulso: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DanoPorDisparo {
    pub laser: f64,
    pub missil: f64,
    pub bomba: f64,
    pub pulso: f64,
}

impl DanoPorDisparo {
    fn somar(&mut self, disparo: Disparo, dano: f64) {
        let total = match disparo {
            Disparo::Arma(Arma::Laser) => &mut self.laser,
            Disparo::Arma(Arma::Missil) => &mut self.missil,
            Disparo::Arma(Arma::Bomba) => &mut self.bomba,
            Disparo::Pulso => &mut self.pulso,
        };
        *total += dano;
    }
}

/// Nave ou nave-mãe em combate.
#[derive(Debug, Clone)]
struct Unidade {
    lado: Lado,
    /// `None` na nave-mãe.
    nave: Option<Nave>,
    faccao: Option<Faccao>,
    /// Posição nas listas por nível.
    nivel: usize,
    movimento: Movimento,
    intervalo_de_avanco: i32,
    alcance: u8,
    atributos: Atributos,
    /// A principal vem primeiro. O número é o dano antes dos bônus.
    armas: Vec<(Arma, f64)>,
    carga: f64,
    celula: Celula,
    /// Fica negativa entre o dano e o fim do passo.
    vida: f64,
    vida_cheia: f64,
    /// Passos até o próximo tiro de laser, míssil e bomba.
    recargas: [f64; 3],
    recarga_do_pulso: i32,
    espera_do_avanco: i32,
    bonus_de_faccao: f64,
    alvo: Option<usize>,
    /// Passo e vida com que a nave volta pelo Hangar.
    volta: Option<(i32, f64)>,
    fora: bool,
}

impl Unidade {
    fn eh_nave(&self) -> bool {
        self.nave.is_some()
    }

    fn viva(&self) -> bool {
        self.vida > 0.0
    }
}

/// Efeito dos módulos de um lado, já com o módulo repetido.
#[derive(Debug, Clone)]
struct Efeitos {
    reator: f64,
    gerador: f64,
    oficina: f64,
}

/// Quem a peça procura: primeiro as naves, depois a nave-mãe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Procura {
    Naves,
    NaveMae,
}

impl Procura {
    fn aceita(self, u: &Unidade) -> bool {
        u.eh_nave() == (self == Self::Naves)
    }
}

#[derive(Debug, Clone, Copy)]
struct Impacto {
    autor: usize,
    alvo: usize,
    dano: f64,
    disparo: Disparo,
}

struct Batalha<'a> {
    k: &'a Constantes,
    mapa: &'a Mapa,
    passo: i32,
    unidades: Vec<Unidade>,
    /// Posição de cada nave-mãe em `unidades`.
    naves_mae: [usize; 2],
    efeitos: [Efeitos; 2],
    /// Parte da vida com que a próxima nave volta. `None` sem Hangar ou já usado.
    hangar: [Option<f64>; 2],
    ocupacao: [Option<usize>; QUADRANTES],
    eventos: Vec<Evento>,
    dano_por_disparo: [DanoPorDisparo; 2],
    dano_na_nave_mae: [f64; 2],
    dano_nas_naves: [f64; 2],
    dano_do_pulso: [f64; 2],
    dano_total_nas_naves: f64,
    segurado_por_defletor: [f64; 2],
    segurado_por_escudo: [f64; 2],
    consertado: [f64; 2],
}

impl<'a> Batalha<'a> {
    fn nova(
        k: &'a Constantes,
        mapa: &'a Mapa,
        a: &[Peca],
        b: &[Peca],
    ) -> Result<Self, ErroFormacao> {
        conferir(Lado::A, a)?;
        conferir(Lado::B, b)?;
        let c = &k.batalha;
        let mut unidades = Vec::new();
        for (lado, pecas) in [(Lado::A, a), (Lado::B, b)] {
            for peca in pecas {
                match peca.codigo {
                    Codigo::Nave(nave) => unidades.push(nova_nave(k, lado, peca, nave, pecas)),
                    Codigo::NaveMae => unidades.push(nova_nave_mae(k, lado, peca, pecas)),
                    Codigo::Modulo(_) => {}
                }
            }
        }
        let nave_mae = |lado: Lado| {
            unidades
                .iter()
                .position(|u| u.lado == lado && !u.eh_nave())
                .ok_or(ErroFormacao::SemNaveMae { lado })
        };
        let naves_mae = [nave_mae(Lado::A)?, nave_mae(Lado::B)?];
        let mut ocupacao = [None; QUADRANTES];
        for (i, u) in unidades.iter().enumerate() {
            ocupacao[u.celula] = Some(i);
        }
        let efeitos = [a, b].map(|pecas| Efeitos {
            reator: valor_dos_modulos(k, pecas, Modulo::Reator, &c.reator),
            gerador: valor_dos_modulos(k, pecas, Modulo::Gerador, &c.gerador),
            oficina: valor_dos_modulos(k, pecas, Modulo::Oficina, &c.oficina),
        });
        // Conta o primeiro Hangar da lista, e não o de maior nível.
        let hangar = [a, b].map(|pecas| {
            niveis_do_modulo(pecas, Modulo::Hangar)
                .next()
                .map(|nivel| c.hangar[nivel])
        });
        Ok(Self {
            k,
            mapa,
            passo: 0,
            unidades,
            naves_mae,
            efeitos,
            hangar,
            ocupacao,
            eventos: Vec::new(),
            dano_por_disparo: Default::default(),
            dano_na_nave_mae: [0.0; 2],
            dano_nas_naves: [0.0; 2],
            dano_do_pulso: [0.0; 2],
            dano_total_nas_naves: 0.0,
            segurado_por_defletor: [0.0; 2],
            segurado_por_escudo: [0.0; 2],
            consertado: [0.0; 2],
        })
    }

    /// Calcula um passo. Devolve o vencedor quando uma nave-mãe cai.
    fn avancar_um_passo(&mut self) -> Option<Vencedor> {
        self.passo += 1;
        if self.passo % self.k.batalha.intervalo_da_oficina == 0 {
            self.consertar();
        }
        self.voltar_pelo_hangar();
        let (impactos, avancos) = self.decidir();
        self.mover(&avancos);
        for impacto in impactos {
            self.aplicar(impacto);
        }
        self.retirar_destruidas();
        let [a, b] = self.naves_mae.map(|i| !self.unidades[i].viva());
        match (a, b) {
            (true, true) => Some(Vencedor::Empate),
            (false, true) => Some(Vencedor::A),
            (true, false) => Some(Vencedor::B),
            (false, false) => None,
        }
    }

    fn registrar(&mut self, peca: usize, tipo: TipoDeEvento) {
        self.eventos.push(Evento {
            passo: self.passo,
            peca,
            tipo,
        });
    }

    fn distancia(&self, a: usize, b: usize) -> u8 {
        self.mapa
            .distancia(self.unidades[a].celula, self.unidades[b].celula)
    }

    /// Efeito de um módulo sobre a peça. Vale para a nave-mãe e para as naves
    /// perto dela, enquanto estiverem ali.
    fn efeito(&self, i: usize, qual: impl Fn(&Efeitos) -> f64) -> f64 {
        let u = &self.unidades[i];
        let lado = u.lado.indice();
        if u.eh_nave()
            && self.distancia(i, self.naves_mae[lado]) > self.k.batalha.alcance_dos_modulos
        {
            return 0.0;
        }
        qual(&self.efeitos[lado])
    }

    fn consertar(&mut self) {
        for i in 0..self.unidades.len() {
            let u = &self.unidades[i];
            if !u.viva() || u.vida >= u.vida_cheia {
                continue;
            }
            let conserto = self.efeito(i, |e| e.oficina);
            if conserto == 0.0 {
                continue;
            }
            let u = &mut self.unidades[i];
            let antes = u.vida;
            u.vida = u.vida_cheia.min(u.vida + conserto);
            let (vida, lado) = (u.vida, u.lado.indice());
            self.consertado[lado] += vida - antes;
            self.registrar(i, TipoDeEvento::Conserto { vida });
        }
    }

    /// A nave sai no quadrante livre mais próximo da nave-mãe, de preferência na
    /// frente dela.
    fn voltar_pelo_hangar(&mut self) {
        for i in 0..self.unidades.len() {
            let Some((passo, vida)) = self.unidades[i].volta else {
                continue;
            };
            if self.passo < passo {
                continue;
            }
            let lado = self.unidades[i].lado;
            let mae = self.unidades[self.naves_mae[lado.indice()]].celula;
            let ate_a_frente = |c: Celula| {
                let linha = posicao(c)[1];
                match lado {
                    Lado::A => linha,
                    Lado::B => QUADRANTES - linha,
                }
            };
            let livre = (0..QUADRANTES)
                .filter(|&c| self.ocupacao[c].is_none())
                .min_by_key(|&c| (self.mapa.distancia(c, mae), ate_a_frente(c), c));
            // Só faltaria quadrante com o mapa cheio: a nave espera o próximo passo.
            let Some(celula) = livre else {
                continue;
            };
            self.ocupacao[celula] = Some(i);
            let u = &mut self.unidades[i];
            u.celula = celula;
            u.vida = vida;
            u.fora = false;
            u.volta = None;
            u.alvo = None;
            u.espera_do_avanco = u.intervalo_de_avanco >> 1;
            self.registrar(i, TipoDeEvento::Volta { vida, celula });
        }
    }

    /// Escolhe alvo, tiro ou avanço de cada peça, sem mover nem ferir ninguém.
    fn decidir(&mut self) -> (Vec<Impacto>, Vec<(usize, Celula)>) {
        let (mut impactos, mut avancos) = (Vec::new(), Vec::new());
        let total = self.unidades.len();
        for n in 0..total {
            // A ordem de leitura inverte a cada 2 passos.
            let i = if (self.passo >> 1) % 2 == 0 {
                n
            } else {
                total - 1 - n
            };
            if !self.unidades[i].viva() {
                continue;
            }
            if !self.unidades[i].eh_nave() {
                self.pulsar(i, &mut impactos);
            }
            let u = &mut self.unidades[i];
            for recarga in &mut u.recargas {
                *recarga -= 1.0;
            }
            u.espera_do_avanco -= 1;
            let (lado, alvo_atual, pode_avancar) = (u.lado, u.alvo, u.espera_do_avanco <= 0);

            let ha_naves = self
                .unidades
                .iter()
                .any(|v| v.eh_nave() && v.lado != lado && v.viva());
            let procura = if ha_naves {
                Procura::Naves
            } else {
                Procura::NaveMae
            };
            let alvo = alvo_atual
                .filter(|&g| {
                    let v = &self.unidades[g];
                    ha_naves
                        && v.viva()
                        && v.eh_nave()
                        && self.distancia(i, g) <= self.unidades[i].alcance
                })
                .or_else(|| self.mais_perto(i, procura));
            match alvo {
                Some(alvo) => {
                    self.unidades[i].alvo = Some(alvo);
                    self.atirar(i, alvo, &mut impactos);
                }
                None if pode_avancar => {
                    avancos.extend(self.proximo_quadrante(i, procura).map(|c| (i, c)));
                }
                None => {}
            }
        }
        (impactos, avancos)
    }

    /// Pulso da nave-mãe, que só atinge naves.
    fn pulsar(&mut self, i: usize, impactos: &mut Vec<Impacto>) {
        let mae = &self.k.batalha.nave_mae;
        self.unidades[i].recarga_do_pulso -= 1;
        if self.unidades[i].recarga_do_pulso > 0 {
            return;
        }
        let Some(alvo) = self.mais_perto(i, Procura::Naves) else {
            return;
        };
        self.unidades[i].recarga_do_pulso = mae.intervalo_do_pulso;
        let dano = mae.dano_do_pulso[self.unidades[i].nivel] * (1.0 + self.efeito(i, |e| e.reator));
        let disparo = Disparo::Pulso;
        impactos.push(Impacto {
            autor: i,
            alvo,
            dano,
            disparo,
        });
        self.registrar(i, TipoDeEvento::Tiro { alvo, disparo });
    }

    fn atirar(&mut self, i: usize, alvo: usize, impactos: &mut Vec<Impacto>) {
        let c = &self.k.batalha;
        for n in 0..self.unidades[i].armas.len() {
            let u = &mut self.unidades[i];
            let (arma, forca) = u.armas[n];
            let recarga = &mut u.recargas[arma as usize];
            if *recarga > 0.0 {
                continue;
            }
            // Guarda a fração do intervalo, para o bônus da Névoa valer por inteiro.
            let sobra = if *recarga <= -1.0 { 0.0 } else { *recarga };
            let ritmo = if u.faccao == Some(Faccao::Nevoa) {
                1.0 - u.bonus_de_faccao
            } else {
                1.0
            };
            *recarga = sobra + c.intervalo.da(arma) * ritmo;
            let ataque = if u.faccao == Some(Faccao::Solar) {
                1.0 + u.bonus_de_faccao
            } else {
                1.0
            };
            let dano = forca * ataque * (1.0 + self.efeito(i, |e| e.reator));
            let disparo = Disparo::Arma(arma);
            impactos.push(Impacto {
                autor: i,
                alvo,
                dano,
                disparo,
            });
            self.registrar(i, TipoDeEvento::Tiro { alvo, disparo });
            if arma == Arma::Bomba {
                let lado = self.unidades[alvo].lado;
                for (vizinho, v) in self.unidades.iter().enumerate() {
                    if vizinho != alvo
                        && v.lado == lado
                        && v.viva()
                        && self.distancia(vizinho, alvo) == 1
                    {
                        impactos.push(Impacto {
                            autor: i,
                            alvo: vizinho,
                            dano: dano * c.bomba_nos_vizinhos,
                            disparo,
                        });
                    }
                }
            }
        }
    }

    /// Rival mais perto dentro do alcance. No empate, o de menos vida e, se
    /// ainda empatar, o primeiro da lista.
    fn mais_perto(&self, i: usize, procura: Procura) -> Option<usize> {
        let u = &self.unidades[i];
        let mut melhor: Option<(usize, u8, f64)> = None;
        for (j, v) in self.unidades.iter().enumerate() {
            if v.lado == u.lado || !v.viva() || !procura.aceita(v) {
                continue;
            }
            let d = self.distancia(i, j);
            if d <= u.alcance
                && melhor.is_none_or(|(_, menor, vida)| d < menor || (d == menor && v.vida < vida))
            {
                melhor = Some((j, d, v.vida));
            }
        }
        melhor.map(|(j, _, _)| j)
    }

    /// Primeiro avanço até um quadrante de onde a peça alcança um rival. Sem
    /// caminho com o movimento dela, tenta o Passo.
    fn proximo_quadrante(&self, i: usize, procura: Procura) -> Option<Celula> {
        let u = &self.unidades[i];
        let rivais: Vec<Celula> = self
            .unidades
            .iter()
            .filter(|v| v.lado != u.lado && v.viva() && procura.aceita(v))
            .map(|v| v.celula)
            .collect();
        let alvos = std::array::from_fn(|c| {
            rivais
                .iter()
                .any(|&r| self.mapa.distancia(c, r) <= u.alcance)
        });
        let livre = |c: Celula| self.ocupacao[c].is_none();
        let com = |movimento| {
            primeiro_passo(
                self.k, self.mapa, u.celula, movimento, u.lado, &livre, &alvos,
            )
        };
        com(u.movimento).or_else(|| com(Movimento::Passo))
    }

    /// Dois rivais querem o mesmo quadrante: passa o de avanço mais rápido,
    /// depois o de mais vida e, no empate, os lados se alternam a cada passo.
    fn mover(&mut self, avancos: &[(usize, Celula)]) {
        let mut aceitos = Vec::new();
        for &(i, destino) in avancos {
            let u = &self.unidades[i];
            let perde = avancos
                .iter()
                .map(|&(j, d)| (&self.unidades[j], d))
                .find(|(v, d)| *d == destino && v.lado != u.lado)
                .is_some_and(|(v, _)| {
                    v.intervalo_de_avanco < u.intervalo_de_avanco
                        || (v.intervalo_de_avanco == u.intervalo_de_avanco
                            && (v.vida > u.vida
                                || (v.vida == u.vida
                                    && (self.passo & 1 == 1) == (u.lado == Lado::B))))
                });
            if self.ocupacao[destino].is_some() || perde {
                continue;
            }
            aceitos.push((i, destino));
            self.ocupacao[destino] = Some(i);
        }
        for (i, celula) in aceitos {
            self.desocupar(i);
            self.ocupacao[celula] = Some(i);
            let u = &mut self.unidades[i];
            u.celula = celula;
            u.espera_do_avanco = u.intervalo_de_avanco;
            self.registrar(i, TipoDeEvento::Avanco { celula });
        }
    }

    fn desocupar(&mut self, i: usize) {
        let celula = self.unidades[i].celula;
        if self.ocupacao[celula] == Some(i) {
            self.ocupacao[celula] = None;
        }
    }

    /// Os tiros do passo saem juntos: quem já caiu nele ainda causa e recebe dano.
    fn aplicar(&mut self, impacto: Impacto) {
        let Impacto {
            autor,
            alvo,
            dano,
            disparo,
        } = impacto;
        let c = &self.k.batalha;
        let v = &self.unidades[alvo];
        let (do_autor, do_alvo) = (self.unidades[autor].lado.indice(), v.lado.indice());
        // A nave-mãe é invulnerável até perder a última nave, contando a que
        // ainda volta pelo Hangar.
        let protegida = !v.eh_nave()
            && self
                .unidades
                .iter()
                .any(|q| q.eh_nave() && q.lado == v.lado && (q.viva() || q.volta.is_some()));
        if protegida {
            return;
        }
        let escudo = match disparo {
            Disparo::Arma(arma) => v.atributos.escudo(arma),
            Disparo::Pulso => 0.0,
        };
        let blindagem = if v.faccao == Some(Faccao::Ferro) {
            1.0 - v.bonus_de_faccao
        } else {
            1.0
        };
        let mut r = dano
            * (1.0 - c.reducao_por_ponto_de_escudo * escudo)
            * blindagem
            * (1.0 - self.efeito(alvo, |e| e.gerador));
        match (v.nave, disparo) {
            (None, _) => r *= c.dano_exposta,
            (Some(nave), Disparo::Arma(arma)) => {
                let classe = *self.k.classes.da(nave);
                r *= if *self.k.forte.da(arma) == classe {
                    1.0 + c.vantagem
                } else if *self.k.fraca.da(arma) == classe {
                    1.0 - c.vantagem
                } else {
                    1.0
                };
            }
            (Some(_), Disparo::Pulso) => {}
        }
        // O defletor segura laser e míssil, e o míssil gasta mais carga.
        let gasto = match disparo {
            Disparo::Arma(Arma::Laser) => Some(1.0),
            Disparo::Arma(Arma::Missil) => Some(c.gasto_do_missil_no_defletor),
            Disparo::Arma(Arma::Bomba) | Disparo::Pulso => None,
        };
        if let Some(gasto) = gasto
            && let Some(dono) = self.defletor_que_cobre(alvo)
        {
            let q = &mut self.unidades[dono];
            let gasta = q.carga.min(r * gasto);
            q.carga -= gasta;
            let carga = q.carga;
            r -= gasta / gasto;
            self.segurado_por_defletor[do_alvo] += gasta / gasto;
            self.registrar(dono, TipoDeEvento::Defletor { carga });
            if r <= FOLGA {
                return;
            }
        }
        let v = &mut self.unidades[alvo];
        v.vida -= r;
        let (vida, eh_nave) = (v.vida.max(0.0), v.eh_nave());
        self.registrar(alvo, TipoDeEvento::Dano { vida });
        self.dano_por_disparo[do_autor].somar(disparo, r);
        if disparo != Disparo::Pulso {
            self.segurado_por_escudo[do_alvo] += dano * c.reducao_por_ponto_de_escudo * escudo;
        }
        if eh_nave {
            self.dano_nas_naves[do_autor] += r;
            self.dano_total_nas_naves += r;
            if disparo == Disparo::Pulso {
                self.dano_do_pulso[do_autor] += r;
            }
        } else {
            self.dano_na_nave_mae[do_autor] += r;
        }
    }

    /// O defletor da própria peça ou, sem carga nele, o Superdefletor da
    /// nave-mãe, se a nave está perto dela.
    fn defletor_que_cobre(&self, i: usize) -> Option<usize> {
        let u = &self.unidades[i];
        if u.carga > 0.0 {
            return Some(i);
        }
        let mae = self.naves_mae[u.lado.indice()];
        (u.eh_nave()
            && self.unidades[mae].carga > 0.0
            && self.distancia(i, mae) <= self.k.batalha.alcance_dos_modulos)
            .then_some(mae)
    }

    /// Com Hangar, a primeira nave perdida volta depois, sem recarregar o defletor.
    fn retirar_destruidas(&mut self) {
        for i in 0..self.unidades.len() {
            let u = &mut self.unidades[i];
            if u.viva() || u.fora {
                continue;
            }
            u.fora = true;
            let hangar = if u.eh_nave() {
                self.hangar[u.lado.indice()].take()
            } else {
                None
            };
            let tipo = match hangar {
                Some(parte) => {
                    u.volta = Some((
                        self.passo + self.k.batalha.espera_do_hangar,
                        u.vida_cheia * parte,
                    ));
                    u.vida = 0.0;
                    TipoDeEvento::Queda
                }
                None => TipoDeEvento::Destruicao,
            };
            self.registrar(i, tipo);
            self.desocupar(i);
        }
    }

    /// Tempo esgotado: vence quem tirou a maior parte da vida da nave-mãe rival
    /// e, com diferença pequena, quem causou mais dano nas naves.
    fn decidir_por_tempo(&self) -> Vencedor {
        let [perda_a, perda_b] = self.vida_das_naves_mae().map(|vida| 1.0 - vida);
        let d = perda_b - perda_a;
        let [dano_a, dano_b] = self.dano_nas_naves;
        if d.abs() > self.k.batalha.desempate_por_vida {
            if d > 0.0 { Vencedor::A } else { Vencedor::B }
        } else if dano_a == dano_b {
            Vencedor::Empate
        } else if dano_a > dano_b {
            Vencedor::A
        } else {
            Vencedor::B
        }
    }

    fn vida_das_naves_mae(&self) -> [f64; 2] {
        self.naves_mae.map(|i| {
            let u = &self.unidades[i];
            u.vida.max(0.0) / u.vida_cheia
        })
    }

    fn encerrar(self, vencedor: Vencedor, fim: Fim) -> Resultado {
        let naves_vivas = [Lado::A, Lado::B].map(|lado| {
            self.unidades
                .iter()
                .filter(|u| u.eh_nave() && u.lado == lado && u.viva())
                .count()
        });
        let total = if self.dano_total_nas_naves == 0.0 {
            1.0
        } else {
            self.dano_total_nas_naves
        };
        Resultado {
            vencedor,
            fim,
            passos: self.passo,
            vida_da_nave_mae: self.vida_das_naves_mae(),
            naves_vivas,
            parte_do_pulso: (self.dano_do_pulso[0] + self.dano_do_pulso[1]) / total,
            eventos: self.eventos,
            dano_por_disparo: self.dano_por_disparo,
            dano_na_nave_mae: self.dano_na_nave_mae,
            dano_nas_naves: self.dano_nas_naves,
            segurado_por_defletor: self.segurado_por_defletor,
            segurado_por_escudo: self.segurado_por_escudo,
            consertado: self.consertado,
        }
    }
}

fn nova_nave(k: &Constantes, lado: Lado, peca: &Peca, nave: Nave, pecas: &[Peca]) -> Unidade {
    let c = &k.batalha;
    let ficha = k.naves.da(nave);
    let da_faccao = pecas
        .iter()
        .filter(|x| matches!(x.codigo, Codigo::Nave(n) if k.naves.da(n).faccao == ficha.faccao))
        .count();
    let carga = match peca.defletor {
        0 => 0.0,
        nivel => c.defletor[usize::from(nivel) - 1],
    };
    Unidade {
        lado,
        nave: Some(nave),
        faccao: Some(ficha.faccao),
        nivel: usize::from(peca.nivel) - 1,
        movimento: ficha.movimento,
        intervalo_de_avanco: ficha.intervalo_de_avanco,
        alcance: ficha.alcance,
        atributos: peca.atributos.clone(),
        armas: armas_da_nave(k, peca, ficha),
        carga,
        celula: celula_inicial(lado, peca),
        vida: ficha.vida,
        vida_cheia: ficha.vida,
        recargas: Arma::TODAS.map(|arma| *c.recarga_inicial.da(arma)),
        recarga_do_pulso: c.nave_mae.recarga_inicial_do_pulso,
        espera_do_avanco: ficha.intervalo_de_avanco >> 1,
        bonus_de_faccao: c.bonus_de_faccao[da_faccao.min(3)],
        alvo: None,
        volta: None,
        fora: false,
    }
}

/// A escolhida no nível 1 vem primeiro; depois, as de mais pontos.
fn armas_da_nave(k: &Constantes, peca: &Peca, ficha: &FichaNave) -> Vec<(Arma, f64)> {
    let c = &k.batalha;
    let pontos = |arma| peca.atributos.ataque(arma);
    let mut armas: Vec<Arma> = Arma::TODAS
        .into_iter()
        .filter(|&arma| pontos(arma) != 0.0)
        .collect();
    let escolhida = |arma| peca.arma_principal == Some(arma);
    armas.sort_by(|&a, &b| {
        escolhida(b)
            .cmp(&escolhida(a))
            .then(pontos(b).total_cmp(&pontos(a)))
    });
    armas
        .into_iter()
        .enumerate()
        .map(|(i, arma)| {
            let inicial = if i == 0 { c.forca_inicial } else { 0.0 };
            let forca = inicial + c.forca_por_ponto * pontos(arma);
            (arma, c.dano_cheio.da(arma) * ficha.ataque * forca)
        })
        .collect()
}

fn nova_nave_mae(k: &Constantes, lado: Lado, peca: &Peca, pecas: &[Peca]) -> Unidade {
    let c = &k.batalha;
    let nivel = usize::from(peca.nivel) - 1;
    let armas = [
        (Arma::Laser, Modulo::CanhaoLaser),
        (Arma::Missil, Modulo::LancaMisseis),
        (Arma::Bomba, Modulo::LancaBombas),
    ]
    .into_iter()
    .filter(|&(_, modulo)| niveis_do_modulo(pecas, modulo).next().is_some())
    .map(|(arma, modulo)| {
        let forca = valor_dos_modulos(k, pecas, modulo, &c.arma_da_nave_mae);
        (arma, c.dano_cheio.da(arma) * forca)
    })
    .collect();
    Unidade {
        lado,
        nave: None,
        faccao: None,
        nivel,
        movimento: Movimento::Passo,
        intervalo_de_avanco: c.nave_mae.intervalo_de_avanco,
        alcance: c.nave_mae.alcance,
        // A referência também ignora defletor e facção na nave-mãe.
        atributos: peca.atributos.clone(),
        armas,
        carga: valor_dos_modulos(k, pecas, Modulo::Superdefletor, &c.superdefletor),
        celula: celula_inicial(lado, peca),
        vida: c.nave_mae.vida[nivel],
        vida_cheia: c.nave_mae.vida[nivel],
        recargas: Arma::TODAS.map(|arma| *c.recarga_inicial.da(arma)),
        recarga_do_pulso: c.nave_mae.recarga_inicial_do_pulso,
        espera_do_avanco: c.nave_mae.intervalo_de_avanco >> 1,
        bonus_de_faccao: 0.0,
        alvo: None,
        volta: None,
        fora: false,
    }
}

/// Quadrante de partida. O cubo fica nos setores e colunas do meio, com a
/// frente virada para a linha neutra.
pub fn celula_inicial(lado: Lado, peca: &Peca) -> Celula {
    let espaco = usize::from(peca.espaco);
    let (fila, coluna) = (espaco / 3, espaco % 3 + 1);
    let linha = match lado {
        Lado::A => 4 + fila,
        Lado::B => 2 - fila,
    };
    let setor = usize::from(peca.setor.unsigned_abs()) + 1;
    setor * POR_SETOR + linha * COLUNAS + coluna
}

/// Posição nas listas por nível de cada módulo igual, na ordem da formação.
fn niveis_do_modulo(pecas: &[Peca], modulo: Modulo) -> impl Iterator<Item = usize> {
    pecas
        .iter()
        .filter(move |x| x.codigo == Codigo::Modulo(modulo))
        .map(|x| usize::from(x.nivel) - 1)
}

/// O módulo de maior nível vale inteiro, e o segundo, só uma parte.
fn valor_dos_modulos(k: &Constantes, pecas: &[Peca], modulo: Modulo, tabela: &[f64; 3]) -> f64 {
    let mut valores: Vec<f64> = niveis_do_modulo(pecas, modulo).map(|n| tabela[n]).collect();
    valores.sort_by(|a, b| b.total_cmp(a));
    let valor = |i: usize| valores.get(i).copied().unwrap_or(0.0);
    valor(0) + valor(1) * k.batalha.segundo_modulo
}

#[cfg(test)]
mod aceite;
