// Compara com o protótipo 12 os números da Arena e do treino e os nomes dos rivais, em regras.json, e a
// Academia e a campanha, em dados/campanha_e_academia.json.
//   node server/crates/api/testes/conferir_regras.js
const assert = require("assert"),
  fs = require("fs"),
  path = require("path");
const prototipo = path.join(
  __dirname,
  "../../../../doc_dev/planejamento_inicial/referencia/prototipo_12.html",
);
const html = fs.readFileSync(prototipo, "utf8");
const { arena, treino, lutas_com_premio_por_dia, rivais_do_conteudo } = require("../regras.json");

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
const nomes = html.match(
  /nome:m===17\?'(.+?)':m%2\?'(.+?)':'(.+?)',tema:TCAP/,
);
const daLicao = html.match(/nome:licao\?'(.+?)':'(.+?)',tema:'(.+?)'/);
assert.deepStrictEqual(rivais_do_conteudo, {
  primeira_licao: daLicao[2],
  licao: daLicao[1],
  tema_da_licao: daLicao[3],
  patrulha: nomes[3],
  guardiao: nomes[2],
  eco: nomes[1],
});

// Academia e campanha: textos, frotas e prêmios.
const declaracoes = html.slice(html.indexOf("\nconst FAROL="), html.indexOf("\nconst PXP="));
const { FAROL, CAP, TCAP, PROLOGO, MIS, LIC, FLIC, FMIS } = new Function(
  `${declaracoes}\nreturn { FAROL, CAP, TCAP, PROLOGO, MIS, LIC, FLIC, FMIS };`,
)();
const [xp, moedas] = html
  .match(/const PXP=(\[.+?\]),PCO=(\[.+?\]),PLIC=/)
  .slice(1)
  .map((lista) => JSON.parse(lista));
const [premioDaLicao] = achar(/,PLIC=(\d+)/);
const conteudo = require("../dados/campanha_e_academia.json");
assert.deepStrictEqual(conteudo.farois, FAROL);
assert.deepStrictEqual(conteudo.prologo, PROLOGO);
assert.deepStrictEqual(
  conteudo.capitulos,
  CAP.map((nome, i) => ({ nome, rank: i, tema: TCAP[i], xp: xp[i], moedas: moedas[i] })),
);
assert.deepStrictEqual(
  conteudo.licoes,
  LIC.map((l, i) => ({
    n: i + 1,
    titulo: l.t,
    situacao: l.x,
    explicacao: l.c,
    xp: premioDaLicao,
    moedas: premioDaLicao,
    opcoes: l.o.map((texto, j) => ({ texto, frota: FLIC[i].op[j] })),
    rival: FLIC[i].E,
  })),
);
assert.deepStrictEqual(
  conteudo.missoes,
  MIS.map(([titulo, historia, dica], i) => ({
    n: i + 1,
    farol: Math.floor(i / 2) + 1,
    nivel_minimo: Math.floor(i / 2) + 1,
    titulo,
    historia,
    dica,
    frota: FMIS[i] ?? null,
  })),
);
// Este só está no texto da especificação.
const texto = fs.readFileSync(
  path.join(__dirname, "../../../../doc_dev/planejamento_inicial/docs/4_especificacao_tecnica.md"),
  "utf8",
);
const [, decimo] = texto.match(/um time do computador, com peças de nível médio a até (\d,\d)/);
assert.strictEqual(arena.diferenca_de_nivel_medio, Number(decimo.replace(",", ".")));
console.log("regras.json e a campanha conferem com o protótipo e a especificação");
