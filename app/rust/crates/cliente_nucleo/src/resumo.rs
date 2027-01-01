//! O que a tela diz de uma luta: o rival, a frase do momento decisivo, os números e a
//! frota dele. Tudo chega decidido do servidor; aqui só se escolhe o texto.

use contrato::v1;

use crate::luta::{Lado, Luta, NAVE_MAE, Resultado};

const SETORES: [char; 3] = ['S', 'C', 'I'];
const LINHAS: [char; 3] = ['F', 'M', 'T'];

/// Dá o texto de uma chave de `app/godot/textos`.
pub(crate) type Textos<'a> = &'a dyn Fn(&str) -> String;

/// O fechamento da luta. Falta o que um servidor mais antigo não informa.
#[derive(Debug, Clone, PartialEq)]
pub struct Resumo {
    momento: Option<Momento>,
    /// Do jogador e do rival.
    numeros: Option<[Numeros; 2]>,
    fim: Option<Fim>,
    xp: i32,
    moedas: i32,
    /// Desta luta, de 1 a 3. Zero fora da campanha e sem vitória.
    pub estrelas: i32,
    /// Lutas com prêmio que restam hoje.
    pub lutas_restantes: Option<i32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotivoDoRival {
    Parecido,
    Computador,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fim {
    NaveMaeDestruida,
    Tempo,
    /// Por tempo, e venceu quem feriu mais a nave-mãe rival.
    TempoPelaNaveMae,
    /// Por tempo, e venceu quem causou mais dano às naves rivais.
    TempoPelasNaves,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Numeros {
    /// De 0 a 1.
    vida_da_nave_mae: f64,
    naves_vivas: i32,
    laser: f64,
    missil: f64,
    bomba: f64,
    segurado_por_defletor: f64,
    segurado_por_escudo: f64,
    consertado: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Momento {
    Parelho,
    Virada,
    Queda(Queda),
}

/// Os três últimos são o fim da chave do texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Queda {
    passo: i32,
    /// Posição em `Luta::pecas`.
    peca: usize,
    distancia: i32,
    hangar: bool,
    defletor: Option<&'static str>,
    arma: Option<&'static str>,
    classe: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NaveDaFrota {
    pub peca: String,
    /// Como na montagem: `C1F`.
    pub quadrante: String,
    pub nivel: i32,
    pub atributos: String,
    pub defletor: bool,
}

impl NaveDaFrota {
    fn ler(peca: &v1::PecaDaLuta) -> Self {
        let letra = |letras: [char; 3], numero: i32| {
            let numero = usize::try_from(numero).ok();
            numero.and_then(|numero| letras.get(numero).copied())
        };
        // Lugar fora do cubo já reprova a luta, na leitura das peças em campo.
        let setor = letra(SETORES, peca.setor).unwrap_or('?');
        let linha = letra(LINHAS, peca.espaco / 3).unwrap_or('?');
        Self {
            peca: peca.peca.clone(),
            quadrante: format!("{setor}{}{linha}", peca.espaco % 3 + 1),
            nivel: peca.nivel,
            atributos: peca.atributos.clone(),
            defletor: peca.defletor > 0,
        }
    }
}

/// As naves e os códigos dos módulos de um time, sem a nave-mãe.
pub(crate) fn separar(time: &[v1::PecaDaLuta]) -> (Vec<NaveDaFrota>, Vec<String>) {
    let (naves, modulos): (Vec<_>, Vec<_>) = time
        .iter()
        .filter(|peca| peca.peca != NAVE_MAE)
        .partition(|peca| !peca.atributos.is_empty());
    (
        naves.into_iter().map(NaveDaFrota::ler).collect(),
        modulos.iter().map(|peca| peca.peca.clone()).collect(),
    )
}

impl MotivoDoRival {
    pub(crate) fn ler(motivo: v1::MotivoDoRival) -> Option<Self> {
        match motivo {
            v1::MotivoDoRival::NaoInformado => None,
            v1::MotivoDoRival::Parecido => Some(Self::Parecido),
            v1::MotivoDoRival::Computador => Some(Self::Computador),
        }
    }
}

impl Resumo {
    pub(crate) fn ler(luta: &v1::Luta) -> Self {
        let fim = match (luta.como(), luta.criterio_do_tempo()) {
            (v1::FimDaLuta::NaoInformado, _) => None,
            (v1::FimDaLuta::NaveMaeDestruida, _) => Some(Fim::NaveMaeDestruida),
            (v1::FimDaLuta::Tempo, v1::CriterioDoTempo::NaoInformado) => Some(Fim::Tempo),
            (v1::FimDaLuta::Tempo, v1::CriterioDoTempo::NaveMae) => Some(Fim::TempoPelaNaveMae),
            (v1::FimDaLuta::Tempo, v1::CriterioDoTempo::Naves) => Some(Fim::TempoPelasNaves),
        };
        let numeros = luta.numeros_a.as_ref().zip(luta.numeros_b.as_ref());
        let ganhou = luta.ganhou.as_ref();
        let (xp, moedas) = ganhou.map_or((0, 0), |ganhou| (ganhou.xp, ganhou.moedas));
        Self {
            momento: luta.momento.as_ref().and_then(Momento::ler),
            numeros: numeros.map(|(a, b)| [Numeros::ler(a), Numeros::ler(b)]),
            fim,
            xp,
            moedas,
            estrelas: luta.estrelas,
            lutas_restantes: luta.eu.as_ref().map(|eu| eu.lutas_restantes),
        }
    }
}

impl Numeros {
    fn ler(lado: &v1::NumerosDoLado) -> Self {
        Self {
            vida_da_nave_mae: lado.vida_da_nave_mae,
            naves_vivas: lado.naves_vivas,
            laser: lado.laser,
            missil: lado.missil,
            bomba: lado.bomba,
            segurado_por_defletor: lado.segurado_por_defletor,
            segurado_por_escudo: lado.segurado_por_escudo,
            consertado: lado.consertado,
        }
    }
}

impl Momento {
    fn ler(momento: &v1::MomentoDecisivo) -> Option<Self> {
        match momento.tipo() {
            v1::TipoDeMomento::NaoInformado => None,
            v1::TipoDeMomento::Parelho => Some(Self::Parelho),
            v1::TipoDeMomento::Virada => Some(Self::Virada),
            v1::TipoDeMomento::Queda => Some(Self::Queda(Queda {
                passo: momento.passo,
                peca: usize::try_from(momento.peca).ok()?,
                distancia: momento.distancia,
                hangar: momento.hangar,
                defletor: match momento.defletor() {
                    v1::DefletorNaQueda::NaoInformado => None,
                    v1::DefletorNaQueda::Sem => Some("SEM"),
                    v1::DefletorNaQueda::Gasto => Some("GASTO"),
                    v1::DefletorNaQueda::Carregado => Some("CARREGADO"),
                    v1::DefletorNaQueda::Atravessado => Some("ATRAVESSADO"),
                },
                arma: match momento.arma() {
                    v1::Disparo::Laser => Some("LASER"),
                    v1::Disparo::Missil => Some("MISSIL"),
                    v1::Disparo::Bomba => Some("BOMBA"),
                    v1::Disparo::Pulso | v1::Disparo::NaoInformado => None,
                },
                classe: match momento.classe() {
                    v1::ClasseDaNave::NaoInformada => None,
                    v1::ClasseDaNave::Interceptador => Some("INTERCEPTADOR"),
                    v1::ClasseDaNave::Cruzador => Some("CRUZADOR"),
                    v1::ClasseDaNave::Artilheiro => Some("ARTILHEIRO"),
                },
            })),
        }
    }
}

/// Os textos da luta, em português. A frase segue a função `frase` do protótipo 12.
impl Luta {
    /// O apelido ou, no campo de provas, qual das formações do jogador.
    pub fn nome_do_rival(&self, texto: Textos) -> String {
        match self.provas {
            Some(provas) => nome_da_formacao(provas.rival, texto),
            None => self.rival.apelido.clone(),
        }
    }

    /// Quem vence com os lados trocados. Vazio fora do campo de provas.
    pub fn texto_dos_lados_trocados(&self, texto: Textos) -> String {
        let Some(provas) = self.provas else {
            return String::new();
        };
        let vencedora = match provas.trocada {
            Resultado::Vitoria => provas.rival,
            Resultado::Derrota => provas.vaga,
            Resultado::Empate => return texto("PROVAS_TROCADA_EMPATE"),
        };
        texto("PROVAS_TROCADA").replace("{frota}", &nome_da_formacao(vencedora, texto))
    }

    pub fn texto_do_nivel_do_rival(&self, texto: Textos) -> String {
        let medio = format!("{:.1}", self.rival.nivel_medio).replace('.', ",");
        texto("RIVAL_NIVEL")
            .replace("{nivel}", &self.rival.nivel.to_string())
            .replace("{medio}", &medio)
    }

    pub fn texto_do_motivo(&self, texto: Textos) -> String {
        if self.provas.is_some() {
            return texto("RIVAL_PROVAS");
        }
        match self.rival.motivo {
            None => String::new(),
            Some(MotivoDoRival::Parecido) => texto("RIVAL_PARECIDO"),
            Some(MotivoDoRival::Computador) => texto("RIVAL_COMPUTADOR"),
        }
    }

    pub fn frase(&self, texto: Textos) -> String {
        match self.resumo.momento {
            None => String::new(),
            Some(Momento::Parelho) => texto("FRASE_PARELHO"),
            Some(Momento::Virada) if self.resultado == Resultado::Derrota => {
                texto("FRASE_VIRADA_DO_RIVAL")
            }
            Some(Momento::Virada) => texto("FRASE_VIRADA_SUA"),
            Some(Momento::Queda(queda)) => self.frase_da_queda(queda, texto),
        }
    }

    fn frase_da_queda(&self, queda: Queda, texto: Textos) -> String {
        let Some(peca) = self.pecas.get(queda.peca) else {
            return String::new();
        };
        let trecho = |prefixo: &str, fim: Option<&str>| {
            fim.map_or_else(String::new, |fim| texto(&format!("{prefixo}_{fim}")))
        };
        let frase = texto(match peca.lado {
            Lado::Jogador => "FRASE_QUEDA_SUA",
            Lado::Rival if self.provas.is_some() => "FRASE_QUEDA_NAS_PROVAS",
            Lado::Rival => "FRASE_QUEDA_DO_RIVAL",
        });
        let distancia = texto(if queda.distancia == 1 {
            "FRASE_DISTANCIA_1"
        } else {
            "FRASE_DISTANCIA"
        });
        let hangar = queda.hangar.then_some("GASTO");
        frase
            // Meio segundo arredonda para cima.
            .replace("{segundos}", &((queda.passo + 5) / 10).to_string())
            .replace("{nave}", &nome(&peca.codigo, texto))
            .replace("{distancia}", &distancia)
            .replace("{quadrantes}", &queda.distancia.to_string())
            .replace("{defletor}", &trecho("FRASE_DEFLETOR", queda.defletor))
            .replace("{hangar}", &trecho("FRASE_HANGAR", hangar))
            .replace("{arma}", &trecho("FRASE_ARMA", queda.arma))
            .replace("{classe}", &trecho("CLASSE", queda.classe))
            .replace("{rival}", &self.nome_do_rival(texto))
    }

    pub fn texto_do_fim(&self, texto: Textos) -> String {
        let chave = match (self.resumo.fim, self.resultado) {
            (None, _) => return String::new(),
            (Some(Fim::NaveMaeDestruida), Resultado::Vitoria) => "FIM_NAVE_MAE_DO_RIVAL",
            (Some(Fim::NaveMaeDestruida), Resultado::Derrota) => "FIM_NAVE_MAE_SUA",
            (Some(Fim::NaveMaeDestruida), Resultado::Empate) => "FIM_NAVES_MAE",
            (Some(Fim::Tempo), _) => "FIM_TEMPO",
            (Some(Fim::TempoPelaNaveMae), _) => "FIM_TEMPO_PELA_NAVE_MAE",
            (Some(Fim::TempoPelasNaves), _) => "FIM_TEMPO_PELAS_NAVES",
        };
        texto(chave).replace("{segundos}", &((self.passos + 5) / 10).to_string())
    }

    /// Verdadeiro se a luta mudou a experiência ou as moedas do jogador.
    pub fn pagou(&self) -> bool {
        self.resumo.xp > 0 || self.resumo.moedas > 0
    }

    pub fn texto_do_premio(&self, texto: Textos) -> String {
        premio_em_texto(self.resumo.xp, self.resumo.moedas, texto)
    }

    /// De três em três: o nome do número, o do jogador e o do rival.
    pub fn tabela_dos_numeros(&self, texto: Textos) -> Vec<String> {
        let Some(lados) = self.resumo.numeros else {
            return Vec::new();
        };
        let inteiro = |valor: f64| format!("{:.0}", valor.round());
        type Ler<'a> = &'a dyn Fn(&Numeros) -> String;
        let linhas: [(&str, Ler); 8] = [
            ("NUMERO_NAVE_MAE", &|n| {
                format!("{}%", inteiro(n.vida_da_nave_mae * 100.0))
            }),
            ("NUMERO_NAVES", &|n| n.naves_vivas.to_string()),
            ("NUMERO_LASER", &|n| inteiro(n.laser)),
            ("NUMERO_MISSIL", &|n| inteiro(n.missil)),
            ("NUMERO_BOMBA", &|n| inteiro(n.bomba)),
            ("NUMERO_DEFLETOR", &|n| inteiro(n.segurado_por_defletor)),
            ("NUMERO_ESCUDO", &|n| inteiro(n.segurado_por_escudo)),
            ("NUMERO_CONSERTO", &|n| inteiro(n.consertado)),
        ];
        linhas
            .iter()
            .flat_map(|(chave, ler)| [texto(chave), ler(&lados[0]), ler(&lados[1])])
            .collect()
    }

    /// Uma linha por nave, e a dos módulos no fim.
    pub fn textos_da_frota_do_rival(&self, texto: Textos) -> Vec<String> {
        textos_da_frota(&self.frota_do_rival, &self.modulos_do_rival, texto)
    }
}

fn nome_da_formacao(vaga: i32, texto: Textos) -> String {
    texto("FROTA_VAGA").replace("%d", &vaga.to_string())
}

/// Uma linha por nave, e a dos módulos no fim.
pub(crate) fn textos_da_frota(
    naves: &[NaveDaFrota],
    modulos: &[String],
    texto: Textos,
) -> Vec<String> {
    let linhas = naves.iter().map(|nave| {
        let atributos: Vec<_> = nave
            .atributos
            .chars()
            .map(|letra| {
                let tipo = if letra.is_ascii_uppercase() {
                    "ARMA"
                } else {
                    "ESCUDO"
                };
                texto(&format!("{tipo}_{}", letra.to_ascii_uppercase()))
            })
            .collect();
        texto(if nave.defletor {
            "RIVAL_NAVE_COM_DEFLETOR"
        } else {
            "RIVAL_NAVE"
        })
        .replace("{nave}", &nome(&nave.peca, texto))
        .replace("{quadrante}", &nave.quadrante)
        .replace("{nivel}", &nave.nivel.to_string())
        .replace("{atributos}", &atributos.join(", "))
    });
    let mut contados: Vec<(&str, usize)> = Vec::new();
    for modulo in modulos {
        match contados.iter_mut().find(|(codigo, _)| codigo == modulo) {
            Some((_, quantos)) => *quantos += 1,
            None => contados.push((modulo.as_str(), 1)),
        }
    }
    let modulos: Vec<_> = contados
        .into_iter()
        .map(|(codigo, quantos)| match quantos {
            1 => nome(codigo, texto),
            _ => format!("{} ({quantos})", nome(codigo, texto)),
        })
        .collect();
    let modulos = if modulos.is_empty() {
        texto("RIVAL_SEM_MODULOS")
    } else {
        texto("RIVAL_MODULOS").replace("{modulos}", &modulos.join(", "))
    };
    linhas.chain([modulos]).collect()
}

pub(crate) fn premio_em_texto(xp: i32, moedas: i32, texto: Textos) -> String {
    if (xp, moedas) == (0, 0) {
        return texto("RESULTADO_SEM_PREMIO");
    }
    texto("RESULTADO_PREMIO")
        .replace("{xp}", &xp.to_string())
        .replace("{moedas}", &moedas.to_string())
}

pub(crate) fn nome(peca: &str, texto: Textos) -> String {
    texto(&format!("PECA_{}", peca.to_uppercase()))
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use crate::luta::testes::recebida;

    const TEXTOS: &str = include_str!("../../../../godot/textos/pt_BR.csv");

    /// Como o Godot lê o arquivo. Chave que falta reprova.
    pub(crate) fn texto(chave: &str) -> String {
        let inicio = format!("{chave},");
        let linha = TEXTOS.lines().find_map(|linha| linha.strip_prefix(&inicio));
        let linha = linha.unwrap_or_else(|| panic!("falta {chave}"));
        match linha.strip_prefix('"') {
            Some(resto) => resto.strip_suffix('"').unwrap().replace("\"\"", "\""),
            None => {
                assert!(!linha.contains(','), "{chave} precisa de aspas");
                linha.to_owned()
            }
        }
    }

    /// A peça 1 é o Cruzador do jogador, e a 3, o do rival.
    fn luta(resultado: v1::ResultadoDaLuta, momento: v1::MomentoDecisivo) -> Luta {
        let mut luta = recebida(&[]);
        luta.rival = Some(v1::Rival {
            apelido: "Bia Cometa".to_owned(),
            nivel: 2,
            nivel_medio: 1.25,
            motivo: v1::MotivoDoRival::Computador.into(),
            ..Default::default()
        });
        luta.resultado = resultado.into();
        luta.momento = Some(momento);
        luta.try_into().unwrap()
    }

    fn queda(peca: u32) -> v1::MomentoDecisivo {
        v1::MomentoDecisivo {
            tipo: v1::TipoDeMomento::Queda.into(),
            passo: 125,
            peca,
            distancia: 4,
            defletor: v1::DefletorNaQueda::Sem.into(),
            ..Default::default()
        }
    }

    fn sem_queda(tipo: v1::TipoDeMomento) -> v1::MomentoDecisivo {
        v1::MomentoDecisivo {
            tipo: tipo.into(),
            ..Default::default()
        }
    }

    #[test]
    fn frase_e_a_do_prototipo_em_cada_caso() {
        use v1::DefletorNaQueda::{Atravessado, Carregado, Gasto};
        use v1::ResultadoDaLuta::{Derrota, Empate, Vitoria};
        use v1::TipoDeMomento::{Parelho, Virada};

        let completa = v1::MomentoDecisivo {
            distancia: 1,
            defletor: Atravessado.into(),
            hangar: true,
            arma: v1::Disparo::Bomba.into(),
            classe: v1::ClasseDaNave::Cruzador.into(),
            ..queda(3)
        };
        let com_defletor = |defletor: v1::DefletorNaQueda| v1::MomentoDecisivo {
            defletor: defletor.into(),
            passo: 124,
            ..queda(1)
        };
        let casos = [
            (
                Empate,
                sem_queda(Parelho),
                "Luta parelha até o último instante.",
            ),
            (
                Vitoria,
                sem_queda(Virada),
                "Você virou no fim, com a nave-mãe exposta sofrendo o dobro do dano.",
            ),
            (
                Derrota,
                sem_queda(Virada),
                "O rival virou no fim, com a nave-mãe exposta sofrendo o dobro do dano.",
            ),
            (
                Derrota,
                queda(1),
                "Aos 13 s, seu Cruzador Ferro caiu a 4 quadrantes da nave-mãe, sem defletor.",
            ),
            (
                Derrota,
                com_defletor(Gasto),
                "Aos 12 s, seu Cruzador Ferro caiu a 4 quadrantes da nave-mãe, com o defletor já gasto.",
            ),
            (
                Derrota,
                com_defletor(Carregado),
                "Aos 12 s, seu Cruzador Ferro caiu a 4 quadrantes da nave-mãe, com o defletor ainda carregado.",
            ),
            (
                Vitoria,
                completa,
                "Aos 13 s, o Cruzador Ferro de Bia Cometa caiu a 1 quadrante da nave-mãe, com o defletor ainda carregado, porque a bomba passa direto, e gastou o Hangar. Pesou a bomba, forte contra Cruzadores.",
            ),
        ];
        for (resultado, momento, esperada) in casos {
            assert_eq!(luta(resultado, momento).frase(&texto), esperada);
        }
        for arma in ["LASER", "MISSIL"] {
            assert!(texto(&format!("FRASE_ARMA_{arma}")).contains("{classe}"));
        }
        for classe in ["INTERCEPTADOR", "ARTILHEIRO"] {
            texto(&format!("CLASSE_{classe}"));
        }
    }

    #[test]
    fn servidor_sem_resumo_ou_com_peca_que_nao_existe_deixa_a_frase_vazia() {
        let antiga = Luta::try_from(recebida(&[])).unwrap();
        assert_eq!(antiga.frase(&texto), "");
        assert_eq!(antiga.texto_do_fim(&texto), "");
        assert_eq!(antiga.texto_do_motivo(&texto), "");
        assert!(antiga.tabela_dos_numeros(&texto).is_empty());

        let errada = luta(v1::ResultadoDaLuta::Derrota, queda(9));
        assert_eq!(errada.frase(&texto), "");
    }

    #[test]
    fn rival_mostra_o_nivel_e_o_motivo_da_escolha() {
        let luta = luta(v1::ResultadoDaLuta::Vitoria, queda(3));

        assert_eq!(luta.texto_do_motivo(&texto), "Time do computador");
        let nivel = luta.texto_do_nivel_do_rival(&texto);
        assert!(
            nivel.contains("Nível 2") && nivel.contains("1,2"),
            "{nivel}"
        );
        assert!(texto("RIVAL_PARECIDO").starts_with("Mesmo nível"));
    }

    #[test]
    fn campo_de_provas_chama_as_frotas_pelo_numero_e_diz_quem_vence_do_outro_lado() {
        use v1::ResultadoDaLuta::{Derrota, Empate, NaoInformado, Vitoria};

        let provas = |trocada: v1::ResultadoDaLuta| {
            let mut luta = recebida(&[]);
            luta.momento = Some(queda(3));
            let mut do_outro_lado = recebida(&[]);
            do_outro_lado.resultado = trocada.into();
            Luta::das_provas(
                v1::Provas {
                    luta: Some(luta),
                    trocada: Some(do_outro_lado),
                },
                1,
                3,
            )
        };
        let casos = [
            (Vitoria, "Com os lados trocados, vence a Frota 3."),
            (Derrota, "Com os lados trocados, vence a Frota 1."),
            (Empate, "Com os lados trocados, dá empate."),
        ];
        for (trocada, esperado) in casos {
            let luta = provas(trocada).unwrap();
            assert_eq!(luta.texto_dos_lados_trocados(&texto), esperado);
            assert_eq!(luta.resultado, Resultado::Vitoria);
        }
        assert!(provas(NaoInformado).is_err());

        let luta = provas(Empate).unwrap();
        assert_eq!(luta.nome_do_rival(&texto), "Frota 3");
        assert_eq!(luta.texto_do_motivo(&texto), "Campo de provas, sem prêmio");
        assert_eq!(
            luta.frase(&texto),
            "Aos 13 s, o Cruzador Ferro da Frota 3 caiu a 4 quadrantes da nave-mãe, sem defletor."
        );
        let sem_provas = Luta::try_from(recebida(&[])).unwrap();
        assert_eq!(sem_provas.texto_dos_lados_trocados(&texto), "");
    }

    #[test]
    fn frota_do_rival_mostra_cada_nave_no_quadrante_e_soma_os_modulos() {
        let mut luta = recebida(&[]);
        luta.time_b[1].setor = 2;
        luta.time_b[1].espaco = 7;
        luta.time_b[1].atributos = "Lb".to_owned();
        luta.time_b[1].defletor = 1;
        let modulo = luta.time_b[2].clone();
        luta.time_b.push(modulo);

        let com_modulos = Luta::try_from(luta.clone()).unwrap();
        assert_eq!(
            com_modulos.textos_da_frota_do_rival(&texto),
            [
                "Cruzador Ferro em I2T, nível 1, com defletor: Laser, Antibomba",
                "Módulos: Canhão laser (2)",
            ]
        );

        luta.time_b.truncate(2);
        luta.time_b[1].defletor = 0;
        let sem_modulos = Luta::try_from(luta).unwrap();
        assert_eq!(
            sem_modulos.textos_da_frota_do_rival(&texto),
            [
                "Cruzador Ferro em I2T, nível 1: Laser, Antibomba",
                "Módulos: nenhum",
            ]
        );
    }

    #[test]
    fn numeros_premio_e_fim_sao_os_que_o_servidor_mandou() {
        use v1::CriterioDoTempo as C;
        use v1::FimDaLuta::{NaveMaeDestruida, Tempo};
        use v1::ResultadoDaLuta::{Derrota, Empate, Vitoria};

        let mut luta = recebida(&[]);
        luta.numeros_a = Some(v1::NumerosDoLado {
            vida_da_nave_mae: 0.574,
            naves_vivas: 2,
            laser: 10.5,
            missil: 20.0,
            bomba: 30.0,
            segurado_por_defletor: 40.0,
            segurado_por_escudo: 50.0,
            consertado: 60.0,
        });
        luta.numeros_b = Some(v1::NumerosDoLado::default());
        luta.passos = 304;
        luta.ganhou = Some(v1::Ganho { xp: 20, moedas: 30 });
        luta.eu = Some(v1::Placar {
            lutas_restantes: 7,
            ..Default::default()
        });

        let lida = Luta::try_from(luta.clone()).unwrap();
        let tabela = lida.tabela_dos_numeros(&texto);
        let do_jogador: Vec<_> = tabela.iter().skip(1).step_by(3).collect();
        assert_eq!(do_jogador, ["57%", "2", "11", "20", "30", "40", "50", "60"]);
        let do_rival: Vec<_> = tabela.iter().skip(2).step_by(3).collect();
        assert_eq!(do_rival, ["0%", "0", "0", "0", "0", "0", "0", "0"]);
        assert_eq!(lida.resumo.lutas_restantes, Some(7));
        assert_eq!(
            lida.texto_do_premio(&texto),
            "+20 de experiência e +30 moedas"
        );
        luta.ganhou = Some(v1::Ganho::default());
        let treino = Luta::try_from(luta.clone()).unwrap();
        assert_eq!(treino.texto_do_premio(&texto), "Sem prêmio");

        let casos = [
            (
                NaveMaeDestruida,
                C::NaoInformado,
                Vitoria,
                "A nave-mãe rival foi destruída em 30 s.",
            ),
            (
                NaveMaeDestruida,
                C::NaoInformado,
                Derrota,
                "Sua nave-mãe foi destruída em 30 s.",
            ),
            (
                NaveMaeDestruida,
                C::NaoInformado,
                Empate,
                "As duas naves-mãe caíram juntas.",
            ),
            (Tempo, C::NaoInformado, Empate, "O tempo acabou."),
            (
                Tempo,
                C::NaveMae,
                Vitoria,
                "O tempo acabou. Venceu quem feriu mais a nave-mãe rival.",
            ),
            (
                Tempo,
                C::Naves,
                Derrota,
                "O tempo acabou. Venceu quem causou mais dano às naves rivais.",
            ),
        ];
        for (como, criterio, resultado, esperado) in casos {
            luta.como = como.into();
            luta.criterio_do_tempo = criterio.into();
            luta.resultado = resultado.into();
            let lida = Luta::try_from(luta.clone()).unwrap();
            assert_eq!(lida.texto_do_fim(&texto), esperado);
        }
    }
}
