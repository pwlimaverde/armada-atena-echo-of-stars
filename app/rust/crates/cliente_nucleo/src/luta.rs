//! A luta recebida, conferida uma vez para o resto do app não precisar conferir.

use contrato::v1;

use crate::resumo::{MotivoDoRival, NaveDaFrota, Resumo, separar};

const COLUNAS: u32 = 5;
const CELULAS_POR_SETOR: u32 = 35;
const CELULAS: u32 = 175;
pub(crate) const NAVE_MAE: &str = "t";
const SUPERDEFLETOR: &str = "be";

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct LutaInvalida(String);

#[derive(Debug, Clone, PartialEq)]
pub struct Luta {
    /// Do servidor. Não é a `chave` do pedido.
    pub id: String,
    pub rival: Rival,
    /// Na numeração dos eventos: nave-mãe e naves do jogador, depois as do rival.
    pub pecas: Vec<Peca>,
    /// Na ordem em que acontecem.
    pub eventos: Vec<Evento>,
    /// Quanto a luta dura. Um passo é 0,1 segundo.
    pub passos: i32,
    pub resultado: Resultado,
    /// Vale prêmio e conta no limite do dia.
    pub da_arena: bool,
    /// Só no campo de provas.
    pub provas: Option<Provas>,
    /// Na ordem em que o rival a montou, sem a nave-mãe.
    pub frota_do_rival: Vec<NaveDaFrota>,
    /// Códigos. O que ele acoplou duas vezes vem duas vezes.
    pub modulos_do_rival: Vec<String>,
    pub resumo: Resumo,
}

