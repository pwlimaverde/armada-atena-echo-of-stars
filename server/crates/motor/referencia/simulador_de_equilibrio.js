// SIMULADOR DE EQUILÍBRIO. Rode com: node simulador_de_equilibrio.js [batalhas]
// Precisa do motor_de_batalha.js na mesma pasta. Sorteia times válidos, faz batalhas e mostra se algo está forte demais.
// Para testar uma mudança, altere C ou P no motor e rode de novo.
const { C, P, MOD, lim, NIV, SH, D, cell, sim } = require("./motor_de_batalha.js");

// Sorteio com semente fixa: a mesma quantidade de batalhas repete os mesmos números.
let S = 5;
const R = () => (S = (Math.imul(S, 1664525) + 1013904223) >>> 0) / 2 ** 32,
  pk = (a) => a[(R() * a.length) | 0],
  pontos = (w) => (w === 0 ? 1 : w === 2 ? 0.5 : 0),
  pc = (x) => Math.round(x * 100) + "%";

// Atributos: um atributo cheio (C.PA pontos) por nível da nave. O primeiro é sempre a arma principal.
const atributos = (lv) => {
  const w = pk(["L", "M", "B"]),
    a = { [w]: C.PA };
  while (Object.keys(a).length < lv) a[pk([..."LMBlmb"])] = C.PA;
  return { a, w };
};

// Espaços do cubo, de 0 a 26. O 16 é da nave-mãe. "Perto" é a até 2 quadrantes dela.
const MAE = 16,
  esp = (x) => ({ s: x % 9, z: (x / 9) | 0 }),
  perto = [...Array(27).keys()].filter(
    (x) => x !== MAE && D(cell(0, x % 9, (x / 9) | 0), cell(0, 7, 1)) <= 2,
  );

// Time do nível de jogador n. lv é o nível das peças: um número ou uma função que sorteia o de cada peça.
// estilo é opcional: { perto, ordem }.
const time = (n, lv = 1, estilo) => {
  const nv = typeof lv === "function" ? lv : () => lv,
    K = NIV[n - 1],
    F = [{ s: 7, z: 1, p: "t", lv: K.rank + 1 }],
    sh = [...SH],
    us = new Set([MAE]);
  for (let i = 0; i < K.naves; i++) {
    let x;
    do x = estilo && estilo.perto ? pk(perto) : (R() * 27) | 0;
    while (us.has(x));
    us.add(x);
    const l = nv();
    F.push({ ...esp(x), p: sh.splice((R() * sh.length) | 0, 1)[0], lv: l, ...atributos(l) });
  }
  let b = K.enc,
    g = 0;
  const modulo = (p) => {
      if (F.filter((x) => x.p === p).length >= lim(p)) return;
      F.push({ z: -1, s: 0, p, lv: nv() });
      b--;
    },
    defletor = () => {
      const q = F.filter((x) => P[x.p] && !x.d);
      if (!q.length) return;
      pk(q).d = nv();
      b--;
    };
  if (estilo)
    for (const q of estilo.ordem) {
      if (b <= 0) break;
      if (q === "d") defletor();
      else modulo(q);
    }
  while (b > 0 && g++ < 90)
    if (R() < 0.32) defletor();
    else modulo(pk(MOD));
  return F;
};

const ESTILOS = {
  Canhão: { ordem: ["am", "al", "ab", "am", "br", "al", "ab", "br", "bo", "bg", "be"] },
  Fortaleza: { perto: 1, ordem: ["be", "bo", "bg", "be", "br", "bo", "bg", "al", "am", "d", "ab"] },
  Escolta: { perto: 1, ordem: ["d", "d", "bo", "d", "bg", "br", "d", "d", "bo", "bg", "br"] },
  Mista: { ordem: ["d", "al", "bo", "am", "be", "d", "bg", "br", "d", "ab", "bo"] },
};

const NOMES = {
  fi: "Interceptador Ferro",
  si: "Interceptador Solar",
  ni: "Interceptador Névoa",
  fc: "Cruzador Ferro",
  sc: "Cruzador Solar",
  nc: "Cruzador Névoa",
  fa: "Artilheiro Ferro",
  sa: "Artilheiro Solar",
  na: "Artilheiro Névoa",
};

// Parte das batalhas que o primeiro time vence, contando empate como metade.
const taxa = (n, fa, fb) => {
  let w = 0;
  for (let i = 0; i < n; i++) w += pontos(sim(fa(), fb()).win);
  return w / n;
};

