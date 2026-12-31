//! Números do jogo, lidos de `constantes.json`.
//!
//! O arquivo sai do gerador da referência, nunca da mão. O motor não o abre:
//! quem chama entrega o texto. Listas de 3 valores são por nível da peça.

use std::fmt;

use serde::Deserialize;

/// Todos os números do motor.
///
/// Campo faltando, sobrando ou com outro tamanho é erro: um número novo na
/// referência não pode passar despercebido.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Constantes {
    #[serde(rename = "C")]
    pub batalha: Batalha,
    #[serde(rename = "P")]
    pub naves: PorNave<FichaNave>,
    #[serde(rename = "CLASSE")]
    pub classes: PorNave<Classe>,
    /// Classe em que cada arma causa mais dano.
    #[serde(rename = "FORTE")]
    pub forte: PorArma<Classe>,
    /// Classe em que cada arma causa menos dano.
    #[serde(rename = "FRACA")]
    pub fraca: PorArma<Classe>,
    #[serde(rename = "MOD")]
    pub modulos: [Modulo; 8],
    /// Níveis do jogador, de 1 a 9.
    #[serde(rename = "NIV")]
    pub niveis: [Nivel; 9],
}

impl Constantes {
    /// Lê o conteúdo de `constantes.json`.
    pub fn ler(json: &str) -> Result<Self, ErroConstantes> {
        serde_json::from_str(json).map_err(ErroConstantes)
    }
}

/// O texto entregue não é um `constantes.json` válido.
#[derive(Debug)]
pub struct ErroConstantes(serde_json::Error);

impl fmt::Display for ErroConstantes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "constantes.json inválido: {}", self.0)
    }
}

impl std::error::Error for ErroConstantes {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Batalha {
    /// Força inicial da arma principal.
    #[serde(rename = "B0")]
    pub forca_inicial: f64,
    #[serde(rename = "PP")]
    pub forca_por_ponto: f64,
    /// Dano com 100% de força.
    #[serde(rename = "full")]
    pub dano_cheio: PorArma<f64>,
    /// Passos entre tiros. É `f64` porque o bônus da Névoa quebra o intervalo.
    #[serde(rename = "cd")]
    pub intervalo: PorArma<f64>,
    /// Parte do dano da bomba que atinge os vizinhos do alvo.
    #[serde(rename = "SPL")]
    pub bomba_nos_vizinhos: f64,
    #[serde(rename = "SHP")]
    pub reducao_por_ponto_de_escudo: f64,
    #[serde(rename = "df")]
    pub defletor: [f64; 3],
    #[serde(rename = "be")]
    pub superdefletor: [f64; 3],
    #[serde(rename = "ma")]
    pub arma_da_nave_mae: [f64; 3],
    #[serde(rename = "rea")]
    pub reator: [f64; 3],
    #[serde(rename = "ger")]
    pub gerador: [f64; 3],
    #[serde(rename = "ofi")]
    pub oficina: [f64; 3],
    /// Parte da vida com que a nave volta pelo Hangar.
    #[serde(rename = "ha")]
    pub hangar: [f64; 3],
    /// Passos até a nave voltar pelo Hangar.
    #[serde(rename = "HT")]
    pub espera_do_hangar: i32,
    /// Alcance dos módulos e do Superdefletor, em quadrantes.
    #[serde(rename = "AL")]
    pub alcance_dos_modulos: u8,
    /// Quanto vale o segundo módulo igual.
    #[serde(rename = "M2")]
    pub segundo_modulo: f64,
    /// Vantagem e desvantagem da arma contra a classe.
    #[serde(rename = "VAN")]
    pub vantagem: f64,
    /// Multiplicador do dano na nave-mãe exposta.
    #[serde(rename = "EXP")]
    pub dano_exposta: f64,
    #[serde(rename = "tw")]
    pub nave_mae: NaveMae,
    /// Bônus pela quantidade de naves da mesma facção, de 0 a 3 ou mais.
    #[serde(rename = "fac")]
    pub bonus_de_faccao: [f64; 4],
    /// Passos da batalha.
    #[serde(rename = "DUR")]
    pub duracao: i32,
    /// Passos até o primeiro tiro. É `f64` como o intervalo, que é somado a ele.
    #[serde(rename = "ini")]
    pub recarga_inicial: PorArma<f64>,
    /// Passos entre consertos da Oficina.
    #[serde(rename = "OFI")]
    pub intervalo_da_oficina: i32,
    /// Carga do defletor gasta por ponto de dano de míssil.
    #[serde(rename = "DM")]
    pub gasto_do_missil_no_defletor: f64,
    /// Diferença de vida das naves-mãe, em fração, até a qual o tempo esgotado
    /// se decide pelo dano nas naves.
    #[serde(rename = "DES")]
    pub desempate_por_vida: f64,
    /// Custo a mais, no Flanco, por coluna de distância até a borda.
    #[serde(rename = "FL")]
    pub peso_do_flanco: f64,
    /// Pontos de cada atributo escolhido na nave.
    #[serde(rename = "PA")]
    pub pontos_por_atributo: f64,
    #[serde(rename = "LIM")]
    pub limite_de_modulos: LimiteDeModulos,
}

/// Módulos iguais permitidos por nave-mãe.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimiteDeModulos {
    #[serde(rename = "ha")]
    pub hangar: u8,
    pub demais: u8,
}

