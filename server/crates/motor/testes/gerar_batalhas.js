// Gera batalhas.jsonl com o motor de referência, para provar que a batalha em Rust é igual à do JavaScript.
//   node server/crates/motor/testes/gerar_batalhas.js > server/crates/motor/testes/batalhas.jsonl
// O CI gera de novo e compara. São os 200 primeiros casos do gerador, com as estatísticas que ele não grava,
// e os 4 ramos raros abaixo, que os 5.000 casos do aceite não exercitam.
// Levam os eventos só os 6 primeiros, escritos à mão, e os ramos raros: a lista dos 5.000 é gerada no aceite.
const fs = require("fs"),
  path = require("path"),
  { execFileSync } = require("child_process");
const MOTOR = path.join(__dirname, "../referencia/motor_de_batalha.js"),
  GERADOR = path.join(__dirname, "../referencia/gerar_casos_de_teste.js"),
  M = require(MOTOR);

const CASOS = 200,
  A_MAO = 6;

const mae = (lv = 1) => ({ z: 1, s: 7, p: "t", lv }),
  nave = (p, z, s, w, d = 0) => ({ z, s, p, lv: 1, a: { [w]: M.C.PA }, w, d }),
  mod = (p, lv = 1) => ({ z: -1, s: 0, p, lv });

// Formações achadas por busca e reduzidas. Algumas passam do limite de montagem, que o motor não confere.
// troca: o trecho da referência que decide o ramo e uma versão errada dele. Se a luta não muda com a versão
// errada, o caso deixou de exercitar o ramo, e o gerador falha.
const raros = [
  {
    ramo: "empate de alvo com a mesma distância e a mesma vida",
    troca: ["v.hp < b.hp", "v.hp <= b.hp"],
    a: [mae()],
    b: [mae(), nave("fa", 1, 4, "M"), nave("fa", 1, 0, "M")],
  },
  {
    ramo: "volta ao Passo quando não há caminho com o movimento da nave",
    troca: ['if (to < 0) to = path(u.c, "p", free, o, u.side);', ""],
    a: [
      mae(),
      nave("fa", 2, 6, "B", 3),
      nave("na", 1, 4, "M"),
      nave("ni", 2, 1, "M"),
      nave("fi", 0, 3, "M", 3),
      nave("sa", 0, 2, "L", 3),
      nave("nc", 1, 8, "M"),
      nave("fi", 1, 3, "M", 1),
      nave("sa", 0, 0, "B"),
      nave("sc", 0, 5, "L"),
      nave("sc", 0, 8, "L", 2),
    ],
    b: [
      mae(),
      nave("si", 2, 6, "L"),
      nave("si", 2, 3, "L"),
      nave("si", 1, 4, "L"),
      nave("si", 2, 8, "B"),
      nave("si", 2, 7, "B"),
      nave("si", 1, 0, "L"),
      nave("si", 0, 8, "B"),
      nave("si", 2, 0, "L"),
      nave("si", 1, 5, "L"),
      nave("si", 2, 4, "L"),
      nave("si", 1, 1, "L"),
      nave("si", 0, 3, "M"),
      nave("si", 2, 1, "M"),
      nave("si", 0, 1, "M"),
      nave("si", 1, 6, "L"),
      nave("si", 1, 3, "L"),
      nave("si", 1, 2, "L"),
      nave("si", 0, 4, "M"),
      nave("si", 2, 2, "M"),
      nave("si", 0, 0, "M"),
      nave("si", 0, 6, "B"),
    ],
  },
  {
    ramo: "nave-mãe destruída no último passo",
    troca: ["t <= C.DUR; t++", "t < C.DUR; t++"],
    a: [mae(3), nave("fc", 0, 7, "L", 1), mod("ab"), mod("bg")],
    b: [mae(2), nave("fc", 2, 0, "B", 1), mod("am", 2)],
  },
  {
    ramo: "volta pelo Hangar com todos os vizinhos da nave-mãe ocupados",
    troca: ["u.c = l[0];", "u.c = D(l[0], m.c) > 1 ? m.c - W : l[0];"],
    a: [
      mae(),
      nave("sa", 1, 4, "B"),
      nave("na", 1, 6, "M"),
      nave("sa", 1, 8, "M"),
      nave("na", 0, 7, "B"),
      nave("fa", 2, 7, "B"),
      nave("sa", 1, 1, "B"),
      mod("ha"),
    ],
    b: [mae(), nave("fi", 2, 1, "M"), nave("sc", 1, 2, "L"), nave("si", 2, 4, "M")],
  },
];

const fonte = fs.readFileSync(MOTOR, "utf8");
function motorComTroca([certo, errado]) {
  if (fonte.split(certo).length !== 2) throw new Error(`a referência não tem mais um só trecho: ${certo}`);
  const modulo = { exports: {} };
  new Function("module", fonte.replace(certo, () => errado))(modulo);
  return modulo.exports;
}

function escrever(id, a, b, comEventos) {
  const { win, how, t, ev, ab, dl, held, fix, kd, sd, al, kf, tw } = M.sim(a, b);
  const caso = { id, a, b, win, how, t, n: ev.length, estatisticas: { ab, dl, held, fix, kd, sd, al, kf, tw } };
  if (comEventos) caso.ev = ev;
  process.stdout.write(JSON.stringify(caso) + "\n");
}

const linhas = execFileSync(process.execPath, [GERADOR, String(CASOS)], { encoding: "utf8", maxBuffer: 1 << 28 });
for (const linha of linhas.trim().split("\n")) {
  const { id, a, b } = JSON.parse(linha);
  escrever(id, a, b, id < A_MAO);
}
raros.forEach(({ ramo, troca, a, b }, i) => {
  const luta = (motor) => {
    const { win, how, t, ev } = motor.sim(a, b);
    return JSON.stringify([win, how, t, ev]);
  };
  if (luta(M) === luta(motorComTroca(troca))) throw new Error(`o caso não exercita o ramo: ${ramo}`);
  escrever(CASOS + i, a, b, true);
});
