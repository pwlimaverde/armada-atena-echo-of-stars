// Gera os times do computador a partir do protótipo 12, que traz as sementes, a pontuação medida e a regra da frota.
//   cd server/crates/api
//   node testes/gerar_times_do_computador.js migracao > migracoes/0002_times_do_computador.sql
//   node testes/gerar_times_do_computador.js nomes > migracoes/0003_nomes_dos_times.sql
//   node testes/gerar_times_do_computador.js frotas > testes/frotas_do_computador.jsonl
// O CI gera de novo e compara. Migração já aplicada não muda: times novos pedem outra migração.
const fs = require("fs"),
  path = require("path");
const M = require("../../motor/referencia/motor_de_batalha.js");

const prototipo = path.join(
  __dirname,
  "../../../../doc_dev/planejamento_inicial/referencia/prototipo_12.html",
);
const html = fs.readFileSync(prototipo, "utf8").replace(/\r/g, "");

// Copia uma declaração do protótipo, do começo da linha até o fim indicado.
const trecho = (inicio, fim) => {
  const de = html.indexOf(`\n${inicio}`),
    ate = html.indexOf(fim, de);
  if (de < 0 || ate < 0) throw new Error(`não achei "${inicio}" no protótipo`);
  return html.slice(de, ate + fim.length);
};
const { SEM, frota } = new Function(
  "{ NIV, SH, MOD, lim }",
  `${trecho("const SEM=", "]]];")}${trecho("const frota=", "]};")}\nreturn { SEM, frota };`,
)(M);

const migracao = () => {
  const linhas = SEM.flatMap((times, i) =>
    times.map(([semente, pontos]) => `  (${i + 1}, ${semente}, ${pontos})`),
  );
  return `-- Gerada por testes/gerar_times_do_computador.js, com as sementes e os pontos do protótipo 12. Não edite.
INSERT INTO time_computador (nivel, semente, pontos) VALUES
${linhas.join(",\n")};
`;
};

// Uma frota por time. O nível médio pedido vai de 1 a 3, de 0,1 em 0,1, e recomeça.
const frotas = () =>
  SEM.flatMap((times, i) => times.map(([semente]) => ({ nivel: i + 1, semente })))
    .map(({ nivel, semente }, i) => {
      const medio = (10 + (i % 21)) / 10;
      return JSON.stringify({ nivel, semente, medio, time: frota(nivel, semente, medio) }) + "\n";
    })
    .join("");

// Nome e tema de cada time, como `robo` no protótipo.
const { nomeR, THK } = new Function(
  `${trecho("const NA=", ";")}${trecho("const THK=", ";")}\nreturn { nomeR, THK };`,
)();
const nomes = () => {
  const linhas = SEM.flatMap((times, i) =>
    times.map(([semente]) => `  (${i + 1}, ${semente}, '${nomeR(semente)}', '${THK[semente % 3]}')`),
  );
  return `-- Gerada por testes/gerar_times_do_computador.js, com os nomes e os temas do protótipo 12. Não edite.
ALTER TABLE time_computador ADD COLUMN apelido text, ADD COLUMN tema text;
UPDATE time_computador t SET apelido = v.apelido, tema = v.tema
FROM (VALUES
${linhas.join(",\n")}
) AS v (nivel, semente, apelido, tema)
WHERE t.nivel = v.nivel AND t.semente = v.semente;
ALTER TABLE time_computador ALTER COLUMN apelido SET NOT NULL, ALTER COLUMN tema SET NOT NULL;
`;
};

const saida = { migracao, nomes, frotas }[process.argv[2]];
if (!saida) throw new Error("diga o que gerar: migracao, nomes ou frotas");
process.stdout.write(saida());
