// Gera mapa.json com o motor de referência, para provar que o mapa em Rust é igual ao do JavaScript.
//   node server/crates/motor/testes/gerar_mapa.js > server/crates/motor/testes/mapa.json
// O CI gera de novo e compara. Uma linha por quadrante, na ordem da célula.
const M = require("../../../../doc_dev/planejamento_inicial/referencia/motor_de_batalha.js");

const celulas = [...Array(M.T).keys()],
  livre = () => true;
const tabelas = {
  distancias: (a) => celulas.map((b) => M.D(a, b)),
  vizinhos: (a) => M.moves(a, "p", livre),
  a_dois: (a) => celulas.filter((b) => M.D(a, b) === 2),
  // Movimento em reta com tudo livre: em cada direção, o segundo quadrante (se existe) e depois o vizinho.
  retas: (a) => M.moves(a, "r", livre),
};
const texto = Object.entries(tabelas).map(
  ([nome, f]) => `"${nome}": [\n${celulas.map((a) => JSON.stringify(f(a))).join(",\n")}\n]`,
);
process.stdout.write(`{\n${texto.join(",\n")}\n}\n`);
