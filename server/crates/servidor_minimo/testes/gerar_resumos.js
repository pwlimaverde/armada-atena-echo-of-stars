// Números e momento decisivo das 200 lutas gravadas, para o resultado da luta (RF09).
//   node server/crates/servidor_minimo/testes/gerar_resumos.js > server/crates/servidor_minimo/testes/resumos.jsonl
// O servidor mínimo entrega estes dados, e o teste do crate `api` compara com eles o que o servidor calcula.
// A função frase(r) do protótipo 12 roda aqui sem mudança: em 2.000 lutas, a frase montada só com o momento
// precisa ser igual à dela. É também o modelo de como o app monta o texto.
const fs = require("fs"),
  path = require("path"),
  assert = require("assert"),
  { execFileSync } = require("child_process");
const raiz = path.join(__dirname, "../../../.."),
  referencia = path.join(raiz, "server/crates/motor/referencia"),
  M = require(path.join(referencia, "motor_de_batalha.js")),
  doc = path.join(raiz, "doc_dev/planejamento_inicial"),
  gravadas = path.join(doc, "motor/testes/casos_200.jsonl"),
  html = fs.readFileSync(path.join(doc, "referencia/prototipo_12.html"), "utf8");
const { C, D, CLASSE, FORTE } = M,
  CASOS = 2000;

const CN = { i: "Interceptadores", c: "Cruzadores", a: "Artilheiros" },
  nf = (n, casas = 1) => n.toFixed(casas),
  nm = (peca) => peca,
  deQ = () => " do rival";