impl LimiteDeModulos {
    pub fn do_modulo(&self, modulo: Modulo) -> u8 {
        match modulo {
            Modulo::Hangar => self.hangar,
            _ => self.demais,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NaveMae {
    #[serde(rename = "r")]
    pub alcance: u8,
    /// Passos entre avanços.
    #[serde(rename = "iv")]
    pub intervalo_de_avanco: i32,
    /// Passos entre pulsos.
    #[serde(rename = "cd")]
    pub intervalo_do_pulso: i32,
    #[serde(rename = "d")]
    pub dano_do_pulso: [f64; 3],
    #[serde(rename = "hp")]
    pub vida: [f64; 3],
    /// Passos até o primeiro pulso.
    #[serde(rename = "ini")]
    pub recarga_inicial_do_pulso: i32,
}

/// Ficha de uma nave. No arquivo é uma lista: **a ordem dos campos importa**.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct FichaNave {
    pub faccao: Faccao,
    pub movimento: Movimento,
    /// Passos entre avanços.
    pub intervalo_de_avanco: i32,
    pub alcance: u8,
    pub vida: f64,
    pub ataque: f64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Nivel {
    pub rank: u8,
    pub naves: u8,
    #[serde(rename = "enc")]
    pub encaixes: u8,
    #[serde(rename = "xp")]
    pub experiencia: u32,
}

/// Um valor para cada arma.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PorArma<T> {
    #[serde(rename = "L")]
    pub laser: T,
    #[serde(rename = "M")]
    pub missil: T,
    #[serde(rename = "B")]
    pub bomba: T,
}

impl<T> PorArma<T> {
    pub fn da(&self, arma: Arma) -> &T {
        match arma {
            Arma::Laser => &self.laser,
            Arma::Missil => &self.missil,
            Arma::Bomba => &self.bomba,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Arma {
    #[serde(rename = "L")]
    Laser,
    #[serde(rename = "M")]
    Missil,
    #[serde(rename = "B")]
    Bomba,
}

impl Arma {
    /// Na ordem da referência, que desempata a arma principal.
    pub const TODAS: [Self; 3] = [Self::Laser, Self::Missil, Self::Bomba];
}

/// Um valor para cada nave, pelo código dela.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PorNave<T> {
    pub fi: T,
    pub si: T,
    pub ni: T,
    pub fc: T,
    pub sc: T,
    pub nc: T,
    pub fa: T,
    pub sa: T,
    pub na: T,
}

impl<T> PorNave<T> {
    pub fn da(&self, nave: Nave) -> &T {
        match nave {
            Nave::Fi => &self.fi,
            Nave::Si => &self.si,
            Nave::Ni => &self.ni,
            Nave::Fc => &self.fc,
            Nave::Sc => &self.sc,
            Nave::Nc => &self.nc,
            Nave::Fa => &self.fa,
            Nave::Sa => &self.sa,
            Nave::Na => &self.na,
        }
    }
}

/// Código da nave: a primeira letra é a facção, e a segunda, a classe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Nave {
    Fi,
    Si,
    Ni,
    Fc,
    Sc,
    Nc,
    Fa,
    Sa,
    Na,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Faccao {
    #[serde(rename = "f")]
    Ferro,
    #[serde(rename = "s")]
    Solar,
    #[serde(rename = "n")]
    Nevoa,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Movimento {
    #[serde(rename = "p")]
    Passo,
    #[serde(rename = "r")]
    Reta,
    #[serde(rename = "s")]
    Salto,
    #[serde(rename = "f")]
    Flanco,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Classe {
    #[serde(rename = "i")]
    Interceptador,
    #[serde(rename = "c")]
    Cruzador,
    #[serde(rename = "a")]
    Artilheiro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum Modulo {
    #[serde(rename = "br")]
    Reator,
    #[serde(rename = "bo")]
    Oficina,
    #[serde(rename = "bg")]
    Gerador,
    #[serde(rename = "al")]
    CanhaoLaser,
    #[serde(rename = "am")]
    LancaMisseis,
    #[serde(rename = "ab")]
    LancaBombas,
    #[serde(rename = "be")]
    Superdefletor,
    #[serde(rename = "ha")]
    Hangar,
}

#[cfg(test)]
mod testes {
    use serde_json::{Value, json};

    use super::*;

    const ARQUIVO: &str = include_str!("../constantes.json");

    fn arquivo() -> Value {
        serde_json::from_str(ARQUIVO).unwrap()
    }

    fn numero(v: &Value) -> f64 {
        v.as_f64().unwrap()
    }

    fn lista(v: &Value) -> Vec<f64> {
        v.as_array().unwrap().iter().map(numero).collect()
    }

    fn por_arma(v: &Value) -> PorArma<f64> {
        PorArma {
            laser: numero(&v["L"]),
            missil: numero(&v["M"]),
            bomba: numero(&v["B"]),
        }
    }

    #[test]
    fn numeros_da_batalha_vao_para_o_campo_certo() {
        let (k, js) = (Constantes::ler(ARQUIVO).unwrap().batalha, arquivo());
        let c = &js["C"];
        assert_eq!(k.forca_inicial, numero(&c["B0"]));
        assert_eq!(k.forca_por_ponto, numero(&c["PP"]));
        assert_eq!(k.dano_cheio, por_arma(&c["full"]));
        assert_eq!(k.intervalo, por_arma(&c["cd"]));
        assert_eq!(k.bomba_nos_vizinhos, numero(&c["SPL"]));
        assert_eq!(k.reducao_por_ponto_de_escudo, numero(&c["SHP"]));
        assert_eq!(k.defletor.to_vec(), lista(&c["df"]));
        assert_eq!(k.superdefletor.to_vec(), lista(&c["be"]));
        assert_eq!(k.arma_da_nave_mae.to_vec(), lista(&c["ma"]));
        assert_eq!(k.reator.to_vec(), lista(&c["rea"]));
        assert_eq!(k.gerador.to_vec(), lista(&c["ger"]));
        assert_eq!(k.oficina.to_vec(), lista(&c["ofi"]));
        assert_eq!(k.hangar.to_vec(), lista(&c["ha"]));
        assert_eq!(f64::from(k.espera_do_hangar), numero(&c["HT"]));
        assert_eq!(f64::from(k.alcance_dos_modulos), numero(&c["AL"]));
        assert_eq!(k.segundo_modulo, numero(&c["M2"]));
        assert_eq!(k.vantagem, numero(&c["VAN"]));
        assert_eq!(k.dano_exposta, numero(&c["EXP"]));
        assert_eq!(k.bonus_de_faccao.to_vec(), lista(&c["fac"]));
        assert_eq!(f64::from(k.duracao), numero(&c["DUR"]));
        assert_eq!(k.recarga_inicial, por_arma(&c["ini"]));
        assert_eq!(f64::from(k.intervalo_da_oficina), numero(&c["OFI"]));
        assert_eq!(k.gasto_do_missil_no_defletor, numero(&c["DM"]));
        assert_eq!(k.desempate_por_vida, numero(&c["DES"]));
        assert_eq!(k.peso_do_flanco, numero(&c["FL"]));
        assert_eq!(k.pontos_por_atributo, numero(&c["PA"]));
        let limite = &k.limite_de_modulos;
        assert_eq!(f64::from(limite.hangar), numero(&c["LIM"]["ha"]));
        assert_eq!(f64::from(limite.demais), numero(&c["LIM"]["demais"]));

        let (mae, tw) = (k.nave_mae, &c["tw"]);
        assert_eq!(f64::from(mae.alcance), numero(&tw["r"]));
        assert_eq!(f64::from(mae.intervalo_de_avanco), numero(&tw["iv"]));
        assert_eq!(f64::from(mae.intervalo_do_pulso), numero(&tw["cd"]));
        assert_eq!(mae.dano_do_pulso.to_vec(), lista(&tw["d"]));
        assert_eq!(mae.vida.to_vec(), lista(&tw["hp"]));
        assert_eq!(f64::from(mae.recarga_inicial_do_pulso), numero(&tw["ini"]));
    }

    #[test]
    fn ficha_da_nave_segue_a_ordem_da_lista() {
        let (k, js) = (Constantes::ler(ARQUIVO).unwrap(), arquivo());
        let n = &k.naves;
        let fichas = [
            ("fi", &n.fi, Faccao::Ferro, Movimento::Reta),
            ("si", &n.si, Faccao::Solar, Movimento::Salto),
            ("ni", &n.ni, Faccao::Nevoa, Movimento::Flanco),
            ("fc", &n.fc, Faccao::Ferro, Movimento::Passo),
            ("sc", &n.sc, Faccao::Solar, Movimento::Reta),
            ("nc", &n.nc, Faccao::Nevoa, Movimento::Flanco),
            ("fa", &n.fa, Faccao::Ferro, Movimento::Passo),
            ("sa", &n.sa, Faccao::Solar, Movimento::Reta),
            ("na", &n.na, Faccao::Nevoa, Movimento::Salto),
        ];
        for (codigo, ficha, faccao, movimento) in fichas {
            let p = &js["P"][codigo];
            assert_eq!(ficha.faccao, faccao, "{codigo}");
            assert_eq!(ficha.movimento, movimento, "{codigo}");
            assert_eq!(
                f64::from(ficha.intervalo_de_avanco),
                numero(&p[2]),
                "{codigo}"
            );
            assert_eq!(f64::from(ficha.alcance), numero(&p[3]), "{codigo}");
            assert_eq!(ficha.vida, numero(&p[4]), "{codigo}");
            assert_eq!(ficha.ataque, numero(&p[5]), "{codigo}");
        }
    }

    #[test]
    fn classes_vantagens_e_modulos_sao_reconhecidos() {
        use Classe::{Artilheiro, Cruzador, Interceptador};
        let k = Constantes::ler(ARQUIVO).unwrap();
        let c = &k.classes;
        assert_eq!([c.fi, c.si, c.ni], [Interceptador; 3]);
        assert_eq!([c.fc, c.sc, c.nc], [Cruzador; 3]);
        assert_eq!([c.fa, c.sa, c.na], [Artilheiro; 3]);
        let armas = |p: &PorArma<Classe>| [p.laser, p.missil, p.bomba];
        assert_eq!(armas(&k.forte), [Interceptador, Cruzador, Artilheiro]);
        assert_eq!(armas(&k.fraca), [Cruzador, Artilheiro, Interceptador]);
        assert_eq!(
            k.modulos,
            [
                Modulo::Reator,
                Modulo::Oficina,
                Modulo::Gerador,
                Modulo::CanhaoLaser,
                Modulo::LancaMisseis,
                Modulo::LancaBombas,
                Modulo::Superdefletor,
                Modulo::Hangar,
            ]
        );
    }

    #[test]
    fn niveis_do_jogador_vem_do_arquivo() {
        let (k, js) = (Constantes::ler(ARQUIVO).unwrap(), arquivo());
        for (i, nivel) in k.niveis.iter().enumerate() {
            let esperado = json!({
                "rank": nivel.rank,
                "naves": nivel.naves,
                "enc": nivel.encaixes,
                "xp": nivel.experiencia,
            });
            assert_eq!(esperado, js["NIV"][i], "nível {}", i + 1);
        }
    }

    #[test]
    fn numero_novo_na_referencia_e_recusado() {
        let mut js = arquivo();
        js["C"]["NOVO"] = json!(1);
        let erro = Constantes::ler(&js.to_string()).unwrap_err();
        assert!(erro.to_string().contains("NOVO"), "{erro}");
    }

    #[test]
    fn numero_faltando_e_recusado() {
        let mut js = arquivo();
        js["C"].as_object_mut().unwrap().remove("B0");
        let erro = Constantes::ler(&js.to_string()).unwrap_err();
        assert!(erro.to_string().contains("B0"), "{erro}");
    }
}
