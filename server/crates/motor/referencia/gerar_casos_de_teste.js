// GERADOR DE CASOS DE TESTE DO MOTOR. Serve para provar que o motor em Rust repete o JavaScript.
// Precisa de motor_de_batalha.js e simulador_de_equilibrio.js na mesma pasta.
//   node gerar_casos_de_teste.js constantes > constantes.json     todos os números do motor, para o Rust ler
//   node gerar_casos_de_teste.js 5000 > casos.jsonl               uma batalha por linha, cerca de 70 MB
//   node gerar_casos_de_teste.js 5000 resumo > casos.jsonl        sem a lista de eventos, cerca de 4 MB
// Cada linha: { id, nivel, a, b, win, how, t, n, soma, ev }
//   a e b são as formações na entrada do motor. win, how e t são o resultado. n é a quantidade de eventos.
//   soma é a impressão digital dos eventos: FNV-1a de 32 bits sobre o texto JSON.stringify(ev), em hexadecimal.
//   Para diferenças, compare ev item por item: os números precisam ser iguais, sem margem.
// A mesma quantidade gera sempre os mesmos casos.
const M = require("./motor_de_batalha.js"),
  S = require("./simulador_de_equilibrio.js");

const fnv = (s) => {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  return h.toString(16).padStart(8, "0");
};

// Casos escritos à mão: cada um exercita uma regra que o sorteio raramente mostra.
const mae = (lv = 1) => ({ z: 1, s: 7, p: "t", lv }),
  nave = (p, z, s, w, d = 0) => ({ z, s, p, lv: 1, a: { [w]: M.C.PA }, w, d }),
  mod = (p, lv = 1) => ({ z: -1, s: 0, p, lv });
const espelho = [mae(), nave("fc", 1, 1, "L"), nave("sa", 1, 4, "B")];
const especiais = [
  [espelho, espelho],
  [[mae()], [mae()]], // ninguém consegue ferir ninguém: 60 segundos e empate
  [[mae(), mod("al")], [mae()]], // só uma nave-mãe armada
  [
    [mae(), nave("fc", 1, 1, "L"), mod("ha", 3)],
    [mae(), nave("fi", 1, 1, "M"), mod("ha")],
  ], // Hangar dos dois lados
  [
    [mae(), nave("si", 0, 0, "M", 1), mod("be"), mod("be")],
    [mae(), nave("na", 2, 8, "M", 1), mod("br"), mod("br")],
  ], // defletor, Superdefletor e módulo repetido
  [
    [mae(3), nave("ni", 1, 1, "L"), nave("nc", 1, 0, "M"), nave("na", 1, 8, "B")],
    [mae(3), nave("fi", 1, 1, "L"), nave("fc", 1, 0, "M"), nave("fa", 1, 8, "B")],
  ], // facções completas: ritmo da Névoa contra a redução Ferro
];

const arg = process.argv[2] || "100",
  resumo = process.argv[3] === "resumo";
if (arg === "constantes") {
  const { C, P, CLASSE, FORTE, FRACA, MOD, NIV } = M;
  process.stdout.write(JSON.stringify({ C, P, CLASSE, FORTE, FRACA, MOD, NIV }, null, 2) + "\n");
} else {
  S.semente(20261230);
  for (let id = 0; id < +arg; id++) {
    let nivel = 0,
      a,
      b;
    if (id < especiais.length) [a, b] = especiais[id];
    else {
      nivel = 1 + (id % 9);
      a = S.time(nivel, () => S.pk([1, 2, 3]));
      b = S.time(nivel, () => S.pk([1, 2, 3]));
    }
    const r = M.sim(a, b),
      t = JSON.stringify(r.ev),
      o = { id, nivel, a, b, win: r.win, how: r.how, t: r.t, n: r.ev.length, soma: fnv(t) };
    if (!resumo) o.ev = r.ev;
    process.stdout.write(JSON.stringify(o) + "\n");
  }
}
