// Compara a vida desenhada pelo Godot com a do arquivo, sem margem.
// Uso: node conferir_vidas.js <saída do conferir_luta> <vidas.jsonl> <quantas lutas>
'use strict';
const fs = require('fs');

const [saida, arquivo, quantas] = process.argv.slice(2);
const esperadas = new Map(
  fs.readFileSync(arquivo, 'utf8').trim().split('\n').map((linha) => {
    const vidas = JSON.parse(linha);
    return [vidas.id, vidas.finais];
  }),
);
const desenhadas = [...fs.readFileSync(saida, 'utf8').matchAll(/^CASO (\d+) ([0-9a-f]+)\s*$/gm)];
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
  console.log(`caso ${caso}: ${vidas.length} peças, vidas desenhadas iguais às do arquivo: ${vidas.join(' ')}`);
}
