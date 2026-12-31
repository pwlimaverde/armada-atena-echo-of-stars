// Vida cheia e vida final de cada peça das 200 lutas gravadas, na numeração dos eventos.
//   node server/crates/servidor_minimo/testes/gerar_vidas.js > server/crates/servidor_minimo/testes/vidas.jsonl
// A vida final é a do último evento de dano, conserto ou volta da peça. A da nave-mãe e a
// quantidade de naves vivas são conferidas com o que o motor de referência calcula por dentro.
const fs = require("fs"),
  path = require("path"),
  assert = require("assert");
const raiz = path.join(__dirname, "../../../.."),
  M = require(path.join(raiz, "server/crates/motor/referencia/motor_de_batalha.js")),
  casos = path.join(raiz, "doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl");

for (const linha of fs.readFileSync(casos, "utf8").trim().split(/\r?\n/)) {
  const { id, a, b, ev } = JSON.parse(linha);
  const pecas = [a, b].flatMap((time, lado) =>
    time.filter((x) => !M.MOD.includes(x.p)).map((x) => ({ lado, mae: x.p === "t", vida: x.p === "t" ? M.C.tw.hp[x.lv - 1] : M.P[x.p][4] })),
  );
  const cheias = pecas.map((x) => x.vida),
    finais = [...cheias];
  for (const [, tipo, peca, valor] of ev) if ("dhr".includes(tipo)) finais[peca] = valor;

  const r = M.sim(a, b);
  for (const lado of [0, 1]) {
    const mae = pecas.findIndex((x) => x.mae && x.lado === lado);
    assert.strictEqual(finais[mae] / cheias[mae], r.kf[lado], `caso ${id}: nave-mãe`);
    const vivas = pecas.filter((x, i) => !x.mae && x.lado === lado && finais[i] > 0).length;
    assert.strictEqual(vivas, r.al[lado], `caso ${id}: naves vivas`);
  }
  process.stdout.write(JSON.stringify({ id, cheias, finais }) + "\n");
}
