// Gera os sons do jogo em app/godot/sons. São próprios, feitos só por conta: nada gravado nem baixado.
// Uso, na raiz do repositório: node app/ferramentas/gerar_sons.js
// Sempre o mesmo resultado; o CI confere que os arquivos versionados são os deste programa.
const fs = require("fs");
const path = require("path");

const PASTA = path.join(__dirname, "../godot/sons");
const TAXA = 22050;

const onda = (fase) => Math.sin(2 * Math.PI * fase);
const queda = (t, rapidez) => Math.exp(-t * rapidez);

// Sequência fixa, para o arquivo não mudar a cada vez.
function ruido(semente) {
  let estado = semente;
  return () => {
    estado = (Math.imul(estado, 1664525) + 1013904223) >>> 0;
    return estado / 2 ** 31 - 1;
  };
}

// `corte` de 0 a 1: menor, mais grave.
function filtrar(fonte, corte) {
  let valor = 0;
  return (t) => (valor += (fonte() - valor) * (typeof corte === "function" ? corte(t) : corte));
}

// Soma a fase, para a frequência poder mudar sem estalo.
function deslizar(frequencia, forma = onda) {
  let fase = 0;
  return (t) => forma((fase += frequencia(t) / TAXA));
}

function notas(lista, duracao, rapidez) {
  return (t) =>
    lista.reduce((soma, frequencia, numero) => {
      const desde = t - numero * duracao;
      if (desde < 0) return soma;
      const ataque = Math.min(1, desde / 0.01);
      return soma + (onda(frequencia * desde) + 0.3 * onda(2 * frequencia * desde)) * ataque * queda(desde, rapidez);
    }, 0);
}

function sons() {
  const laser = deslizar((t) => 280 + 1500 * queda(t, 16), (fase) => onda(fase) + 0.3 * onda(3 * fase));
  const sopro = filtrar(ruido(11), (t) => 0.05 + 0.35 * Math.min(1, t / 0.2));
  const motor = deslizar((t) => 90 + 160 * t);
  const grave = deslizar((t) => 45 + 130 * queda(t, 8));
  const baque = filtrar(ruido(23), 0.12);
  const pulso = deslizar((t) => 260 + 700 * t);
  const golpe = filtrar(ruido(37), 0.35);
  const caco = ruido(41);
  const estouro = filtrar(ruido(53), (t) => 0.02 + 0.4 * queda(t, 7));
  const tremor = deslizar((t) => 38 + 70 * queda(t, 6));
  const colapso = filtrar(ruido(67), (t) => 0.015 + 0.5 * queda(t, 4));
  const abalo = deslizar((t) => 30 + 80 * queda(t, 3));
  const volta = deslizar((t) => 180 + 620 * t * t);
  return {
    laser: [0.24, (t) => laser(t) * queda(t, 14)],
    missil: [0.5, (t) => (sopro(t) * 1.6 + 0.4 * motor(t)) * queda(t, 6)],
    bomba: [0.6, (t) => (grave(t) + 0.8 * baque(t)) * queda(t, 6)],
    pulso: [0.45, (t) => pulso(t) * (0.6 + 0.4 * onda(18 * t)) * queda(t, 6)],
    dano: [0.18, (t) => (golpe(t) + 0.5 * onda(140 * t)) * queda(t, 24)],
    conserto: [0.45, notas([659.25, 987.77], 0.09, 12)],
    escudo: [0.35, (t) => (onda(523.25 * t) + 0.6 * onda(786 * t) + 0.3 * onda(1318 * t)) * queda(t, 12)],
    escudo_quebrado: [0.5, (t) => (0.5 * caco() * queda(t, 18) + onda(1870 * t) * queda(t, 12) + 0.7 * onda(2790 * t) * queda(t, 9)) * 0.8],
    queda: [0.9, (t) => (1.8 * estouro(t) + tremor(t)) * queda(t, 4.5)],
    destruicao: [1.5, (t) => (2 * colapso(t) + abalo(t)) * queda(t, 2.8)],
    volta: [0.7, (t) => volta(t) * Math.sin((Math.PI * t) / 0.7)],
    exposta: [0.8, (t) => onda((t % 0.4 < 0.2 ? 740 : 554) * t) * 0.8 * Math.min(1, (0.2 - (t % 0.2)) / 0.02)],
    toque: [0.1, (t) => onda(880 * t) * queda(t, 50)],
    vitoria: [1.9, notas([392, 523.25, 659.25, 783.99, 1046.5], 0.15, 3)],
    derrota: [1.9, notas([392, 349.23, 311.13, 196], 0.24, 3)],
    empate: [1.2, notas([392, 440, 392], 0.2, 4)],
    // Cada frequência dá voltas inteiras nos 16 s: o fim emenda no começo.
    fundo: [16, (t) => {
      const vai_e_vem = (voltas, inicio) => 0.55 + 0.45 * onda((voltas * t) / 16 + inicio);
      return (
        onda(55 * t) + 0.7 * onda(82.5 * t) * vai_e_vem(1, 0) + 0.45 * onda(110.125 * t) * vai_e_vem(2, 0.3) +
        0.3 * onda(164.8125 * t) * vai_e_vem(1, 0.6) + 0.16 * onda(246.9375 * t) * vai_e_vem(3, 0.1)
      );
    }, true],
  };
}

// WAV de 16 bits em um canal, com o pico sempre na mesma altura.
function escrever(nome, [segundos, amostra, emenda]) {
  const total = Math.round(segundos * TAXA);
  const valores = Array.from({ length: total }, (_, numero) => amostra(numero / TAXA));
  const pico = valores.reduce((maior, valor) => Math.max(maior, Math.abs(valor)), 0);
  const dados = Buffer.alloc(44 + total * 2);
  dados.write("RIFF", 0);
  dados.writeUInt32LE(36 + total * 2, 4);
  dados.write("WAVEfmt ", 8);
  dados.writeUInt32LE(16, 16);
  dados.writeUInt16LE(1, 20);
  dados.writeUInt16LE(1, 22);
  dados.writeUInt32LE(TAXA, 24);
  dados.writeUInt32LE(TAXA * 2, 28);
  dados.writeUInt16LE(2, 32);
  dados.writeUInt16LE(16, 34);
  dados.write("data", 36);
  dados.writeUInt32LE(total * 2, 40);
  valores.forEach((valor, numero) => {
    // Começo e fim em zero, para não estalar.
    const borda = emenda ? 1 : Math.min(1, numero / 40, (total - 1 - numero) / 400);
    dados.writeInt16LE(Math.round((valor / pico) * borda * 0.85 * 32767), 44 + numero * 2);
  });
  fs.writeFileSync(path.join(PASTA, `${nome}.wav`), dados);
}

fs.mkdirSync(PASTA, { recursive: true });
for (const [nome, som] of Object.entries(sons())) escrever(nome, som);
