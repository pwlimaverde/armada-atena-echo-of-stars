// Gera caminhos.json com o motor de referência: 10.000 situações sorteadas e o primeiro passo de cada uma.
//   node server/crates/motor/testes/gerar_caminhos.js > server/crates/motor/testes/caminhos.json
// O CI gera de novo e compara. O sorteio tem semente fixa: a saída é sempre a mesma.
//
// Situação: [célula, movimento, lado, alcance, [rivais], [outras peças], primeiro passo, [movimentos]]
//   Primeiro passo -1: não há caminho. Os movimentos vêm na ordem do JavaScript, só nas primeiras 1.000.
const fs = require("fs"),
  path = require("path");

const arquivo = path.join(
  __dirname,
  "../../../../doc_dev/planejamento_inicial/referencia/motor_de_batalha.js",
);
const fonte = fs.readFileSync(arquivo, "utf8");
// "path" não é exportada, e a referência não se edita: o texto dela é executado com uma exportação a mais.
const modulo = { exports: {} };
new Function("module", `${fonte}\nmodule.exports.path = path;`)(modulo);
const M = modulo.exports;

// Números escritos dentro de "path", que não estão em constantes.json.
const numero = (nome, padrao) => {
  const achado = fonte.match(padrao);
  if (!achado) throw new Error(`${nome} não encontrado em motor_de_batalha.js`);
  return Number(achado[1]);
};
const numeros = {
  peso_do_flanco: numero("peso do Flanco", /edge\(n % N\) \* ([\d.]+)/),
  folga: numero("folga", /k < g\[n\] - ([\d.e-]+)/),
};

let estado = 20261231;
const sortear = (n) => {
  // mulberry32
  estado = (estado + 0x6d2b79f5) | 0;
  let x = Math.imul(estado ^ (estado >>> 15), 1 | estado);
  x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
  return ((x ^ (x >>> 14)) >>> 0) % n;
};

const MOVIMENTOS = ["p", "r", "s", "f"];
const linhas = [];
for (let i = 0; i < 10000; i++) {
  const mv = MOVIMENTOS[i % 4],
    lado = (i >> 2) % 2,
    alcance = 1 + sortear(4),
    // Uma em cada quatro situações tem o mapa cheio, para bloquear e desviar caminhos.
    pecas = i % 32 < 24 ? 2 + sortear(11) : 40 + sortear(100);
  const celulas = new Set();
  while (celulas.size < pecas) celulas.add(sortear(M.T));
  const [c, ...outras] = celulas,
    rivais = outras.splice(0, 1 + sortear(Math.min(6, outras.length)));
  const ocupadas = new Set(celulas),
    livre = (x) => !ocupadas.has(x);
  const alvos = new Uint8Array(M.T);
  for (let x = 0; x < M.T; x++) alvos[x] = rivais.some((r) => M.D(x, r) <= alcance) ? 1 : 0;
  const passo = M.path(c, mv, livre, alvos, lado),
    movimentos = i < 1000 ? M.moves(c, mv, livre) : [];
  linhas.push(JSON.stringify([c, mv, lado, alcance, rivais, outras, passo, movimentos]));
}
process.stdout.write(
  `{\n"numeros": ${JSON.stringify(numeros)},\n"situacoes": [\n${linhas.join(",\n")}\n]\n}\n`,
);
