// MOTOR DE BATALHA. Regras aprovadas em 30/12/2026, para o protótipo 11. É a referência para a versão em Rust.
// Esta é a referência viva. A original, em doc_dev/, só fica guardada.
// Não usa sorteio: as mesmas formações dão sempre o mesmo resultado.
//
// Mapa: célula = setor * 35 + linha * 5 + coluna, em 5 setores, 7 linhas e 5 colunas. São os quadrantes de voo.
//   Linhas 0 a 2 são do lado B (rival), 3 é a neutra, 4 a 6 são do lado A.
//   Distância = diferença de colunas + de linhas + de setores.
// Tempo: 1 passo = 0,1 segundo. A batalha vai até C.DUR passos. Todos decidem com o mesmo mapa e os avanços saem juntos.
//
// Formação (entrada): lista de peças { z, s, p: código, lv: nível, a: atributos, w: arma principal, d: nível do defletor }.
//   z setor do cubo: 0 Superior, 1 Central, 2 Inferior. s espaço de 0 a 8, da frente para trás, 3 por linha.
//   A nave-mãe é obrigatória: { z: 1, s: 7, p: "t", lv: 1 a 3, conforme o rank }.
//   Módulo não ocupa espaço no cubo: { z: -1, s: 0, p: "br", lv: 1 }.
//   a só existe nas naves: L laser, M míssil, B bomba, l antilaser, m antimíssil, b antibomba.
//     Cada atributo escolhido vale 5 pontos (C.PA). São 1, 2 ou 3 atributos, conforme o nível da nave. Exemplo: { L: 5, m: 5 }.
//   w só existe nas naves: a arma escolhida no nível 1. Sem w, a principal é a primeira na ordem L, M, B.
//   d só existe nas naves e é opcional.
// O motor não confere os limites de montagem. Quem chama valida pela tabela NIV e por lim(código).
//
// Códigos: fi si ni Interceptadores | fc sc nc Cruzadores | fa sa na Artilheiros (f Ferro, s Solar, n Névoa) | t Nave-mãe
//          br Reator | bo Oficina | bg Gerador | ha Hangar
//          al Canhão laser | am Lança-mísseis | ab Lança-bombas | be Superdefletor
//
// P (naves): [facção, movimento, passos entre avanços, alcance, vida, ataque]
//   movimento: p Passo, r Reta, s Salto, f Flanco
// C (constantes): B0 força inicial da arma principal | PP força por ponto | full dano com 100% | cd passos entre tiros
//   SPL bomba nos vizinhos | SHP redução por ponto de escudo | df defletor | be superdefletor | ma arma da nave-mãe
//   rea, ger, ofi efeito dos módulos | ha vida com que a nave volta | HT passos até ela voltar | AL alcance dos módulos e do superdefletor
//   M2 valor do segundo módulo igual | VAN vantagem e desvantagem da arma contra a classe | EXP dano na nave-mãe exposta
//   tw nave-mãe (alcance, passos entre avanços, passos entre pulsos, dano do pulso, vida)
//   fac bônus por naves da mesma facção. Listas de 3 valores são por nível.
//   DUR passos da batalha | ini passos até o primeiro tiro de cada arma, e em tw até o primeiro pulso
//   OFI passos entre consertos da Oficina | DM carga do defletor gasta por ponto de dano de míssil
//   DES diferença de vida das naves-mãe, em fração, até a qual o tempo esgotado se decide pelo dano nas naves
//   FL custo do Flanco por coluna de distância até a borda | PA pontos de cada atributo escolhido
//   LIM módulos iguais por nave-mãe: o Hangar e os demais
// CLASSE, FORTE e FRACA: classe de cada nave e a classe em que cada arma causa mais ou menos dano.
// NIV: rank, naves, encaixes e experiência de cada nível do jogador, de 1 a 9. lim: módulos iguais por nave-mãe.
//
// sim(A, B) devolve: win (0 A, 1 B, 2 empate), how (n nave-mãe destruída, t tempo), t passos, kf vida final das
//   naves-mãe, al naves vivas, dl dano por arma, kd dano na nave-mãe, sd dano nas naves, ab segurado por defletor,
//   held segurado por escudo, fix consertado, tw parte do dano nas naves que vem do pulso, ev lista de eventos
//   [passo, tipo, ...]: m avanço, s tiro, d dano, h conserto, e carga do defletor, q queda de quem volta pelo Hangar,
//   r volta pelo Hangar [passo, r, nave, vida, célula], x destruição.
const W = 5,
  H = 7,
  N = 35,
  Z = 5,
  T = N * Z;