const medir = (nivel, n) => {
  S = 77 + nivel;
  const w = {},
    c = {},
    o = { t: 0, mae: 0, A: 0, troca: 0, vir: 0, com: 0, pulso: 0, fim: 0, sem: 0, virFim: 0 };
  for (let i = 0; i < n; i++) {
    const a = time(nivel),
      b = time(nivel),
      r = sim(a, b),
      v = pontos(r.win);
    o.t += r.t / 10;
    o.mae += r.how === "n";
    o.A += v;
    o.pulso += r.tw;
    o.troca += r.win !== 2 && sim(b, a).win === r.win;
    // primeira nave perdida, mesmo que volte pelo Hangar
    const e = r.ev.find((e) => e[1] === "q" || (e[1] === "x" && r.U[e[2]].ship));
    if (e) {
      o.com++;
      o.vir += r.win === r.U[e[2]].side;
    }
    // trecho final: do momento em que um lado fica sem frota até o fim da luta
    const vivas = [0, 1].map((k) => r.U.filter((u) => u.ship && u.side === k).length);
    for (const e of r.ev)
      if (e[1] === "x" && r.U[e[2]].ship && !--vivas[r.U[e[2]].side]) {
        o.sem++;
        o.fim += (r.t - e[0]) / 10;
        o.virFim += r.win === r.U[e[2]].side;
        break;
      }
    [
      [a, v],
      [b, 1 - v],
    ].forEach(([F, v]) =>
      F.forEach((x) => {
        if (P[x.p]) {
          w[x.p] = (w[x.p] || 0) + v;
          c[x.p] = (c[x.p] || 0) + 1;
        }
      }),
    );
  }
  return {
    t: o.t / n,
    mae: o.mae / n,
    A: o.A / n,
    troca: o.troca / n,
    vir: o.vir / o.com,
    pulso: o.pulso / n,
    fim: o.fim / o.sem,
    virFim: o.virFim / o.sem,
    naves: SH.map((p) => w[p] / c[p]),
  };
};

const principal = () => {
  const n = +process.argv[2] || 300;
  NIV.forEach((K, i) => {
    const m = medir(i + 1, n);
    console.log(
      `\nNível ${i + 1}, ${["Bronze", "Prata", "Ouro"][K.rank]}: ${K.naves} naves, ${K.enc} encaixes, ${n} batalhas`,
    );
    console.log(
      `  duração média ${m.t.toFixed(0)} s | nave-mãe destruída ${pc(m.mae)} | lado A vence ${pc(m.A)}`,
    );
    console.log(
      `  trocar o lado muda o vencedor ${pc(m.troca)} | vence quem perdeu a primeira nave ${pc(m.vir)} | dano do pulso nas naves ${pc(m.pulso)}`,
    );
    console.log(
      `  trecho final, com um lado sem frota: ${m.fim.toFixed(1)} s | quem ficou sem frota vence ${pc(m.virFim)}`,
    );
    console.log("  vitórias por nave: " + SH.map((p, j) => `${NOMES[p]} ${pc(m.naves[j])}`).join(", "));
  });
  console.log("\nQuanto pesa o nível das peças");
  for (const k of [1, 4, 7])
    console.log(
      `  nível de jogador ${k}: ` +
        [
          [2, 1],
          [3, 2],
          [3, 1],
        ]
          .map(
            ([a, b]) =>
              `${a} contra ${b} ${pc(
                taxa(
                  n,
                  () => time(k, a),
                  () => time(k, b),
                ),
              )}`,
          )
          .join(" | "),
    );
  console.log("\nQuanto pesa o nível do jogador");
  console.log(
    "  " +
      [2, 3, 4, 5, 6, 7, 8, 9]
        .map(
          (k) =>
            `${k} contra ${k - 1} ${pc(
              taxa(
                n,
                () => time(k),
                () => time(k - 1),
              ),
            )}`,
        )
        .join(" | "),
  );
  console.log("\nEstilos de frota, cada um contra os outros três");
  for (const k of [1, 4, 7, 9])
    console.log(
      `  nível ${k}: ` +
        Object.entries(ESTILOS)
          .map(([a, x]) => {
            const o = Object.entries(ESTILOS).filter(([b]) => b !== a);
            return `${a} ${pc(
              o.reduce(
                (s, [, y]) =>
                  s +
                  taxa(
                    n,
                    () => time(k, 1, x),
                    () => time(k, 1, y),
                  ),
                0,
              ) / 3,
            )}`;
          })
          .join(" | "),
    );
};
if (require.main === module) principal();
else module.exports = { time, taxa, pontos, R, pk, pc, semente: (s) => (S = s) };
