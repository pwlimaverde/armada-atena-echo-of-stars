// Compara os números da Arena e do treino, em regras.json, com os do protótipo 12.
//   node server/crates/api/testes/conferir_regras.js
const assert = require("assert"),
  fs = require("fs"),
  path = require("path");
const prototipo = path.join(
  __dirname,
  "../../../../doc_dev/planejamento_inicial/referencia/prototipo_12.html",
);
const html = fs.readFileSync(prototipo, "utf8");
const { arena, treino, lutas_com_premio_por_dia } = require("../regras.json");

const achar = (expressao) => {
  const achado = html.match(expressao);
  if (!achado) throw new Error(`não achei ${expressao} no protótipo`);
  return achado.slice(1).map(Number);
};
const conferir = (nome, expressao, nosso) =>
  assert.deepStrictEqual(nosso, achar(expressao), nome);

const forcas = [treino.facil, treino.parecido, treino.dificil];
const { vitoria, derrota_ou_empate: resto, pontuacao, dias_sem_repetir_rival } = arena;
conferir("prazo e limite", /const DIAS=(\d+),LUTAS=(\d+)/, [
  dias_sem_repetir_rival,
  lutas_com_premio_por_dia,
]);
conferir("prêmio", /G\.vit\+\+;dar\(w===0\?(\d+):(\d+),w===0\?(\d+):(\d+)\)/, [
  vitoria.xp,
  resto.xp,
  vitoria.moedas,
  resto.moedas,
]);
conferir("pontos por luta", /G\.sc\+=w===0\?(\d+):w===1\?-(\d+):0/, [
  pontuacao.por_luta,
  pontuacao.por_luta,
]);
conferir("pontos no nível 9", /\(res\.R\.sc-G\.sc\)\/(\d+)\)\);G\.sc=Math\.round\(G\.sc\+(\d+)\*/, [
  pontuacao.escala_no_nivel_9,
  pontuacao.peso_no_nivel_9,
]);
conferir("pontos ao subir de nível", /res\.up=n;G\.sc=(\d+)/, [pontuacao.inicial]);
conferir(
  "posições do treino",
  /i=\[(\d+),(\d+),(\d+)\]\[d\]/,
  forcas.map((x) => x.posicao),
);
conferir(
  "nível médio do treino",
  /medio\(\)\+\[(-?[\d.]+),(-?[\d.]+),(-?[\d.]+)\]\[d\]/,
  forcas.map((x) => x.diferenca_de_nivel_medio),
);
conferir("rodízio do treino", /\(G\.trn\*(\d+)\)%(\d+)-(\d+)/, [
  treino.rodizio.salto,
  treino.rodizio.posicoes,
  treino.rodizio.recuo,
]);
// Este só está no texto da especificação.
const texto = fs.readFileSync(
  path.join(__dirname, "../../../../doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md"),
  "utf8",
);
const [, decimo] = texto.match(/um time do computador, com peças de nível médio a até (\d,\d)/);
assert.strictEqual(arena.diferenca_de_nivel_medio, Number(decimo.replace(",", ".")));
console.log("regras.json confere com o protótipo e a especificação");