/// O que o campo de provas tem a mais. O servidor não diz as vagas: são as do pedido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Provas {
    /// A formação do lado do jogador.
    pub vaga: i32,
    /// A do outro lado.
    pub rival: i32,
    /// Da luta com os lados trocados: vitória é da formação `rival`.
    pub trocada: Resultado,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rival {
    /// Vazio no campo de provas.
    pub apelido: String,
    pub nivel: i32,
    /// Média das peças dele.
    pub nivel_medio: f64,
    /// Só na Arena e no treino.
    pub motivo: Option<MotivoDoRival>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Peca {
    /// Como no contrato. A nave-mãe é "t".
    pub codigo: String,
    pub lado: Lado,
    pub nivel: i32,
    /// Nível do defletor. 0 é sem defletor. O da nave-mãe vem do módulo Superdefletor.
    pub defletor: i32,
    pub celula: Celula,
    pub vida_cheia: f64,
}

impl Peca {
    pub fn nave_mae(&self) -> bool {
        self.codigo == NAVE_MAE
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lado {
    Jogador,
    Rival,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resultado {
    Vitoria,
    Derrota,
    Empate,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Evento {
    pub passo: i32,
    /// Posição em `Luta::pecas`, sempre válida.
    pub peca: usize,
    pub acao: Acao,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Acao {
    Avanco {
        celula: Celula,
    },
    Tiro {
        alvo: usize,
        disparo: Disparo,
    },
    Dano {
        vida: f64,
    },
    Conserto {
        vida: f64,
    },
    Defletor {
        carga: f64,
    },
    Queda,
    Volta {
        vida: f64,
        celula: Celula,
    },
    Destruicao {
        /// A nave-mãe que perdeu com isso a última nave, e fica exposta.
        expoe: Option<usize>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disparo {
    Laser,
    Missil,
    Bomba,
    Pulso,
}

/// Lugar no espaço da luta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Celula(u32);

impl Celula {
    pub fn nova(numero: u32) -> Option<Self> {
        (numero < CELULAS).then_some(Self(numero))
    }

    /// Quadrantes a partir do centro do espaço: direita, cima e em direção ao jogador.
    pub fn do_centro(self) -> [i32; 3] {
        let coluna = self.0 % COLUNAS;
        let linha = self.0 % CELULAS_POR_SETOR / COLUNAS;
        let setor = self.0 / CELULAS_POR_SETOR;
        [
            coluna.cast_signed() - 2,
            2 - setor.cast_signed(),
            linha.cast_signed() - 3,
        ]
    }

    /// A conta está em `PecaDaLuta`, no contrato.
    fn inicial(lado: Lado, setor: i32, espaco: i32) -> Option<Self> {
        if !(0..3).contains(&setor) || !(0..9).contains(&espaco) {
            return None;
        }
        let linha = match lado {
            Lado::Jogador => 4 + espaco / 3,
            Lado::Rival => 2 - espaco / 3,
        };
        Self::nova(((setor + 1) * 35 + linha * 5 + espaco % 3 + 1).cast_unsigned())
    }
}

impl Resultado {
    fn ler(luta: &v1::Luta) -> Result<Self, LutaInvalida> {
        match luta.resultado() {
            v1::ResultadoDaLuta::Vitoria => Ok(Self::Vitoria),
            v1::ResultadoDaLuta::Derrota => Ok(Self::Derrota),
            v1::ResultadoDaLuta::Empate => Ok(Self::Empate),
            v1::ResultadoDaLuta::NaoInformado => Err(invalida("sem resultado")),
        }
    }
}

impl Luta {
    /// Da luta com os lados trocados, só o resultado: para assistir a ela, o app pede de novo.
    pub(crate) fn das_provas(
        recebidas: v1::Provas,
        vaga: i32,
        rival: i32,
    ) -> Result<Self, LutaInvalida> {
        let sem_luta = || invalida("campo de provas sem as duas lutas");
        let trocada = Resultado::ler(recebidas.trocada.as_ref().ok_or_else(sem_luta)?)?;
        let luta = Self::try_from(recebidas.luta.ok_or_else(sem_luta)?)?;
        Ok(Self {
            provas: Some(Provas {
                vaga,
                rival,
                trocada,
            }),
            ..luta
        })
    }
}

impl TryFrom<v1::Luta> for Luta {
    type Error = LutaInvalida;

    fn try_from(luta: v1::Luta) -> Result<Self, LutaInvalida> {
        let resultado = Resultado::ler(&luta)?;
        let resumo = Resumo::ler(&luta);
        let da_arena = luta.tipo() == v1::TipoDeLuta::Premio;
        let (frota_do_rival, modulos_do_rival) = separar(&luta.time_b);
        let rival = luta.rival.ok_or_else(|| invalida("sem rival"))?;
        let pecas = pecas(&luta.time_a, &luta.time_b, &luta.vidas)?;
        let eventos = eventos(
            &luta.eventos.ok_or_else(|| invalida("sem eventos"))?,
            &pecas,
        )?;
        Ok(Self {
            id: luta.id,
            rival: Rival {
                motivo: MotivoDoRival::ler(rival.motivo()),
                nivel_medio: rival.nivel_medio,
                nivel: rival.nivel,
                apelido: rival.apelido,
            },
            pecas,
            eventos,
            passos: luta.passos,
            resultado,
            da_arena,
            provas: None,
            frota_do_rival,
            modulos_do_rival,
            resumo,
        })
    }
}

fn invalida(motivo: impl Into<String>) -> LutaInvalida {
    LutaInvalida(motivo.into())
}

fn pecas(
    time_a: &[v1::PecaDaLuta],
    time_b: &[v1::PecaDaLuta],
    vidas: &[f64],
) -> Result<Vec<Peca>, LutaInvalida> {
    let lado_a = time_a.iter().map(|peca| (Lado::Jogador, peca));
    let lado_b = time_b.iter().map(|peca| (Lado::Rival, peca));
    // Módulo não tem atributo nem ocupa lugar, e fica fora da numeração dos eventos.
    let em_campo: Vec<_> = lado_a
        .chain(lado_b)
        .filter(|(_, peca)| peca.peca == NAVE_MAE || !peca.atributos.is_empty())
        .collect();
    if em_campo.len() != vidas.len() {
        return Err(invalida(format!(
            "{} peças em campo e {} vidas",
            em_campo.len(),
            vidas.len()
        )));
    }
    for lado in [Lado::Jogador, Lado::Rival] {
        let naves_mae = em_campo
            .iter()
            .filter(|(de, peca)| *de == lado && peca.peca == NAVE_MAE);
        if naves_mae.count() != 1 {
            return Err(invalida("cada lado precisa de uma nave-mãe"));
        }
    }
    let superdefletor = |lado: Lado| {
        let time = match lado {
            Lado::Jogador => time_a,
            Lado::Rival => time_b,
        };
        let niveis = time.iter().filter(|peca| peca.peca == SUPERDEFLETOR);
        niveis.map(|peca| peca.nivel).max().unwrap_or(0)
    };
    em_campo
        .into_iter()
        .zip(vidas)
        .map(|((lado, peca), &vida_cheia)| {
            if !(vida_cheia.is_finite() && vida_cheia > 0.0) {
                return Err(invalida(format!("vida cheia {vida_cheia}")));
            }
            let celula = Celula::inicial(lado, peca.setor, peca.espaco).ok_or_else(|| {
                invalida(format!("lugar {} do setor {}", peca.espaco, peca.setor))
            })?;
            Ok(Peca {
                codigo: peca.peca.clone(),
                lado,
                nivel: peca.nivel,
                defletor: if peca.peca == NAVE_MAE {
                    superdefletor(lado)
                } else {
                    peca.defletor
                },
                celula,
                vida_cheia,
            })
        })
        .collect()
}

fn eventos(colunas: &v1::EventosDaLuta, pecas: &[Peca]) -> Result<Vec<Evento>, LutaInvalida> {
    let total = colunas.passos.len();
    let tamanhos = [
        colunas.tipos.len(),
        colunas.pecas.len(),
        colunas.alvos.len(),
        colunas.celulas.len(),
        colunas.disparos.len(),
        colunas.valores.len(),
    ];
    if tamanhos.iter().any(|&tamanho| tamanho != total) {
        return Err(invalida("colunas de eventos com tamanhos diferentes"));
    }
    if !colunas.passos.is_sorted() {
        return Err(invalida("eventos fora de ordem"));
    }
    let peca = |numero: u32| {
        usize::try_from(numero)
            .ok()
            .filter(|&numero| numero < pecas.len())
            .ok_or_else(|| invalida(format!("peça {numero}")))
    };
    let celula = |i: usize| {
        let numero = colunas.celulas[i];
        Celula::nova(numero).ok_or_else(|| invalida(format!("célula {numero}")))
    };

    let mut destruidas = vec![false; pecas.len()];
    let mut lidos = Vec::with_capacity(total);
    for (i, &passo) in colunas.passos.iter().enumerate() {
        let vida = colunas.valores[i];
        let acao = match v1::TipoDeEvento::try_from(colunas.tipos[i]) {
            Ok(v1::TipoDeEvento::Avanco) => Acao::Avanco { celula: celula(i)? },
            Ok(v1::TipoDeEvento::Tiro) => Acao::Tiro {
                alvo: peca(colunas.alvos[i])?,
                disparo: match v1::Disparo::try_from(colunas.disparos[i]) {
                    Ok(v1::Disparo::Laser) => Disparo::Laser,
                    Ok(v1::Disparo::Missil) => Disparo::Missil,
                    Ok(v1::Disparo::Bomba) => Disparo::Bomba,
                    Ok(v1::Disparo::Pulso) => Disparo::Pulso,
                    Ok(v1::Disparo::NaoInformado) | Err(_) => continue,
                },
            },
            Ok(v1::TipoDeEvento::Dano) => Acao::Dano { vida },
            Ok(v1::TipoDeEvento::Conserto) => Acao::Conserto { vida },
            Ok(v1::TipoDeEvento::Defletor) => Acao::Defletor { carga: vida },
            Ok(v1::TipoDeEvento::Queda) => Acao::Queda,
            Ok(v1::TipoDeEvento::Volta) => Acao::Volta {
                vida,
                celula: celula(i)?,
            },
            Ok(v1::TipoDeEvento::Destruicao) => Acao::Destruicao {
                expoe: destruir(pecas, &mut destruidas, peca(colunas.pecas[i])?),
            },
            // O contrato só cresce: um tipo mais novo que este app não impede de assistir.
            Ok(v1::TipoDeEvento::NaoInformado) | Err(_) => continue,
        };
        lidos.push(Evento {
            passo,
            peca: peca(colunas.pecas[i])?,
            acao,
        });
    }
    Ok(lidos)
}

/// Anota a peça destruída. Se era a última nave do lado, devolve a nave-mãe dele.
fn destruir(pecas: &[Peca], destruidas: &mut [bool], destruida: usize) -> Option<usize> {
    let repetida = std::mem::replace(&mut destruidas[destruida], true);
    if repetida || pecas[destruida].nave_mae() {
        return None;
    }
    let mut do_lado = (0..pecas.len()).filter(|&i| pecas[i].lado == pecas[destruida].lado);
    if do_lado
        .clone()
        .any(|i| !pecas[i].nave_mae() && !destruidas[i])
    {
        return None;
    }
    do_lado.find(|&i| pecas[i].nave_mae())
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Uma nave de cada lado, com a nave-mãe e um módulo, e os eventos `(passo, tipo, peça, valor)`.
    pub(crate) fn recebida(eventos: &[(i32, v1::TipoDeEvento, u32, f64)]) -> v1::Luta {
        let peca = |codigo: &str, espaco, atributos: &str| v1::PecaDaLuta {
            peca: codigo.to_owned(),
            setor: 1,
            espaco,
            nivel: 1,
            atributos: atributos.to_owned(),
            defletor: 0,
        };
        let time = vec![peca("t", 7, ""), peca("fc", 0, "L"), peca("al", 0, "")];
        v1::Luta {
            id: "11111111-1111-4111-8111-111111111111".to_owned(),
            rival: Some(v1::Rival::default()),
            time_a: time.clone(),
            time_b: time,
            resultado: v1::ResultadoDaLuta::Vitoria.into(),
            passos: 20,
            eventos: Some(v1::EventosDaLuta {
                passos: eventos.iter().map(|e| e.0).collect(),
                tipos: eventos.iter().map(|e| e.1.into()).collect(),
                pecas: eventos.iter().map(|e| e.2).collect(),
                valores: eventos.iter().map(|e| e.3).collect(),
                alvos: vec![0; eventos.len()],
                celulas: vec![0; eventos.len()],
                disparos: vec![0; eventos.len()],
            }),
            vidas: vec![700.0, 100.0, 750.0, 200.0],
            ..Default::default()
        }
    }

    #[test]
    fn modulo_fica_fora_da_numeracao_e_cada_peca_comeca_no_seu_lugar() {
        let luta = Luta::try_from(recebida(&[])).unwrap();

        let resumo: Vec<_> = luta
            .pecas
            .iter()
            .map(|p| (p.codigo.as_str(), p.lado, p.vida_cheia, p.celula))
            .collect();
        assert_eq!(
            resumo,
            [
                ("t", Lado::Jogador, 700.0, Celula(102)),
                ("fc", Lado::Jogador, 100.0, Celula(91)),
                ("t", Lado::Rival, 750.0, Celula(72)),
                ("fc", Lado::Rival, 200.0, Celula(81)),
            ]
        );
    }

    #[test]
    fn celula_vira_distancia_do_centro() {
        for (numero, esperado) in [(0, [-2, 2, -3]), (87, [0, 0, 0]), (174, [2, -2, 3])] {
            assert_eq!(Celula::nova(numero).unwrap().do_centro(), esperado);
        }
        assert_eq!(Celula::nova(175), None);
    }

    #[test]
    fn cada_tipo_de_evento_e_lido_com_os_campos_dele() {
        use v1::Disparo as D;
        use v1::TipoDeEvento as T;

        let celula = Celula(40);
        let tiro = |disparo| Acao::Tiro { alvo: 3, disparo };
        let casos = [
            (T::Avanco, D::NaoInformado, Acao::Avanco { celula }),
            (T::Tiro, D::Laser, tiro(Disparo::Laser)),
            (T::Tiro, D::Missil, tiro(Disparo::Missil)),
            (T::Tiro, D::Bomba, tiro(Disparo::Bomba)),
            (T::Tiro, D::Pulso, tiro(Disparo::Pulso)),
            (T::Dano, D::NaoInformado, Acao::Dano { vida: 7.5 }),
            (T::Conserto, D::NaoInformado, Acao::Conserto { vida: 7.5 }),
            (T::Defletor, D::NaoInformado, Acao::Defletor { carga: 7.5 }),
            (T::Queda, D::NaoInformado, Acao::Queda),
            (T::Volta, D::NaoInformado, Acao::Volta { vida: 7.5, celula }),
            (
                T::Destruicao,
                D::NaoInformado,
                Acao::Destruicao { expoe: Some(0) },
            ),
        ];
        for (tipo, disparo, esperada) in casos {
            let mut luta = recebida(&[(5, tipo, 1, 7.5)]);
            let colunas = luta.eventos.as_mut().unwrap();
            colunas.alvos[0] = 3;
            colunas.celulas[0] = 40;
            colunas.disparos[0] = disparo.into();

            let lidos = Luta::try_from(luta).unwrap().eventos;

            let evento = Evento {
                passo: 5,
                peca: 1,
                acao: esperada,
            };
            assert_eq!(lidos, [evento]);
        }
    }

    #[test]
    fn so_a_ultima_nave_destruida_expoe_a_nave_mae_do_lado_dela() {
        use v1::TipoDeEvento::{Destruicao, Queda};

        let mut luta = recebida(&[
            (1, Destruicao, 4, 0.0),
            (2, Queda, 1, 0.0),
            (3, Destruicao, 1, 0.0),
            (4, Destruicao, 2, 0.0),
            (4, Destruicao, 2, 0.0),
            (5, Destruicao, 0, 0.0),
        ]);
        let outra = luta.time_a[1].clone();
        luta.time_a.push(outra);
        luta.vidas.insert(2, 100.0);

        let acoes: Vec<_> = Luta::try_from(luta)
            .unwrap()
            .eventos
            .iter()
            .map(|evento| evento.acao)
            .collect();

        let destruicao = |expoe| Acao::Destruicao { expoe };
        assert_eq!(
            acoes,
            [
                destruicao(Some(3)),
                Acao::Queda,
                destruicao(None),
                destruicao(Some(0)),
                destruicao(None),
                destruicao(None),
            ]
        );
    }

    #[test]
    fn superdefletor_e_o_defletor_da_nave_mae_do_lado_dele() {
        let mut luta = recebida(&[]);
        luta.time_b[2].peca = SUPERDEFLETOR.to_owned();
        luta.time_b[2].nivel = 2;

        let pecas = Luta::try_from(luta).unwrap().pecas;

        let defletores: Vec<_> = pecas.iter().map(|peca| peca.defletor).collect();
        assert_eq!(defletores, [0, 0, 2, 0]);
    }

    #[test]
    fn evento_mais_novo_que_o_app_e_ignorado() {
        let mut luta = recebida(&[
            (1, v1::TipoDeEvento::Dano, 1, 90.0),
            (2, v1::TipoDeEvento::Dano, 1, 80.0),
        ]);
        luta.eventos.as_mut().unwrap().tipos[0] = 99;

        let luta = Luta::try_from(luta).unwrap();

        assert_eq!(luta.eventos.len(), 1);
        assert_eq!(luta.eventos[0].acao, Acao::Dano { vida: 80.0 });
    }

    type Estrago = fn(&mut v1::Luta);

    #[test]
    fn luta_que_nao_da_para_desenhar_e_recusada() {
        let dano = [
            (5, v1::TipoDeEvento::Dano, 1, 9.0),
            (6, v1::TipoDeEvento::Dano, 1, 8.0),
        ];
        let casos: [(&str, Estrago); 9] = [
            ("sem resultado", |l| l.resultado = 0),
            ("sem rival", |l| l.rival = None),
            ("sem eventos", |l| l.eventos = None),
            ("vida a menos", |l| {
                l.vidas.pop();
            }),
            ("vida zerada", |l| l.vidas[0] = 0.0),
            ("sem nave-mãe rival", |l| {
                l.time_b[0].peca = "fc".to_owned()
            }),
            ("lugar fora do cubo", |l| l.time_a[1].espaco = 9),
            ("peça que não existe", |l| {
                l.eventos.as_mut().unwrap().pecas[0] = 4;
            }),
            ("eventos fora de ordem", |l| {
                l.eventos.as_mut().unwrap().passos[0] = 7;
            }),
        ];
        assert!(Luta::try_from(recebida(&dano)).is_ok());
        for (caso, estragar) in casos {
            let mut luta = recebida(&dano);
            estragar(&mut luta);
            assert!(Luta::try_from(luta).is_err(), "{caso}");
        }
    }

    #[test]
    fn colunas_de_tamanhos_diferentes_sao_recusadas() {
        let mut luta = recebida(&[(1, v1::TipoDeEvento::Dano, 1, 90.0)]);
        luta.eventos.as_mut().unwrap().valores.clear();

        assert!(Luta::try_from(luta).is_err());
    }
}