const fonte = html.match(/^function frase\(r\)\{[\s\S]*?(?=^const ficha=)/m)[0];
const frase = new Function("C", "D", "CLASSE", "FORTE", "CN", "nf", "nm", "deQ", `${fonte};return frase`)(
  C,
  D,
  CLASSE,
  FORTE,
  CN,
  nf,
  nm,
  deQ,
);

const DISPARO = { L: "laser", M: "missil", B: "bomba" },
  NOME_DA_CLASSE = { i: "interceptador", c: "cruzador", a: "artilheiro" };

/** O mesmo que frase(r) decide, em dados. */
function momento({ win, U, ev }) {
  if (win === 2) return { tipo: "parelho" };
  const vida = U.map((u) => u.max),
    carga = U.map((u) => u.d || 0),
    celula = U.map((u) => u.c0),
    recebido = U.map(() => new Map()),
    mae = [0, 1].map((lado) => U.findIndex((u) => u.side === lado && u.p === "t"));
  const forca = (lado) =>
    U.reduce((soma, u, i) => soma + (u.ship && u.side === lado ? Math.max(0, vida[i]) + carga[i] : 0), 0);
  const cheia = [forca(0), forca(1)],
    quedas = [];
  let frente = 0,
    desde = 0;
  for (const [passo, tipo, peca, valor, extra] of ev) {
    if (tipo === "m") celula[peca] = valor;
    else if (tipo === "s") {
      if (extra !== "T") recebido[valor].set(extra, (recebido[valor].get(extra) || 0) + C.full[extra]);
    } else if (tipo === "e") carga[peca] = valor;
    else if (tipo === "d" || tipo === "h") vida[peca] = valor;
    else if (tipo === "r") {
      vida[peca] = valor;
      celula[peca] = extra;
    } else {
      const u = U[peca];
      if (u.ship) {
        const arma = [...recebido[peca]].sort((x, y) => y[1] - x[1])[0]?.[0],
          forte = arma && FORTE[arma] === CLASSE[u.p];
        let defletor = "sem";
        if (u.d) defletor = !(carga[peca] > 0) ? "gasto" : recebido[peca].has("B") ? "atravessado" : "carregado";
        quedas.push({
          tipo: "queda",
          passo,
          peca,
          distancia: D(celula[peca], celula[mae[u.side]]),
          defletor,
          hangar: tipo === "q",
          arma: forte ? DISPARO[arma] : null,
          classe: NOME_DA_CLASSE[CLASSE[u.p]],
        });
      }
      vida[peca] = 0;
      if (tipo === "x") carga[peca] = 0;
    }
    const v = forca(0) / cheia[0] - forca(1) / cheia[1];
    if (Math.abs(v) > 0.03 && Math.sign(v) !== frente) {
      frente = Math.sign(v);
      desde = passo;
    }
  }
  const doPerdedor = quedas.filter((x) => U[x.peca].side === 1 - win),
    queda = doPerdedor.find((x) => x.passo >= desde) || doPerdedor.at(-1);
  return frente !== (win ? -1 : 1) || !queda ? { tipo: "virada" } : queda;
}

/** A frase, só com o momento, o resultado e o código e o lado da peça. É o que o app faz. */
function montar(m, { win, U }) {
  if (m.tipo === "parelho") return "Luta parelha até o último instante.";
  if (m.tipo === "virada")
    return `${win ? "O rival" : "Você"} virou no fim, com a nave-mãe exposta sofrendo o dobro do dano.`;
  const doRival = U[m.peca].side === 1;
  const defletor = {
    sem: ", sem defletor",
    gasto: ", com o defletor já gasto",
    carregado: ", com o defletor ainda carregado",
    atravessado: ", com o defletor ainda carregado, porque a bomba passa direto",
  }[m.defletor];
  const classe = { interceptador: CN.i, cruzador: CN.c, artilheiro: CN.a }[m.classe],
    arma = { laser: "o laser", missil: "o míssil", bomba: "a bomba" }[m.arma];
  return (
    `Aos ${nf(m.passo / 10, 0)} s, ${doRival ? "o" : "seu"} ${nm(U[m.peca].p)}${doRival ? deQ() : ""}` +
    ` caiu a ${m.distancia} ${m.distancia > 1 ? "quadrantes" : "quadrante"} da nave-mãe${defletor}` +
    `${m.hangar ? ", e gastou o Hangar" : ""}${arma ? `. Pesou ${arma}, forte contra ${classe}` : ""}.`
  );
}

/** Por que venceu quem venceu quando o tempo acabou. */
function criterio({ win, how, kf }) {
  if (how !== "t" || win === 2) return null;
  return Math.abs(1 - kf[1] - (1 - kf[0])) > C.DES ? "nave_mae" : "naves";
}

const numeros = (r) =>
  [0, 1].map((lado) => ({
    vida_da_nave_mae: r.kf[lado],
    naves_vivas: r.al[lado],
    laser: r.dl[lado].L,
    missil: r.dl[lado].M,
    bomba: r.dl[lado].B,
    defletor: r.ab[lado],
    escudo: r.held[lado],
    conserto: r.fix[lado],
  }));

const ler = (texto) => texto.trim().split(/\r?\n/).map(JSON.parse);
const todos = execFileSync(
  process.execPath,
  [path.join(referencia, "gerar_casos_de_teste.js"), String(CASOS)],
  { encoding: "utf8", maxBuffer: 2 ** 30 },
);
const vistos = {};
for (const { id, a, b } of ler(todos)) {
  const r = M.sim(a, b),
    m = momento(r);
  assert.strictEqual(montar(m, r), frase(r), `caso ${id}`);
  for (const visto of [m.tipo, m.defletor, m.hangar && "hangar", m.arma, criterio(r)])
    if (visto) vistos[visto] = (vistos[visto] || 0) + 1;
}
// Se um deles sumir, a comparação acima deixou de provar aquele trecho da frase.
// "carregado" fica de fora: exige cair só com pulso ou com bomba no vizinho, e estas lutas não têm.
for (const caso of ["parelho", "virada", "queda", "sem", "gasto", "atravessado", "hangar"])
  assert(vistos[caso] > 0, `nenhuma luta com ${caso}`);
console.error(vistos);

for (const { id, a, b } of ler(fs.readFileSync(gravadas, "utf8"))) {
  const r = M.sim(a, b);
  process.stdout.write(
    JSON.stringify({ id, numeros: numeros(r), criterio: criterio(r), momento: momento(r) }) + "\n",
  );
}