const C = {
  B0: 0.85,
  PP: 0.03,
  full: { L: 28, M: 52, B: 52 },
  cd: { L: 6, M: 13, B: 15 },
  SPL: 0.25,
  SHP: 0.06,
  df: [320, 350, 380],
  be: [380, 420, 460],
  ma: [0.27, 0.3, 0.33],
  rea: [0.18, 0.21, 0.24],
  ger: [0.18, 0.21, 0.24],
  ofi: [9, 11, 13],
  ha: [0.15, 0.18, 0.21],
  HT: 30,
  AL: 2,
  M2: 0.5,
  VAN: 0.2,
  EXP: 2,
  tw: { r: 2, iv: 25, cd: 10, d: [4, 5, 6], hp: [650, 700, 750], ini: 5 },
  fac: [0, 0, 0.05, 0.08],
  DUR: 600,
  ini: { L: 5, M: 8, B: 10 },
  OFI: 10,
  DM: 2,
  DES: 0.005,
  FL: 0.8,
  PA: 5,
  LIM: { ha: 1, demais: 2 },
};
const P = {
  fi: ["f", "r", 15, 1, 660, 1.24],
  si: ["s", "s", 15, 2, 640, 1.16],
  ni: ["n", "f", 8, 2, 560, 1.18],
  fc: ["f", "p", 16, 1, 760, 0.98],
  sc: ["s", "r", 24, 1, 740, 1.03],
  nc: ["n", "f", 16, 2, 800, 0.9],
  fa: ["f", "p", 24, 3, 480, 1.11],
  sa: ["s", "r", 30, 3, 450, 1.18],
  na: ["n", "s", 30, 4, 460, 1.03],
};
// i Interceptador, c Cruzador, a Artilheiro
const CLASSE = { fi: "i", si: "i", ni: "i", fc: "c", sc: "c", nc: "c", fa: "a", sa: "a", na: "a" };
const FORTE = { L: "i", M: "c", B: "a" },
  FRACA = { L: "c", M: "a", B: "i" };
const MOD = ["br", "bo", "bg", "al", "am", "ab", "be", "ha"],
  lim = (p) => (p === "ha" ? C.LIM.ha : C.LIM.demais),
  SH = Object.keys(P),
  NIV = [2, 2, 2, 3, 3, 3, 5, 5, 5].map((naves, i) => ({
    rank: (i / 3) | 0,
    naves,
    enc: i + 3,
    xp: [0, 40, 100, 200, 340, 520, 750, 1050, 1400][i],
  }));
// Quadrantes: distância = colunas + linhas + setores de diferença (sem diagonal). 6 vizinhos por quadrante.
const AC = [...Array(T).keys()],
  xyz = (c) => [c % W, ((c % N) / W) | 0, (c / N) | 0],
  DD = AC.map((a) =>
    AC.map((b) => {
      const p = xyz(a),
        q = xyz(b);
      return Math.abs(p[0] - q[0]) + Math.abs(p[1] - q[1]) + Math.abs(p[2] - q[2]);
    }),
  ),
  D = (a, b) => DD[a][b];
const NB = AC.map((a) => AC.filter((b) => DD[a][b] === 1)),
  J2 = AC.map((a) => AC.filter((b) => DD[a][b] === 2));
