// Junta os avisos do Godot e das bibliotecas em Rust que vão no jogo instalado.
// Uso, com as dependências já baixadas: node juntar_licencas.js <alvo do Rust> <LICENSE.txt e COPYRIGHT.txt do Godot...> > Licencas.txt
const { execFileSync } = require("node:child_process");
const fs = require("node:fs");
const path = require("node:path");

const [alvo, ...avisosDoGodot] = process.argv.slice(2);
const dados = JSON.parse(
  execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--filter-platform", alvo], {
    cwd: path.join(__dirname, "../rust"),
    maxBuffer: 1 << 28,
  }),
);
const pacotes = new Map(dados.packages.map((pacote) => [pacote.id, pacote]));
const ligacoes = new Map(dados.resolve.nodes.map((no) => [no.id, no.deps]));

// Só o que entra na DLL: dependência de teste ou de compilação fica de fora.
const usados = new Set();
const fila = [dados.packages.find((pacote) => pacote.name === "cliente_godot").id];
while (fila.length > 0) {
  const id = fila.pop();
  if (usados.has(id)) continue;
  usados.add(id);
  for (const { pkg, dep_kinds } of ligacoes.get(id)) {
    if (dep_kinds.some(({ kind }) => kind === null)) fila.push(pkg);
  }
}

const partes = avisosDoGodot.map((arquivo) => ["Godot Engine", fs.readFileSync(arquivo, "utf8")]);

// A biblioteca padrão também vai dentro da DLL. O aviso dela vem com o compilador, em HTML.
const compilador = execFileSync("rustc", ["--print", "sysroot"], { cwd: path.join(__dirname, "../rust"), encoding: "utf8" }).trim();
const avisoDoRust = fs
  .readFileSync(path.join(compilador, "share/doc/rust/COPYRIGHT-library.html"), "utf8")
  .replace(/<(head|style)\b.*?<\/\1>/gs, "")
  .replace(/<[^>]+>/g, "")
  .replace(/&#(x?)([0-9a-f]+);/gi, (_, hexa, numero) => String.fromCodePoint(parseInt(numero, hexa ? 16 : 10)))
  .replace(/&(lt|gt|quot|apos|nbsp|copy);/g, (_, nome) => ({ lt: "<", gt: ">", quot: '"', apos: "'", nbsp: " ", copy: "©" })[nome])
  .replace(/&amp;/g, "&")
  .replace(/(\r?\n[ \t]*){3,}/g, "\n\n");
if (!avisoDoRust.includes("Permission is hereby granted")) throw new Error("o aviso do Rust veio sem a licença");
partes.push(["Biblioteca padrão do Rust", avisoDoRust]);

const deFora = [...usados].map((id) => pacotes.get(id)).filter((pacote) => pacote.source);
deFora.sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
for (const { name, version, license, repository, authors, manifest_path } of deFora) {
  if (!license) throw new Error(`${name} não diz a licença`);
  const pasta = path.dirname(manifest_path);
  const avisos = fs
    .readdirSync(pasta, { withFileTypes: true })
    .filter((item) => item.isFile() && /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(item.name))
    .map((item) => fs.readFileSync(path.join(pasta, item.name), "utf8").trim());
  const origem = `Licença: ${license}\nCódigo: ${repository ?? `https://crates.io/crates/${name}/${version}`}`;
  const autores = authors.length > 0 ? `\nAutores: ${authors.join(", ")}` : "";
  partes.push([`${name} ${version}`, [origem + autores, ...avisos].join("\n\n")]);
  if (avisos.length === 0) console.error(`sem arquivo de licença: ${name} ${version} (${license})`);
}

const linha = "=".repeat(80);
const texto = partes.map(([titulo, corpo]) => `${linha}\n${titulo}\n${linha}\n\n${corpo.trim()}\n`).join("\n");
process.stdout.write(texto.replace(/\r?\n/g, "\r\n"));
