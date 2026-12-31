// Gera batalhas.jsonl com o motor de referência, para provar que a batalha em Rust é igual à do JavaScript.
//   node server/crates/motor/testes/gerar_batalhas.js > server/crates/motor/testes/batalhas.jsonl
// O CI gera de novo e compara. São os 200 primeiros casos do gerador, com as estatísticas que ele não grava.
// Só os 6 escritos à mão levam os eventos: a lista completa dos 5.000 casos é gerada na hora, no aceite.
const path = require("path"),
  { execFileSync } = require("child_process");
const M = require("../referencia/motor_de_batalha.js");

const CASOS = 200,
  A_MAO = 6;
const gerador = path.join(__dirname, "../referencia/gerar_casos_de_teste.js");
const linhas = execFileSync(process.execPath, [gerador, String(CASOS)], { encoding: "utf8", maxBuffer: 1 << 28 });
for (const linha of linhas.trim().split("\n")) {
  const { id, a, b, win, how, t, n, ev } = JSON.parse(linha),
    { ab, dl, held, fix, kd, sd, al, kf, tw } = M.sim(a, b);
  const caso = { id, a, b, win, how, t, n, estatisticas: { ab, dl, held, fix, kd, sd, al, kf, tw } };
  if (id < A_MAO) caso.ev = ev;
  process.stdout.write(JSON.stringify(caso) + "\n");
}