const ST = AC.map((a) =>
  NB[a].map((n) => {
    const p = xyz(a),
      q = xyz(n),
      e = q.map((v, i) => 2 * v - p[i]);
    return [
      n,
      e[0] >= 0 && e[0] < W && e[1] >= 0 && e[1] < H && e[2] >= 0 && e[2] < Z
        ? e[2] * N + e[1] * W + e[0]
        : undefined,
    ];
  }),
);
const edge = (c) => Math.min(c % W, W - 1 - (c % W));
function moves(c, mv, free) {
  const o = [];
  if (mv === "s") {
    for (const j of J2[c]) if (free(j)) o.push(j);
    for (const j of [c - N, c + N]) if (j >= 0 && j < T && free(j)) o.push(j);
  } else if (mv === "r") {
    for (const [a, e] of ST[c])
      if (free(a)) {
        if (e !== undefined && free(e)) o.push(e);
        o.push(a);
      }
  } else for (const j of NB[c]) if (free(j)) o.push(j);
  return o;
}
function path(c, mv, free, ok, side) {
  const g = new Float64Array(T).fill(1e9),
    pr = new Int16Array(T),
    done = new Uint8Array(T);
  g[c] = 0;
  const q = [c];
  while (q.length) {
    let bi = 0;
    for (let i = 1; i < q.length; i++) if (g[q[i]] < g[q[bi]]) bi = i;
    const x = q[bi];
    q.splice(bi, 1);
    if (done[x]) continue;
    done[x] = 1;
    if (x !== c && ok[x]) {
      let y = x;
      while (pr[y] !== c) y = pr[y];
      return y;
    }
    const ms = moves(x, mv, free),
      m = side ? (v) => (H - 1 - (((v % N) / W) | 0)) * W + (v % W) + ((v / N) | 0) * N : (v) => v;
    ms.sort((a, b) => m(a) - m(b));
    for (const n of ms) {
      const k = g[x] + 1 + (mv === "f" ? edge(n % N) * C.FL : 0);
      if (k < g[n] - 1e-9) {
        g[n] = k;
        pr[n] = x;
        q.push(n);
      }
    }
  }
  return -1;
}
const cell = (side, s, z) => {
  const r = (s / 3) | 0;
  return (z + 1) * N + (side ? 2 - r : 4 + r) * W + (s % 3) + 1;
};
// caminho inverso: [lado, setor, espaço] ou null, se a célula está no corredor ou na linha neutra
const inv = (c) => {
  const z = ((c / N) | 0) - 1,
    k = ((c % N) % W) - 1,
    w = ((c % N) / W) | 0;
  return z < 0 || z > 2 || k < 0 || k > 2 || w === 3
    ? null
    : [w < 3 ? 1 : 0, z, (w < 3 ? 2 - w : w - 4) * 3 + k];
};
function sim(A, B) {
  const U = [],
    ev = [],
    dl = [
      { L: 0, M: 0, B: 0, T: 0 },
      { L: 0, M: 0, B: 0, T: 0 },
    ],
    held = [0, 0],
    ab = [0, 0],
    fix = [0, 0];
  const MO = [A, B].map((F) => {
    const m = {};
    F.forEach((x) => {
      if (MOD.includes(x.p)) (m[x.p] = m[x.p] || []).push(x.lv - 1);
    });
    return m;
  });
  [A, B].forEach((F0, side) => {
    const F = F0.filter((x) => !MOD.includes(x.p)),
      fc = {};
    F.forEach((x) => {
      if (P[x.p]) fc[P[x.p][0]] = (fc[P[x.p][0]] || 0) + 1;
    });
    F.forEach((x) => {
      const q = P[x.p],
        l = x.lv - 1,
        hp = q ? q[4] : C.tw.hp[l];
      const u = {
        id: U.length,
        side,
        p: x.p,
        l,
        ship: !!q,
        f: q && q[0],
        mv: q && q[1],
        iv: q && q[2],
        r: q ? q[3] : C.tw.r,
        at: q && q[5],
        a: x.a || {},
        d: q && x.d ? C.df[x.d - 1] : 0,
        sh: q && x.d ? C.df[x.d - 1] : 0,
        c: cell(side, x.s, x.z),
        hp,
        max: hp,
        cd: { ...C.ini },
        tc: C.tw.ini,
        mc: q ? q[2] >> 1 : 0,
        fb: q ? C.fac[Math.min(3, fc[q[0]])] : 0,
      };
      if (q) {
        // a arma principal vem primeiro
        const w = ["L", "M", "B"]
          .filter((k) => u.a[k])
          .sort((a, b) => (b === x.w) - (a === x.w) || u.a[b] - u.a[a]);
        u.w = w.map((k, i) => [k, C.full[k] * u.at * ((i ? 0 : C.B0) + C.PP * u.a[k])]);
      }
      if (x.p === "t") {
        const m = MO[side],
          v = (p, t) => {
            const a = (m[p] || []).map((l) => t[l]).sort((a, b) => b - a);
            return (a[0] || 0) + (a[1] || 0) * C.M2;
          };
        u.mv = "p";
        u.iv = C.tw.iv;
        u.mc = C.tw.iv >> 1;
        u.sh = u.d = v("be", C.be);
        u.w = [
          ["L", "al"],
          ["M", "am"],
          ["B", "ab"],
        ]
          .filter((z) => m[z[1]])
          .map(([k, p]) => [k, C.full[k] * v(p, C.ma)]);
      }
      u.c0 = u.c;
      U.push(u);
    });
  });
  const K = [0, 1].map((k) => U.find((u) => u.side === k && u.p === "t"));
  const sd = [0, 0];
  // vt: passo em que a nave volta. Enquanto ela não volta, a nave-mãe continua invulnerável
  // Hangar ainda disponível em cada lado: vida com que a nave volta, ou 0
  const hg = MO.map((m) => (m.ha ? C.ha[m.ha[0]] : 0));
  // modulos valem para a nave-mae e para as naves a ate 2 quadrantes dela, enquanto estiverem ali
  // o segundo modulo igual vale metade
  const au = (v, p, t) => {
    if (v.p !== "t" && D(v.c, K[v.side].c) > C.AL) return 0;
    const m = (MO[v.side][p] || []).map((l) => t[l]).sort((a, b) => b - a);
    return (m[0] || 0) + (m[1] || 0) * C.M2;
  };
  const occ = Array(T).fill(null);
  U.forEach((u) => {
    occ[u.c] = u;
  });
  const free = (c) => !occ[c];
  const kd = [0, 0];
  let win = -1,
    t = 0,
    td = [0, 0],
    tot = 0;
  const near = (u, f) => {
    let b = null,
      bd = 99;
    for (const v of U)
      if (v.side !== u.side && v.hp > 0 && f(v)) {
        const d = D(u.c, v.c);
        if (d <= u.r && (d < bd || (d === bd && v.hp < b.hp))) {
          b = v;
          bd = d;
        }
      }
    return b;
  };
  const okm = (u, f) => {
    const o = new Uint8Array(T),
      V = U.filter((v) => v.side !== u.side && v.hp > 0 && f(v));
    for (let c = 0; c < T; c++)
      for (const v of V)
        if (D(c, v.c) <= u.r) {
          o[c] = 1;
          break;
        }
    return o;
  };
  for (t = 1; t <= C.DUR; t++) {
    const hits = [],
      mvs = [],
      mv1 = [];
    if (t % C.OFI === 0)
      for (const u of U)
        if (u.hp > 0 && u.hp < u.max) {
          const h = au(u, "bo", C.ofi);
          if (h) {
            const o = u.hp;
            u.hp = Math.min(u.max, u.hp + h);
            fix[u.side] += u.hp - o;
            ev.push([t, "h", u.id, u.hp]);
          }
        }
    // Hangar: a nave sai ao lado da nave-mãe, no quadrante livre mais próximo dela, de preferência na frente
    for (const u of U)
      if (u.vt && t >= u.vt) {
        const m = K[u.side],
          fr = (c) => (((c % N) / W) | 0) * (u.side ? -1 : 1);
        const l = AC.filter(free).sort((a, b) => D(a, m.c) - D(b, m.c) || fr(a) - fr(b) || a - b);
        u.c = l[0];
        occ[u.c] = u;
        u.hp = u.vh;
        u.dead = 0;
        u.vt = 0;
        u.tg = null;
        u.mc = u.iv >> 1;
        ev.push([t, "r", u.id, u.hp, u.c]);
      }
    for (let k = 0; k < U.length; k++) {
      const u = U[(t >> 1) % 2 ? U.length - 1 - k : k];
      if (u.hp <= 0) continue;
      if (u.p === "t") {
        if (--u.tc <= 0) {
          const g = near(u, (v) => v.ship);
          if (g) {
            u.tc = C.tw.cd;
            hits.push([u, g, C.tw.d[u.l] * (1 + au(u, "br", C.rea)), "T"]);
            ev.push([t, "s", u.id, g.id, "T"]);
          }
        }
      }
      for (const w in u.cd) u.cd[w]--;
      u.mc--;
      const es = U.some((v) => v.ship && v.side !== u.side && v.hp > 0),
        alvo = es ? (v) => v.ship : (v) => v.p === "t"; // primeiro as naves, depois a nave-mãe
      const g = es && u.tg && u.tg.hp > 0 && u.tg.ship && D(u.c, u.tg.c) <= u.r ? u.tg : near(u, alvo);
      if (!g) {
        if (u.mc <= 0) {
          const o = okm(u, alvo);
          let to = path(u.c, u.mv, free, o, u.side);
          if (to < 0) to = path(u.c, "p", free, o, u.side);
          if (to >= 0) mvs.push([u, to]);
        }
        continue;
      }
      u.tg = g;
      for (const [w, d0] of u.w) {
        if (u.cd[w] > 0) continue;
        // guarda a fração do intervalo, para o bônus da Névoa valer por inteiro
        u.cd[w] = (u.cd[w] <= -1 ? 0 : u.cd[w]) + C.cd[w] * (u.f === "n" ? 1 - u.fb : 1);
        const d = d0 * (u.f === "s" ? 1 + u.fb : 1) * (1 + au(u, "br", C.rea));
        hits.push([u, g, d, w]);
        ev.push([t, "s", u.id, g.id, w]);
        if (w === "B")
          for (const v of U)
            if (v !== g && v.side === g.side && v.hp > 0 && D(v.c, g.c) === 1)
              hits.push([u, v, d * C.SPL, w]);
      }
    }
    // dois rivais querem o mesmo quadrante: passa o de avanco mais rapido, depois o de mais vida
    for (const [u, to] of mvs) {
      const e = mvs.find((m) => m[1] === to && m[0].side !== u.side);
      if (
        occ[to] ||
        (e &&
          (e[0].iv < u.iv ||
            (e[0].iv === u.iv && (e[0].hp > u.hp || (e[0].hp === u.hp && (t & 1) === u.side)))))
      )
        continue;
      mv1.push([u, to]);
      occ[to] = u;
    }
    for (const [u, to] of mv1) {
      if (occ[u.c] === u) occ[u.c] = null;
      u.c = to;
      occ[to] = u;
      u.mc = u.iv;
      ev.push([t, "m", u.id, to]);
    }
    for (const [u, v, d, w] of hits) {
      if (v.p === "t" && U.some((q) => q.ship && q.side === v.side && (q.hp > 0 || q.vt))) continue; // invulneravel ate perder a ultima nave
      let r =
        d *
        (1 - C.SHP * (v.a[w.toLowerCase()] || 0) * (w === "T" ? 0 : 1)) *
        (v.f === "f" ? 1 - v.fb : 1) *
        (1 - au(v, "bg", C.ger));
      if (v.p === "t")
        r *= C.EXP; // só recebe dano quando está exposta
      else if (w !== "T")
        r *= FORTE[w] === CLASSE[v.p] ? 1 + C.VAN : FRACA[w] === CLASSE[v.p] ? 1 - C.VAN : 1;
      if (w === "L" || w === "M") {
        // defletor acoplado: segura laser e missil; o missil gasta o dobro
        const f = w === "M" ? C.DM : 1,
          m = K[v.side],
          q = v.sh > 0 ? v : v.ship && m.sh > 0 && D(v.c, m.c) <= C.AL ? m : null;
        if (q) {
          const a = Math.min(q.sh, r * f);
          q.sh -= a;
          r -= a / f;
          ab[v.side] += a / f;
          ev.push([t, "e", q.id, q.sh]);
          if (r <= 1e-9) continue;
        }
      }
      v.hp -= r;
      ev.push([t, "d", v.id, Math.max(0, v.hp)]);
      dl[u.side][w] += r;
      if (w !== "T") held[v.side] += d * C.SHP * (v.a[w.toLowerCase()] || 0);
      if (v.p === "t") kd[u.side] += r;
      if (v.ship) {
        sd[u.side] += r;
        tot += r;
        if (w === "T") td[u.side] += r;
      }
    }
    for (const v of U)
      if (v.hp <= 0 && !v.dead) {
        if (v.ship && hg[v.side]) {
          // Hangar: a primeira nave perdida volta em HT passos, ao lado da nave-mãe, sem recarregar o defletor
          v.vt = t + C.HT;
          v.vh = v.max * hg[v.side];
          hg[v.side] = 0;
          v.dead = 1;
          v.hp = 0;
          ev.push([t, "q", v.id]);
          if (occ[v.c] === v) occ[v.c] = null;
          continue;
        }
        v.dead = 1;
        ev.push([t, "x", v.id]);
        if (occ[v.c] === v) occ[v.c] = null;
      }
    const x = K[0].hp <= 0,
      y = K[1].hp <= 0;
    if (x || y) {
      win = x && y ? 2 : y ? 0 : 1;
      break;
    }
  }
  const how = win >= 0 ? "n" : "t";
  if (win < 0) {
    const L = (k) => 1 - Math.max(0, K[k].hp) / K[k].max,
      d = L(1) - L(0);
    win = Math.abs(d) > C.DES ? (d > 0 ? 0 : 1) : sd[0] === sd[1] ? 2 : sd[0] > sd[1] ? 0 : 1;
  }
  return {
    ab,
    win,
    how,
    U,
    ev,
    dl,
    held,
    fix,
    kd,
    sd,
    al: [0, 1].map((k) => U.filter((u) => u.ship && u.side === k && u.hp > 0).length),
    kf: [0, 1].map((k) => Math.max(0, K[k].hp) / K[k].max),
    t: Math.min(t, C.DUR),
    tw: (td[0] + td[1]) / (tot || 1),
  };
}

if (typeof module !== "undefined")
  module.exports = { C, P, CLASSE, FORTE, FRACA, MOD, lim, NIV, SH, T, D, cell, inv, moves, sim };
