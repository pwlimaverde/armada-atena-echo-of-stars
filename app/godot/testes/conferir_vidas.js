// Compara a vida e os eventos desenhados pelo Godot com os do arquivo, sem margem.
// Uso: node conferir_vidas.js <saída do conferir_luta> <vidas.jsonl> <quantas lutas>
'use strict';
const fs = require('fs');
const path = require('path');

const GRAVADAS = path.join(__dirname, '../../../doc_dev/planejamento_inicial/motor/testes/casos_200.jsonl');
const MODULOS = ['be', 'br', 'bo', 'bg', 'ha', 'al', 'am', 'ab'];
const DISPAROS = { L: 's_laser', M: 's_missil', B: 's_bomba', T: 's_pulso' };

const lerLinhas = (arquivo) => fs.readFileSync(arquivo, 'utf8').trim().split('\n').map((linha) => JSON.parse(linha));

// Os mesmos nomes de testes/conferir_luta.gd.
function contarEventos({ a, b, ev }) {
  const quantos = {};
  const contar = (nome) => { quantos[nome] = (quantos[nome] ?? 0) + 1; };
  const lados = [a, b].flatMap((time, lado) => time.filter(({ p }) => !MODULOS.includes(p)).map(({ p }) => (p === 't' ? null : lado)));
  const naves = [0, 1].map((lado) => lados.filter((de) => de === lado).length);
  for (const [, tipo, peca, valor, arma] of ev) {
    if (tipo === 's') contar(DISPAROS[arma]);
    else if (tipo === 'e' && valor === 0) contar('e_quebrado');
    else contar(tipo);
    if (tipo === 'x' && lados[peca] !== null && --naves[lados[peca]] === 0) contar('exposta');
  }
  return quantos;
}

const emOrdem = (quantos) => JSON.stringify(Object.entries(quantos).sort());

const [saida, arquivo, quantas] = process.argv.slice(2);
const esperadas = new Map(lerLinhas(arquivo).map((vidas) => [vidas.id, vidas.finais]));
const gravadas = lerLinhas(GRAVADAS);
const texto = fs.readFileSync(saida, 'utf8');
const desenhadas = [...texto.matchAll(/^CASO (\d+) ([0-9a-f]+)\s*$/gm)];
const eventos = new Map([...texto.matchAll(/^EVENTOS (\d+) (\{.*\})\s*$/gm)].map(([, caso, json]) => [caso, JSON.parse(json)]));
if (desenhadas.length !== Number(quantas)) {
  throw new Error(`esperava ${quantas} lutas e vieram ${desenhadas.length}`);
}
for (const [, caso, hexadecimal] of desenhadas) {
  const bytes = Buffer.from(hexadecimal, 'hex');
  const vidas = Array.from({ length: bytes.length / 8 }, (_, i) => bytes.readDoubleLE(i * 8));
  const finais = esperadas.get(Number(caso));
  if (vidas.length !== finais.length || vidas.some((vida, i) => vida !== finais[i])) {
    throw new Error(`caso ${caso}: desenhou ${vidas} e o arquivo tem ${finais}`);
  }
  const desenhados = emOrdem(eventos.get(caso) ?? {});
  const doArquivo = emOrdem(contarEventos(gravadas[Number(caso)]));
  if (desenhados !== doArquivo) {
    throw new Error(`caso ${caso}: desenhou os eventos ${desenhados} e o arquivo tem ${doArquivo}`);
  }
  console.log(`caso ${caso}: ${vidas.length} peças, vidas desenhadas iguais às do arquivo: ${vidas.join(' ')}`);
  console.log(`caso ${caso}: eventos desenhados, na quantidade do arquivo: ${desenhados}`);
}
