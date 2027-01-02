// Draws the K4ZOKU cosmetics once, for both the launcher preview and the KZ-Client mod.
//   node tools/build-cosmetics.mjs
// writes frontend/cosmetics-models.js and companion-mod/.../assets/kzclient/cosmetics.json (same data).
//
// Units are skin pixels in Minecraft model space: x to the character's left, y down, z to the back.
// Anchors: head (0,0,0 = neck), body, armL, armR (shoulder joints), root.
// Colors: "#rrggbb", "@f" = chosen color x f, "+t" = chosen color mixed with white.
//         Suffixes: "/a" = opacity, "!" = glows in the dark.
import fs from "node:fs";
import path from "node:path";

const ROOT = path.join(import.meta.dirname, "..");
const sprites = {};
const items = {};
const round = (v) => Math.round(v * 1000) / 1000;

/* ---------- pixel drawing ---------- */
class Grid {
  constructor(w, h) {
    this.w = w;
    this.h = h;
    this.c = Array.from({ length: h }, () => Array(w).fill(null));
  }
  set(x, y, col) {
    x = Math.floor(x);
    y = Math.floor(y);
    if (x >= 0 && y >= 0 && x < this.w && y < this.h) this.c[y][x] = col;
    return this;
  }
  get(x, y) {
    return this.c[y]?.[x] ?? null;
  }
  rect(x, y, w, h, col) {
    for (let j = y; j < y + h; j++) for (let i = x; i < x + w; i++) this.set(i, j, col);
    return this;
  }
  /** Paint every cell whose center passes the test. The color may depend on the cell. */
  fill(test, col) {
    for (let y = 0; y < this.h; y++)
      for (let x = 0; x < this.w; x++)
        if (test(x + 0.5, y + 0.5)) this.c[y][x] = typeof col === "function" ? col(x, y) : col;
    return this;
  }
  poly(pts, col) {
    return this.fill((x, y) => inside(pts, x, y), col);
  }
  line(x0, y0, x1, y1, w, col, w1 = w) {
    return this.fill((x, y) => {
      const { d, t } = segment(x, y, x0, y0, x1, y1);
      return d <= (w + (w1 - w) * t) / 2;
    }, col);
  }
  ring(cx, cy, r0, r1, col) {
    return this.fill((x, y) => {
      const d = Math.hypot(x - cx, y - cy);
      return d >= r0 && d <= r1;
    }, col);
  }
  /** Recolor the cells that touch an empty one. */
  edge(col, test = () => true) {
    const hit = [];
    for (let y = 0; y < this.h; y++)
      for (let x = 0; x < this.w; x++)
        if (this.c[y][x] && test(x, y) && [[1, 0], [-1, 0], [0, 1], [0, -1]].some(([a, b]) => !this.get(x + a, y + b))) hit.push([x, y]);
    hit.forEach(([x, y]) => (this.c[y][x] = typeof col === "function" ? col(x, y) : col));
    return this;
  }
  rows(y, n) {
    const g = new Grid(this.w, n);
    for (let j = 0; j < n; j++) g.c[j] = this.c[y + j].slice();
    return g;
  }
  /** Draw from text, one character per cell. */
  static text(rows, pal) {
    const g = new Grid(rows[0].length, rows.length);
    rows.forEach((r, y) => [...r].forEach((ch, x) => pal[ch] && g.set(x, y, pal[ch])));
    return g;
  }
}
const inside = (p, x, y) => {
  let r = false;
  for (let i = 0, j = p.length - 1; i < p.length; j = i++)
    if (p[i][1] > y !== p[j][1] > y && x < ((p[j][0] - p[i][0]) * (y - p[i][1])) / (p[j][1] - p[i][1]) + p[i][0]) r = !r;
  return r;
};
const segment = (x, y, x0, y0, x1, y1) => {
  const dx = x1 - x0, dy = y1 - y0;
  const t = Math.max(0, Math.min(1, ((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy || 1)));
  return { d: Math.hypot(x - x0 - t * dx, y - y0 - t * dy), t };
};
const hex = (c) => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16));
const mix = (a, b, t) => "#" + hex(a).map((v, i) => Math.round(v + (hex(b)[i] - v) * t).toString(16).padStart(2, "0")).join("");

/* ---------- model parts ---------- */
const CHARS = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789#$%&*+,-/:;<=>?@[]^_{|}~";
function sprite(name, grid) {
  const pal = {}, by = new Map();
  const g = grid.c.map((row) => row.map((col) => {
    if (!col) return ".";
    if (!by.has(col)) {
      if (by.size >= CHARS.length) throw new Error("trop de couleurs : " + name);
      by.set(col, CHARS[by.size]);
      pal[CHARS[by.size - 1]] = col;
    }
    return by.get(col);
  }).join(""));
  sprites[name] = { pal, g };
  return { s: name, w: grid.w, h: grid.h };
}
/** A drawing given some thickness, towards the back. Centered on x when cx is true. */
const put = (sp, x, y, z, px, d, cx = false) => ({ s: sp.s, x: round(cx ? x - (sp.w * px) / 2 : x), y: round(y), z: round(z), px: round(px), d: round(d), w: sp.w });
const box = (x, y, z, w, h, d, col) => [x, y, z, w, h, d].map(round).concat(col);
const part = (a, p, r, e, more = {}) => ({ a, p: p.map(round), r: r.map(round), e, ...more });
/** The same part on the other side of the body. */
function mirror(q) {
  const swap = { armL: "armR", armR: "armL" };
  const o = { ...q, p: [round(-q.p[0]), q.p[1], q.p[2]], r: [q.r[0], round(-q.r[1]), round(-q.r[2])] };
  if (q.a) o.a = swap[q.a] || q.a;
  o.e = q.e.map((e) => (Array.isArray(e) ? [round(-e[0] - e[3]), ...e.slice(1)] : { ...e, x: round(-e.x - e.w * e.px), f: e.f ? 0 : 1 }));
  if (q.m === "flapL") o.m = "flapR";
  if (q.m === "tipL") o.m = "tipR";
  if (q.c) o.c = q.c.map(mirror);
  return o;
}
const both = (q) => [q, mirror(q)];
/** Parts hanging from each other, each one swaying a little later than the one above. */
const chain = (list) => list.reduceRight((child, q) => ({ ...q, c: [...(q.c || []), ...(child ? [child] : [])] }), null);

/* ==================== CAPES (20 x 32 cells of half a pixel) ==================== */
const K = ["WW....AA", "WW...AA.", "WW..AA..", "WW.AA...", "WWAA....", "WWWW....", "WW.WW...", "WW..WW..", "WW...WW.", "WW....WW", "WW....WW"];
function cape(id, g) {
  // Soft vertical folds, so that the cloth does not look like a board.
  const n = 8, rows = g.h / n, segs = [];
  for (let i = 0; i < n; i++) {
    const sp = sprite(`${id}_${i}`, g.rows(i * rows, rows));
    segs.push({ p: [0, i ? rows * 0.5 : 0, 0], r: [0, 0, 0], e: [{ ...put(sp, 0, 0, 0, 0.5, 0.55, true), f: 1 }], m: i ? "sway" : undefined, k: i });
  }
  const clasp = (x) => box(x, -0.45, -0.75, 1.3, 1.1, 1.6, "@1!");
  const first = { a: "body", p: [0, 0.1, 2.35], r: [0, 0, 0], e: [box(-5.05, -0.35, -0.35, 10.1, 0.85, 1.15, "#1b1f2b"), clasp(-4.6), clasp(3.3)], m: "cape", c: [chain(segs)] };
  items[id] = [first];
}
const fold = (x) => [0, 1, 1, 0, -1, -1, 0, 1, 1, 0, 0, 1, 1, 0, -1, -1, 0, 1, 1, 0][x];
{
  // Carbon: woven fibre and the big K.
  const g = new Grid(20, 32);
  const tone = ["#10131a", "#151923", "#1b202c", "#232a39"];
  g.fill(() => true, (x, y) => tone[1 + fold(x) * ((x + y) % 4 < 2 ? 1 : 0) + ((x + y) % 4 < 2 ? 0 : 0)] || tone[1]);
  g.fill((x) => x < 1 || x > 19, "#2f384b");
  g.rect(0, 0, 20, 1, "#2f384b");
  g.fill((x, y) => x > 1 && x < 19 && y > 1 && y < 2, "@0.6");
  const k = Grid.text(K, { W: "#f4f6fb", A: "@1!" });
  for (let y = 0; y < 11; y++) for (let x = 0; x < 8; x++) if (k.get(x, y)) {
    if (!k.get(x + 1, y + 1)) g.set(7 + x, 9 + y, "#07090d");
  }
  for (let y = 0; y < 11; y++) for (let x = 0; x < 8; x++) if (k.get(x, y)) g.set(6 + x, 8 + y, k.get(x, y));
  for (let i = 0; i < 3; i++) for (let x = 0; x < 20; x++) {
    const y = 24 + i * 2 - Math.round(Math.abs(x - 9.5) * 0.3) + 2;
    if (y < 31) g.set(x, y, ["@0.45", "@0.7", "@1!"][i]);
  }
  g.rect(0, 31, 20, 1, "@1!");
  cape("cape_k4zoku_carbon", g);
}
{
  // Cyber: printed circuit around a chip.
  const g = new Grid(20, 32);
  g.fill(() => true, (x, y) => (fold(x) > 0 ? "#0d1626" : "#0a111e"));
  g.fill((x, y) => (Math.floor(x) + Math.floor(y)) % 5 === 0 && Math.floor(y) % 3 === 0, "#122038");
  const dim = "@0.5", on = "@1!", hot = "+0.65!";
  const wire = (pts, col) => pts.slice(1).forEach(([x, y], i) => {
    const [a, b] = pts[i];
    for (let s = 0, n = Math.max(Math.abs(x - a), Math.abs(y - b)); s <= n; s++) g.set(a + Math.round(((x - a) * s) / n), b + Math.round(((y - b) * s) / n), col);
  });
  wire([[2, 1], [2, 6], [5, 9]], dim); wire([[17, 1], [17, 6], [14, 9]], dim);
  wire([[9, 1], [9, 7]], dim); wire([[1, 14], [4, 14]], dim); wire([[18, 14], [15, 14]], dim);
  wire([[5, 20], [2, 23], [2, 30]], dim); wire([[14, 20], [17, 23], [17, 30]], dim);
  wire([[8, 21], [8, 26], [5, 29]], dim); wire([[11, 21], [11, 26], [14, 29]], dim);
  [[2, 6], [17, 6], [1, 14], [18, 14], [2, 23], [17, 23], [8, 26], [11, 26], [9, 3]].forEach(([x, y]) => g.set(x, y, hot));
  g.rect(5, 8, 10, 13, "#101a2c");
  for (let x = 5; x < 15; x++) { g.set(x, 8, on); g.set(x, 20, on); }
  for (let y = 8; y < 21; y++) { g.set(5, y, on); g.set(14, y, on); }
  [[5, 8], [14, 8], [5, 20], [14, 20]].forEach(([x, y]) => g.set(x, y, hot));
  ["W..A", "W.A.", "WA..", "WW..", "W.W.", "W..W", "W..W"].forEach((r, y) => [...r].forEach((ch, x) => ch !== "." && g.rect(8 + x, 11 + y, 1, 1, ch === "W" ? "#eaf6ff!" : on)));
  g.rect(0, 0, 20, 1, on).rect(0, 31, 20, 1, on).rect(0, 30, 20, 1, dim);
  cape("cape_k4zoku_cyber", g);
}
{
  // Royal: velvet, gold braid and white fur.
  const g = new Grid(20, 32);
  const velvet = ["#25103f", "#2f1650", "#3b1d63"];
  g.fill(() => true, (x) => velvet[1 + fold(x)]);
  g.fill((x, y) => y > 5 && (Math.floor(x) + Math.floor(y)) % 6 === 0 && (Math.floor(x) - Math.floor(y) + 60) % 6 === 0, "#54308a");
  const gold = (x, y) => ["#fde68a", "#fbbf24", "#d98e12"][(x + y) % 3];
  g.fill((x, y) => (x < 2 || x > 18 || y > 30) && y > 4, gold);
  g.fill((x, y) => x > 2 && x < 18 && y > 28 && y < 29, "#b8740f");
  g.fill((x, y) => y < 5, (x, y) => ((x * 3 + y * 5) % 13 === 0 ? "#2a2433" : (x + y) % 4 === 0 ? "#dcd8e6" : "#f6f3fb"));
  g.rect(0, 4, 20, 1, "#c9c3d6");
  const crown = ["B...BB...B", "GB.BGGB.BG", "GGBGGGGBGG", "GGGGGGGGGG", "GAGGAAGGAG", "DDDDDDDDDD"];
  crown.forEach((r, y) => [...r].forEach((ch, x) => ch !== "." && g.set(5 + x, 12 + y, { B: "#fff3b0", G: "#fbbf24", A: "@1!", D: "#b8740f" }[ch])));
  ["..B..", ".BGB.", "..B.."].forEach((r, y) => [...r].forEach((ch, x) => { if (ch !== ".") { g.set(7 + x + 0, 21 + y, ch === "B" ? "#fbbf24" : "@1!"); } }));
  cape("cape_k4zoku_royal", g);
}
{
  // Pastel night sky: moon, stars and clouds.
  const g = new Grid(20, 32);
  const stops = [[0, "#3a2a6b"], [0.3, "#7a4fa3"], [0.58, "#f29ac6"], [0.8, "#fbc4d8"], [1, "#a9d4ff"]];
  const sky = (t) => { const i = Math.max(0, stops.findIndex(([s]) => s >= t) - 1); const [a, ca] = stops[i], [b, cb] = stops[i + 1]; return mix(ca, cb, (t - a) / (b - a)); };
  g.fill(() => true, (x, y) => sky(Math.min(1, Math.floor((y + ((x + y) % 2) * 0.9)) / 32)));
  g.fill((x, y) => Math.hypot(x - 13.5, y - 6.5) < 3.6 && Math.hypot(x - 15.2, y - 5.4) > 3.1, "#fff6d6!");
  const star = (x, y) => { [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].forEach(([a, b]) => g.set(x + a, y + b, a || b ? "#ffe3f3" : "#ffffff!")); };
  star(4, 5); star(6, 15); star(15, 17);
  [[9, 3], [2, 10], [9, 11], [17, 12], [12, 14], [3, 20], [10, 20], [17, 22]].forEach(([x, y]) => g.set(x, y, "#ffffff!"));
  const puff = (x, y, r, col) => g.fill((a, b) => Math.hypot(a - x, (b - y) * 1.25) < r, col);
  puff(3, 30, 4.4, "#ffffff"); puff(9, 31, 3.8, "#fdf0f8"); puff(15, 30, 4.6, "#ffffff"); puff(19, 31, 3.4, "#fdf0f8");
  g.fill((x, y) => y > 30.9, "#e3eeff");
  cape("cape_k4zoku_cozy", g);
}
{
  // Eclipse: the black sun and its corona.
  const g = new Grid(20, 32);
  g.fill(() => true, (x, y) => (fold(x) > 0 ? "#0c0d16" : "#08090f"));
  const cx = 10, cy = 13;
  g.fill((x, y) => {
    const a = Math.atan2(y - cy, x - cx), d = Math.hypot(x - cx, y - cy);
    return d < 7.2 + 2.3 * Math.max(0, Math.cos(a * 8)) ** 3;
  }, (x, y) => { const d = Math.hypot(x + 0.5 - cx, y + 0.5 - cy); return d < 6 ? "@1!" : d < 7.4 ? "@0.7!" : "@0.42!"; });
  g.ring(cx, cy, 0, 5.2, "+0.55!");
  g.ring(cx, cy, 0, 4.5, "#050509");
  g.fill((x, y) => Math.hypot(x - cx, y - cy) < 5.3 && Math.hypot(x - cx - 1, y - cy + 1) > 5.1, "#ffffff!");
  [[2, 3], [16, 2], [6, 2], [18, 8], [1, 9], [3, 22], [16, 23], [9, 25], [12, 28], [5, 28], [18, 27]].forEach(([x, y], i) => g.set(x, y, i % 3 ? "#8b90b5" : "+0.5!"));
  g.fill((x, y) => y > 30 - Math.round(Math.abs(Math.sin(x * 0.63)) * 2), "@0.45");
  g.rect(0, 31, 20, 1, "@1!");
  cape("cape_k4zoku_eclipse", g);
}

/* ==================== WINGS (left side, mirrored) ==================== */
const wing = (id, layers, children) => {
  items[id] = both(part("body", [1, 3, 2.35], [0, 0, 0], layers, { m: "flapL", ...(children ? { c: children } : {}) }));
};
{
  // Seraph: three rows of feathers, one over the other.
  const feather = (g, x, y, ang, len, w, light, shade) => {
    const a = (ang * Math.PI) / 180, x1 = x + Math.cos(a) * len, y1 = y + Math.sin(a) * len;
    g.line(x, y, x1, y1, w + 1.3, shade, w * 0.8 + 1.1);
    g.line(x + 0.35, y - 0.35, x1, y1, w, light, w * 0.7);
  };
  const arm = (t) => (t < 0.45 ? [1 + (t / 0.45) * 9, 15 - Math.sin((t / 0.45) * 1.57) * 9.5] : [10 + ((t - 0.45) / 0.55) * 13, 5.5 - Math.sin(((t - 0.45) / 0.55) * 1.9) * 1.8]);
  const row = (n, from, to, a0, a1, l0, l1, w, cols) => {
    const g = new Grid(38, 40);
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1), [x, y] = arm(from + (to - from) * t);
      const len = l0 + (l1 - l0) * Math.sin(t * 1.9) ;
      feather(g, x, y, a0 + (a1 - a0) * t, len, w, cols[0], cols[1]);
      const a = ((a0 + (a1 - a0) * t) * Math.PI) / 180;
      g.line(x + Math.cos(a) * len * 0.82, y + Math.sin(a) * len * 0.82, x + Math.cos(a) * len, y + Math.sin(a) * len, w * 0.7, cols[2]);
    }
    return g;
  };
  const far = row(9, 0.05, 1, 96, 28, 13, 20, 2.5, ["#d3def2!", "#8498c2!", "+0.55!"]);
  const mid = row(9, 0.05, 0.97, 92, 30, 8.5, 12, 2.4, ["#e6eefb!", "#9aaed3!", "#ffffff!"]);
  const near = row(9, 0.02, 0.95, 88, 32, 4.5, 6, 2.2, ["#ffffff!", "#b3c3e2!", "#ffffff!"]);
  for (let t = 0; t < 1; t += 0.02) { const [x, y] = arm(t); near.line(x, y, x + 0.1, y, 2.8, "#ffffff!"); }
  for (let t = 0; t < 1; t += 0.02) { const [x, y] = arm(t); near.set(x, y - 1.2, "+0.72!"); }
  wing("wings_angel", [
    put(sprite("angel_far", far), 0, -7, 0.9, 0.47, 0.5),
    put(sprite("angel_mid", mid), 0, -7, 0.45, 0.47, 0.5),
    put(sprite("angel_near", near), 0, -7, -0.05, 0.47, 0.6),
  ].map((e, i) => ({ ...e, z: round([0, 0.5, 1][i]) })));
}
{
  // End dragon: bones, scalloped skin and glowing veins.
  const w = [14, 5], tips = [[37, 7], [35, 19], [26, 29], [14, 32], [3, 25]];
  const skin = new Grid(40, 36), bone = new Grid(40, 36);
  const edge = [];
  tips.forEach(([x, y], i) => {
    edge.push([x, y]);
    if (tips[i + 1]) {
      const [a, b] = tips[i + 1], mx = (x + a) / 2, my = (y + b) / 2;
      for (const [s, k] of [[0.25, 0.16], [0.5, 0.24], [0.75, 0.16]]) edge.push([x + (a - x) * s + (w[0] - mx) * k, y + (b - y) * s + (w[1] - my) * k]);
    }
  });
  skin.poly([w, ...edge, [1, 17]], (x, y) => { const d = Math.hypot(x - w[0], y - w[1]); return ["#151726", "#1b1d31", "#22253d", "#2a2d4a"][Math.min(3, Math.floor(d / 8.5))]; });
  skin.edge("#3a3f63");
  tips.slice(0, 4).forEach(([x, y], i) => {
    const [a, b] = tips[i + 1], mx = (x + a) / 2, my = (y + b) / 2;
    skin.line(w[0] + 2, w[1] + 2, w[0] + (mx - w[0]) * 0.62, w[1] + (my - w[1]) * 0.62, 1, "@0.85!");
    skin.line(w[0] + (mx - w[0]) * 0.35, w[1] + (my - w[1]) * 0.35, w[0] + (x - w[0]) * 0.55, w[1] + (y - w[1]) * 0.55, 0.9, "@0.55!");
  });
  const limb = (x0, y0, x1, y1, a, b) => { bone.line(x0, y0, x1, y1, a, "#0c0d14", b); bone.line(x0 - 0.2, y0 - 0.5, x1, y1 - 0.3, a * 0.5, "#454b6b", b * 0.4); };
  tips.slice(0, 4).forEach(([x, y]) => limb(w[0], w[1], x, y, 2.3, 1.1));
  limb(1, 16, 7, 8, 3.6, 3.2); limb(7, 8, w[0], w[1], 3.2, 2.8);
  bone.line(w[0], w[1], w[0] + 1.5, 0.5, 2, "#d8dcec", 0.8);
  tips.slice(0, 4).forEach(([x, y]) => bone.set(x, y, "@1!"));
  bone.ring(7, 8, 0, 1.4, "@1!");
  wing("wings_dragon", [put(sprite("dragon_skin", skin), 0, -7.4, 0.35, 0.47, 0.35), put(sprite("dragon_bone", bone), 0, -7.4, 0, 0.47, 1.05)]);
}
{
  // Phantom: two joints, torn edge.
  const inner = new Grid(19, 24), tip = new Grid(21, 24);
  const torn = (x, base) => base + [0, 2, 3, 1, 4, 2, 0, 3, 5, 2, 1, 3, 0, 2, 4, 1, 3, 0, 2, 1, 0][Math.floor(x) % 21];
  const paint = (x, y, top) => ["#56659c", "#46538a", "#384374", "#2b345c", "#212849"][Math.min(4, Math.floor(Math.max(0, y - top) / 3))];
  inner.fill((x, y) => y > 6 - x * 0.16 && y < torn(x, 17 - x * 0.12), (x, y) => paint(x, y, 6 - x * 0.16));
  tip.fill((x, y) => y > 3 + x * 0.1 && y < torn(x + 7, 15 - x * 0.62) && y < 22 - x * 0.55, (x, y) => paint(x, y, 3 + x * 0.1));
  inner.edge("@0.8!", (x, y) => y > 9); tip.edge("@0.8!", (x, y) => y > 6);
  for (const x of [5, 11, 16]) inner.line(x, 7, x - 1.5, 15, 0.9, "#6d7dba");
  for (const x of [4, 9, 14]) tip.line(x, 4, x + 1, 11 - x * 0.3, 0.9, "#6d7dba");
  inner.line(0, 6.3, 19, 3.5, 1.9, "#1a2040"); tip.line(0, 3.4, 20, 5.4, 1.9, "#1a2040", 0.9);
  inner.line(0, 5.7, 19, 2.9, 0.8, "#8696d6"); tip.line(0, 2.9, 20, 5, 0.8, "#8696d6");
  [[3, 11], [9, 10], [14, 11]].forEach(([x, y]) => inner.set(x, y, "+0.5!"));
  [[3, 8], [8, 8]].forEach(([x, y]) => tip.set(x, y, "+0.5!"));
  wing("wings_phantom", [put(sprite("phantom_in", inner), 0, -4.5, 0, 0.5, 0.75)], [{ p: [9.4, -4.5, 0.05], r: [0, 0, 0], e: [put(sprite("phantom_tip", tip), 0, 0, 0, 0.5, 0.65)], m: "tipL" }]);
}
{
  // Cyber: blades of light floating around a core.
  const blade = (n) => {
    const g = new Grid(n, 7);
    g.poly([[0, 2], [n - 9, 0], [n, 3.4], [n - 6, 7], [2, 5.4]], "#151b2a");
    g.fill((x, y) => g.get(Math.floor(x), Math.floor(y)) && y < 2.9 && x < n - 5, "#222b41");
    g.edge("@1!");
    g.line(4, 3.6, n - 7, 3.6, 0.9, "+0.7!");
    for (let x = 6; x < n - 8; x += 5) g.set(x, 5, "@0.6!");
    return sprite("blade_" + n, g);
  };
  const list = [[-62, 30, 0.2], [-38, 36, 0.5], [-15, 33, 0.8], [9, 26, 1.1], [34, 19, 1.4]];
  const hub = Grid.text(["..AAA..", ".ADDDA.", "ADDWDDA", "ADWWWDA", "ADDWDDA", ".ADDDA.", "..AAA.."], { A: "@1!", D: "#151b2a", W: "+0.75!" });
  wing("wings_cyber", [put(sprite("cyber_hub", hub), -0.6, -1.7, 0, 0.5, 1.2)],
    list.map(([r, n, z], i) => ({ p: [0.9, 0, z * 0.35], r: [0, 0, r], e: [put(blade(n), 1.5, -1.6, 0, 0.47, 0.45)], m: "blade", k: i })));
}

/* ==================== HEAD ==================== */
{
  const pal = { Y: "#fff2a8", G: "#fccb3a", O: "#eba313", D: "#a9650b", A: "@1!", H: "+0.7!", R: "#f5f0ff" };
  const face = Grid.text([
    ".........H.........",
    ".........A.........",
    "Y...Y...YGY...Y...Y",
    "G...G...YGO...G...G",
    "YG.YGO.YGGGO.YGO.GO",
    "YGGGGOYGGGGGOGGGGGO",
    "YYYYYYYYYYYYYYYYYYY",
    "GGRGGGGGHAAGGGGRGGG",
    "GGGGAGGGAAAGGGAGGGG",
    "OOROOOOOOAOOOOOROOO",
    "DDDDDDDDDDDDDDDDDDD",
  ], pal);
  const sp = sprite("crown", face);
  const side = (ry) => part("head", [0, -6.9, 0], [0, ry, 0], [put(sp, 0, -5.4, -4.85, 0.51, 0.55, true)]);
  items.hat_crown = [0, 90, 180, 270].map(side).concat(
    part("head", [0, -8, 0], [0, 0, 0], [box(-4.1, -1.3, -4.1, 8.2, 1.4, 8.2, "@0.42"), box(-3.1, -2.1, -3.1, 6.2, 0.9, 6.2, "@0.5"), box(-1.9, -2.7, -1.9, 3.8, 0.7, 3.8, "@0.58")])
  );
}
{
  const g = new Grid(26, 26);
  g.ring(13, 13, 8.9, 12.6, "@0.75!").ring(13, 13, 9.7, 11.9, "@1!").ring(13, 13, 10.4, 11.3, "+0.75!");
  const rays = new Grid(26, 26);
  for (let i = 0; i < 8; i++) { const a = (i * Math.PI) / 4; rays.line(13 + Math.cos(a) * 10.5, 13 + Math.sin(a) * 10.5, 13 + Math.cos(a) * 13, 13 + Math.sin(a) * 13, 1.6, "+0.6!", 0.8); }
  items.hat_halo = [part("head", [0, -11.4, 0.6], [0, 0, 0], [], { m: "bob", c: [{ p: [0, 0, 0], r: [78, 0, 0], e: [], c: [{ p: [0, 0, 0], r: [0, 0, 0], m: "turn", e: [put(sprite("halo", g), 0, -6.11, -0.35, 0.47, 0.75, true), put(sprite("halo_rays", rays), 0, -6.11, -0.15, 0.47, 0.35, true)] }] }] })];
}
{
  const seg = (w, h, col, r, band) => ({ p: [0, 0, 0], r, e: [box(-w / 2, -h, -w / 2, w, h + 0.25, w, col), ...(band ? [box(-w / 2 - 0.14, -0.4, -w / 2 - 0.14, w + 0.28, 0.5, w + 0.28, band)] : [])], h });
  const segs = [seg(2.2, 1.3, "#20222e", [-16, 0, 34], "@0.9!"), seg(1.95, 1.35, "#2b2e3d", [6, 0, -13]), seg(1.65, 1.35, "@0.5", [7, 0, -14], "#14151d"), seg(1.3, 1.3, "@0.85", [7, 0, -12]), seg(0.95, 1.2, "@1.1!", [7, 0, -9]), seg(0.55, 1, "+0.65!", [6, 0, -6])];
  for (let i = 1; i < segs.length; i++) segs[i].p = [0, round(-segs[i - 1].h), 0];
  segs.forEach((s) => delete s.h);
  const horn = { ...chain(segs), a: "head", p: [2.7, -7.5, -2.4] };
  items.hat_horns = both(horn);
}
{
  const fur = { F: "#1f2130", L: "#3a3e58", S: "#15161f" };
  const outer = Grid.text([".....LL...", "....LFFL..", "....LFFL..", "...LFFFFL.", "...LFFFFL.", "..LFFFFFFL", "..LFFFFFFL", ".LFFFFFFFL", ".LFFFFFFFS", "LFFFFFFFFS"], fur);
  const inner = Grid.text(["..A..", "..AA.", ".HAA.", ".HAAB", "HAAAB", "HAAAB", "AAAAB"], { A: "@1", H: "+0.45", B: "@0.7" });
  const tuft = Grid.text(["W..", "WW.", ".WW"], { W: "#f6eef8" });
  items.hat_cat_ears = both(part("head", [2.5, -7.6, -0.6], [0, -14, 9], [
    put(sprite("ear_out", outer), 0.3, -4.9, -0.5, 0.5, 1.3, true),
    put(sprite("ear_in", inner), 0.5, -3.7, -0.72, 0.5, 0.35, true),
    put(sprite("ear_tuft", tuft), -0.9, -1.6, -0.95, 0.42, 0.3),
  ], { m: "ear" }));
}
{
  const cloth = new Grid(19, 4);
  cloth.fill(() => true, (x, y) => (y === 0 ? "#333a50" : y === 3 ? "#0e1118" : (x + y) % 3 ? "#191d2a" : "#222839"));
  const sp = sprite("band", cloth);
  const plate = Grid.text([".SSSSSSSSSSSS.", "SHMMMWMMAMMMMD", "SMRMMWMAMMMRMD", "SMMMMWAMMMMMMD", "SMRMMWMAMMMRMD", "SMMMMWMMAMMMMD", ".DDDDDDDDDDDD."], { S: "#e8edf6", H: "#ffffff", M: "#9aa6bd", D: "#5b667d", R: "#3c4559", W: "#10131b", A: "@0.9!" });
  const tail = (w, i, last) => {
    const g = new Grid(w, 5);
    g.fill(() => true, (x, y) => (x === 0 || x === w - 1 ? "@0.6" : y === 2 && i === 1 ? "#f4f6fb" : "@0.95"));
    if (last) for (let x = 0; x < w; x++) if (x % 2) g.c[4][x] = null;
    return sprite(`bandtail_${i}`, g);
  };
  const ribbon = (rx, rz, k) => ({ ...chain([0, 1, 2].map((i) => ({ p: [0, i ? 2.1 : 0, 0], r: i ? [-7, 0, 0] : [rx, 0, rz], e: [put(tail(4, i, i === 2), 0, 0, 0, 0.44, 0.35, true)], m: "sway", k: i + k }))), a: "head" });
  items.hat_bandana = [0, 90, 180, 270].map((ry) => part("head", [0, -6.9, 0], [0, ry, 0], [put(sp, 0, 0, -4.75, 0.5, 0.4, true)])).concat(
    part("head", [0, -7.45, -5.1], [0, 0, 0], [put(sprite("band_plate", plate), 0, 0, -0.1, 0.44, 0.5, true)]),
    part("head", [0, -6.8, 4.7], [0, 0, 0], [box(-1.1, 0, 0, 2.2, 1.7, 0.9, "@0.8"), box(-0.45, -0.15, 0.2, 0.9, 2, 0.95, "@1.05")]),
    { ...ribbon(26, 17, 0), p: [-0.7, -5.5, 5.1] }, { ...ribbon(20, -15, 1), p: [0.7, -5.5, 5.1] }
  );
}

/* ==================== FACE ==================== */
{
  const glass = (w, hl) => {
    const g = new Grid(w, 6);
    g.fill(() => true, (x, y) => ["+0.5!/0.9", "+0.2!/0.86", "@1!/0.84", "@0.92!/0.84", "@0.78!/0.86", "@0.6!/0.9"][y]);
    hl.forEach((x) => { for (let y = 0; y < 6; y++) { g.set(x - y + 5, y, "+0.75!/0.92"); if (x % 2) g.set(x - y + 6, y, "+0.5!/0.9"); } });
    return g;
  };
  const front = glass(20, [1, 11]), frame = new Grid(20, 8);
  frame.rect(0, 0, 20, 1, "#2b3247").rect(0, 7, 20, 1, "#131722").rect(8, 7, 4, 1, "@1!");
  frame.rect(0, 0, 1, 8, "#1d2333").rect(19, 0, 1, 8, "#1d2333");
  const dial = Grid.text([".DDD.", "DAAAD", "DAHAD", "DAAAD", ".DDD."], { D: "#39425c", A: "@1!", H: "+0.8!" });
  items.face_visor = [
    part("head", [0, -5.6, 0], [0, 0, 0], [put(sprite("visor", front), 0, 0, -5.05, 0.475, 0.5, true), put(sprite("visor_frame", frame), 0, -0.45, -5.2, 0.475, 0.75, true)]),
    ...both(part("head", [4.3, -5.6, 0], [0, 0, 0], [
      box(0, 0, -4.5, 0.55, 2.4, 2.6, "@0.9!/0.84"), box(0, -0.45, -4.5, 0.65, 0.5, 6, "#2b3247"), box(0, 2.4, -4.5, 0.65, 0.45, 4, "#131722"),
      box(-0.05, -0.55, -1.4, 1.25, 3.5, 3, "#1d2333"),
    ], { c: [{ p: [1.2, 1.2, 0.1], r: [0, 90, 0], e: [put(sprite("visor_dial", dial), 0, -1.25, -0.05, 0.5, 0.25, true)] }] })),
  ];
}
{
  const g = Grid.text([
    "KKKKKKKKKKKKKKKKKK",
    "KKGKKKKKKKKGKKKKKK",
    ".KWGKKKK..KWGKKKK.",
    ".KKWGKKK..KKWGKKK.",
    ".KKKWGTK..KKKWGTK.",
    "..KKTTT....KKTTT..",
  ], { K: "#0c0e14", G: "#3c4358", W: "#f6f8fc", T: "@0.4" });
  items.face_shades = [
    part("head", [0, -5.35, 0], [0, 0, 0], [put(sprite("shades", g), 0, 0, -5.05, 0.52, 0.6, true)]),
    ...both(part("head", [4.15, -5.35, 0], [0, 0, 0], [box(0, 0, -4.9, 0.5, 0.95, 6.6, "#0c0e14"), box(0.02, 0.35, 1, 0.5, 1.4, 0.8, "#0c0e14"), box(0.3, 0.3, -4.2, 0.3, 0.35, 1.2, "@1!")])),
  ];
}
{
  const pal = { K: "#171a25", L: "#2c3245", M: "#20253a", V: "#07080c", A: "@1!", H: "+0.5!", S: "#0f1119" };
  const front = Grid.text([
    "......LLLLLL......",
    "LLL.LLKKKKKKLL.LLL",
    "KKKLKKKKLLKKKKLKKK",
    "KKKKKKKLLLLKKKKKKK",
    "AAAKKMVVVVVVMKKAAA",
    "KKAAKMMMMMMMMKAAKK",
    "SKKHKMVVVVVVMKHKKS",
    "SSKKKMMMMMMMMKKKSS",
    ".SSSSSSSSSSSSSSSS.",
  ], pal);
  const can = Grid.text([".LLL.", "LKKKL", "LKAKL", "LKKKL", ".LLL."], pal);
  items.face_mask = [
    part("head", [0, -4.1, 0], [0, 0, 0], [put(sprite("mask", front), 0, 0, -5, 0.52, 0.75, true)]),
    ...both(part("head", [4.15, -3.55, 0], [0, 0, 0], [box(0, 0, -4.6, 0.55, 3.3, 3.4, "#171a25"), box(0.05, 0.9, -4.5, 0.58, 0.45, 3.2, "@1!"), box(0, 0.2, -1.3, 0.45, 1, 5.9, "#20253a")])),
    part("head", [0, -3.35, 4.2], [0, 0, 0], [box(-4.5, 0, 0, 9, 1, 0.45, "#20253a")]),
    ...both(part("head", [3.1, -1.3, -4.7], [8, -28, 0], [box(-1.15, -1.15, -1.1, 2.3, 2.3, 1.6, "#2c3245"), put(sprite("mask_can", can), 0, -1.25, -1.4, 0.5, 0.35, true)])),
  ];
}
{
  const star = (c, h) => Grid.text(["...C...", "...C...", "..CHC..", "CCHHHCC", "..CHC..", "...C...", "...C..."], { C: c, H: h });
  const pink = sprite("star_pink", star("#f9a8d4!", "#fff1f8!")), blue = sprite("star_blue", star("#93c5fd!", "#f0f8ff!")), gold = sprite("star_gold", star("#fde68a!", "#fffbe8!"));
  const cheek = sprite("cheek", Grid.text([".PP.", "PQPQ", ".PP."], { P: "#f78fbf/0.75", Q: "#ffd0e6/0.85" }));
  const fly = (sp, x, y, z, s, k, rz) => part("head", [x, y, z], [0, 0, rz], [put(sp, 0, -3.5 * s, 0, s, 0.45, true)], { m: "twinkle", k });
  items.face_blush = [
    part("head", [0, -2.5, 0], [0, 0, 0], [put(cheek, -2.8, 0, -4.62, 0.5, 0.15, true), put(cheek, 2.8, 0, -4.62, 0.5, 0.15, true)]),
    fly(pink, -5.4, -5.2, -4.4, 0.42, 0, 0), fly(blue, 5.3, -2.6, -4.6, 0.38, 1, 0), fly(gold, 5.1, -7.2, -3.6, 0.3, 2, 0), fly(blue, -4.9, -1.2, -5, 0.26, 3, 0), fly(pink, 2.4, -9.4, -3.4, 0.26, 4, 0),
  ];
}

/* ==================== BACK & STYLE ==================== */
{
  const saya = new Grid(4, 33), grip = new Grid(3, 12);
  saya.fill(() => true, (x, y) => ["#2f364c", "#1a1e2c", "#141724", "#0d0f17"][x]);
  for (const y of [3, 4, 12, 13, 26]) saya.rect(0, y, 4, 1, y % 2 ? "@1" : "@0.7");
  for (const y of [16, 19, 22]) saya.set(1, y, "@1!").set(2, y + 1, "@0.7!");
  saya.rect(0, 30, 4, 3, "#e0a92a").rect(0, 30, 4, 1, "#fbe08a");
  grip.fill(() => true, (x, y) => { const k = y % 4; return (k === 0 && x === 1) || (k === 2 && x !== 1) ? "#eef1f8" : k === 1 || k === 3 ? "#262b3c" : "@0.8"; });
  const guard = Grid.text([".GGGGG.", "GOOOOOG", "GOAOAOG", "GOOOOOG", "GOAOAOG", "GOOOOOG", ".GGGGG."], { G: "#fbd75f", O: "#a9700f", A: "@1!" });
  const cord = (i) => ({ p: [0, i ? 1.7 : 0, 0], r: [i ? -6 : 10, 0, i ? 0 : -30], e: [box(-0.28, 0, -0.2, 0.56, 1.8, 0.4, i % 2 ? "@0.75" : "@1")], m: "sway", k: i });
  items.outfit_hoodie_kz = [part("body", [0.3, 4.6, 2.75], [0, 0, 38], [
    put(sprite("saya", saya), 0, -4, 0, 0.44, 1.25, true),
    box(-0.5, -4.5, 0.2, 1, 0.6, 0.85, "#eef1f8"),
    put(sprite("grip", grip), 0, -10.4, 0.05, 0.46, 1.15, true),
    box(-0.8, -11, -0.05, 1.6, 0.7, 1.35, "#fbd75f"), box(-0.35, -11.25, 0.25, 0.7, 0.4, 0.75, "@1!"),
  ], { m: "overcape", c: [
    { p: [0, -4.55, 0.65], r: [90, 0, 0], e: [put(sprite("tsuba", guard), 0, -1.75, -0.25, 0.5, 0.5, true)] },
    { p: [0, -2.4, 1.2], r: [0, 0, 0], e: [box(-1.05, 0, -0.15, 2.1, 0.75, 0.5, "@1.05")], c: [chain([0, 1, 2].map(cord))] },
  ] })];
}
{
  const core = Grid.text([".LLL.", "LAAAL", "LAHAL", "LAAAL", ".LLL."], { L: "#3a4260", A: "@1!", H: "+0.8!" });
  const fin = Grid.text([".....LLLL.", "...LLMMMML", "..LMMAAAAM", ".LMMAMMMMM", "LMMMMMMMMM"], { L: "#4a5475", M: "#222840", A: "@1!" });
  items.outfit_jacket_tech = both(part("armL", [0, 0, 0], [0, 0, 5], [
    box(-1.5, -3.3, -3, 5.6, 1, 6, "#2a3148"), box(-1.55, -2.45, -3.08, 5.75, 0.38, 6.16, "@1!"),
    box(-0.9, -3.9, -2.4, 4.3, 0.7, 4.8, "#39425f"),
    box(3.3, -2.9, -2.8, 1.25, 3.1, 5.6, "#222840"), box(3.35, 0, -2.86, 1.32, 0.36, 5.72, "@1!"),
    box(3.15, 0.5, -2.5, 1.05, 2.1, 5, "#1a1f31"), box(3.2, 2.45, -2.55, 1.1, 0.3, 5.1, "@0.65!"),
    box(3.05, 2.9, -2.2, 0.85, 1.4, 4.4, "#141826"),
  ], { c: [
    { p: [4.55, -1.3, 0], r: [0, 90, 0], e: [put(sprite("pad_core", core), 0, -1.4, -0.1, 0.55, 0.4, true)] },
    { p: [1.2, -6.1, 0], r: [0, 90, 0], e: [put(sprite("pad_fin", fin), 0, 0, -0.35, 0.5, 0.7, true)] },
  ] }));
}
{
  const knit = (w, h, off = 0) => {
    const g = new Grid(w, h);
    g.fill(() => true, (x, y) => ((x + (y % 2)) % 2 ? "@1" : "@0.82"));
    g.fill((x, y) => (Math.floor(x + y * 0.5) + off) % 9 < 2, (x, y) => ((x + y) % 2 ? "#f6f7fb" : "#dfe3ee"));
    for (let x = 0; x < w; x++) { g.set(x, 0, "+0.25"); g.set(x, h - 1, "@0.62"); }
    return g;
  };
  const long = sprite("scarf_long", knit(20, 5)), short = sprite("scarf_short", knit(14, 5, 3)), up = sprite("scarf_up", knit(18, 4, 5)), upS = sprite("scarf_up_s", knit(13, 4, 2));
  const roll = (a, b, hw, hd, y, px) => [0, 180].map((ry) => part("body", [0, y, 0], [0, ry, 0], [put(a, 0, 0, -hd, px, 0.9, true)])).concat([90, 270].map((ry) => part("body", [0, y, 0], [0, ry, 0], [put(b, 0, 0, -hw, px, 0.9, true)])));
  const tail = (i, last) => {
    const g = new Grid(6, 5);
    g.fill(() => true, (x, y) => (x === 0 || x === 5 ? "@0.66" : (x + y) % 2 ? "@1" : "@0.82"));
    if (i === 1 || i === 3) g.rect(0, 1, 6, 2, "#f6f7fb");
    if (last) { g.rect(0, 2, 6, 3, "#eceff6"); for (let y = 3; y < 5; y++) for (const x of [1, 3, 5]) g.c[y][x] = null; }
    return sprite("scarf_tail" + i, g);
  };
  const hang = (n, rx, rz, k) => chain(Array.from({ length: n }, (_, i) => ({ p: [0, i ? 2.2 : 0, 0], r: i ? [-3, 0, 0] : [rx, 0, rz], e: [put(tail(i === n - 1 ? 9 : i, i === n - 1), 0, 0, 0, 0.47, 0.6, true)], m: "sway", k: i + k })));
  items.outfit_jersey_esport = [
    ...roll(long, short, 4.75, 3.35, 0.35, 0.48),
    ...roll(up, upS, 4.3, 3.0, -0.75, 0.48).map((q) => ({ ...q, r: [q.r[0], q.r[1], 0] })),
    part("body", [2.3, 1.2, -3.5], [0, 0, 0], [box(-1.5, -0.9, -0.55, 3, 2.3, 1, "@0.9"), box(-1.1, -0.5, -0.75, 2.2, 1.5, 0.4, "+0.2")]),
    { ...hang(3, -5, -6, 2), a: "body", p: [2.3, 2.3, -3.75], m: undefined },
    { ...hang(5, 20, 7, 0), a: "body", p: [-2.2, 1.4, 3.4], m: "overcape2" },
    { ...hang(4, 15, -9, 1), a: "body", p: [0.6, 1.4, 3.5], m: "overcape2" },
  ];
}

/* ==================== AURAS ==================== */
{
  const g = new Grid(48, 48), c = 24, inner = new Grid(30, 30);
  g.ring(c, c, 21.6, 23.9, "@0.8!").ring(c, c, 22.5, 23.3, "+0.55!").ring(c, c, 16.6, 17.7, "@0.9!");
  for (let i = 0; i < 12; i++) {
    const a = (i * Math.PI) / 6, at = (r, o = 0) => [c + Math.cos(a + o) * r, c + Math.sin(a + o) * r];
    if (i % 3 === 0) { const t = at(20.8), l = at(18.2, 0.1), r = at(18.2, -0.1); g.poly([t, l, at(17.4), r], "+0.7!"); } else { g.line(...at(18.7, -0.07), ...at(20.7, 0.03), 1, "@1!"); g.line(...at(18.7, 0.07), ...at(19.9, 0.07), 1, "@1!"); }
  }
  inner.ring(15, 15, 13.7, 14.8, "@0.85!");
  for (const o of [0, Math.PI]) for (let i = 0; i < 3; i++) { const p = (k) => [15 + Math.cos(o + (k * 2 * Math.PI) / 3) * 13.8, 15 + Math.sin(o + (k * 2 * Math.PI) / 3) * 13.8]; inner.line(...p(i), ...p(i + 1), 1.1, "@1!"); }
  inner.ring(15, 15, 0, 1.6, "+0.7!");
  const mote = (i, r, y, s) => ({ p: [0, y, 0], r: [0, i * 72, 0], e: [box(-s / 2, 0, r, s, s * 1.8, s, i % 2 ? "+0.5!" : "@1!")], m: "bob", k: i });
  items.aura_ring = [
    part("root", [0, 23.72, 0], [0, 0, 0], [], { m: "spin", c: [{ p: [0, 0, 0], r: [90, 0, 0], e: [put(sprite("rune_out", g), 0, -9.6, 0, 0.4, 0.12, true)] }, ...[0, 1, 2, 3, 4].map((i) => mote(i, 7.6, -2 - (i * 1.7) % 5, 0.5))] }),
    part("root", [0, 23.3, 0], [0, 0, 0], [], { m: "spinR", c: [{ p: [0, 0, 0], r: [90, 0, 0], e: [put(sprite("rune_in", inner), 0, -6, 0, 0.4, 0.12, true)] }] }),
  ];
}
{
  const gem = sprite("gem", Grid.text(["...H...", "..HHA..", ".HHAAB.", "HHAAABB", "HHAAABB", "HHAAABB", ".HAABB.", "..ABB..", "...B..."], { H: "+0.75!", A: "@1!", B: "@0.62!" }));
  const shard = (ang, y, r, s, k) => ({ p: [0, y, 0], r: [0, ang, 0], e: [], m: "bob", k, c: [
    { p: [0, 0, r], r: [0, 0, 8], e: [put(gem, 0, -4.5 * s, -0.25, s, 0.5, true)], c: [{ p: [0, 0, 0], r: [0, 90, 0], e: [put(gem, 0, -4.5 * s, -0.25, s, 0.5, true)] }] },
  ] });
  const dot = (ang, y, r, s, col) => ({ p: [0, y, 0], r: [0, ang, 0], e: [box(-s / 2, -s / 2, r, s, s, s, col)] });
  const orbit = (n, y, r, s, dir, from) => part("root", [0, y, 0], [dir * 9, 0, dir * 7], [], { c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [], m: dir > 0 ? "spin" : "spinR", c: Array.from({ length: n }, (_, i) => i).flatMap((i) => {
    const a = from + (i * 360) / n;
    return [shard(a, 0, r, s, i), dot(a - dir * 15, 0, r, s * 1.9, "@1!"), dot(a - dir * 27, 0, r, s * 1.35, "@0.8!"), dot(a - dir * 37, 0, r, s * 0.9, "@0.6!")];
  }) }] });
  items.aura_sparks = [orbit(3, 15, 9.6, 0.42, 1, 0), orbit(3, 3, 8.6, 0.34, -1, 40)];
}

/* ==================== SECOND SERIES ==================== */
/** Something round made of boxes. */
const disc = (y, h, r, col, x = 0, z = 0) => [[1, 0.4], [0.76, 0.76], [0.4, 1]].map(([a, b]) => box(x - r * a, y, z - r * b, 2 * r * a, h, 2 * r * b, col));
/** Square with worn corners, for the hats. */
const slab = (y, h, r, col) => [[1, 0.7], [0.86, 0.86], [0.7, 1]].map(([a, b]) => box(-r * a, y, -r * b, 2 * r * a, h, 2 * r * b, col));
/** Symmetric drawing, from its left half. */
const sym = (rows, pal) => Grid.text(rows.map((r) => r + [...r].reverse().join("")), pal);
const flipped = (e) => ({ ...e, f: 1 });
const SMALL_K = ["W..A", "W.A.", "WA..", "WW..", "W.W.", "W..W", "W..W"];
const smallK = sprite("small_k", Grid.text(SMALL_K, { W: "#f4f6fb!", A: "@1!" }));
const flame = (name, pal) => sprite(name, Grid.text(["...O...", "...O...", "..OO.O.", ".OOYOO.", ".OYYYO.", "OOYWYOO", "OYWWWYO", "OYWWWYO", ".OYWYO.", "..OOO.."], pal));
const cross = (sp, y, px) => [0, 90].map((ry) => ({ p: [0, 0, 0], r: [0, ry, 0], e: [put(sp, 0, y, -0.15, px, 0.3, true)] }));

{
  // Flames climbing from the bottom of the cape.
  const g = new Grid(20, 32);
  g.fill(() => true, (x) => (fold(x) > 0 ? "#1d1219" : "#150d13"));
  const top = (x, base, amp, ph) => base - amp * Math.abs(Math.sin(x * 0.52 + ph)) ** 1.6 - amp * 0.45 * Math.abs(Math.sin(x * 1.27 + ph));
  [[21, 9, 0.4, "#8f1d14!"], [23.5, 8.5, 0.9, "#d9431a!"], [27, 8, 0.2, "#ff8a1f!"], [30, 7, 1.1, "#ffc93d!"], [32.5, 5, 0.6, "#fff3b8!"]].forEach(([b, a, ph, col]) => g.fill((x, y) => y > top(x, b, a, ph), col));
  [[4, 7, 1], [13, 5, 0], [9, 9, 1], [16, 10, 0], [6, 3, 0], [11, 12, 1]].forEach(([x, y, k]) => g.set(x, y, k ? "#ff8a1f!" : "#ffc93d!"));
  g.rect(0, 0, 20, 1, "#5a1a16");
  cape("cape_flames", g);
}
{
  // Cherry blossom branch on a night sky.
  const g = new Grid(20, 32);
  g.fill(() => true, (x, y) => mix(fold(x) > 0 ? "#232b4d" : "#1e2542", "#5b3a66", Math.floor(y / 4) / 8));
  g.fill((x, y) => Math.hypot(x - 6, y - 8) < 4.2, "#fde7ea!");
  g.line(20, 4, 11, 9, 1.8, "#3a2230", 1.2); g.line(12, 8.5, 5, 14, 1.3, "#3a2230", 0.9); g.line(14, 7.5, 15, 15, 1.1, "#3a2230", 0.8);
  const bloom = (x, y) => { [[1, 0], [-1, 0], [0, 1], [0, -1]].forEach(([a, b]) => g.set(x + a, y + b, "#ff9ec4")); g.set(x + 1, y + 1, "#f47bad"); g.set(x - 1, y - 1, "#ffc4dc"); g.set(x, y, "#fff2a8"); };
  [[17, 4], [13, 7], [9, 11], [5, 14], [15, 14], [17, 9]].forEach(([x, y]) => bloom(x, y));
  [[3, 19], [8, 17], [12, 20], [16, 19], [6, 23], [14, 25], [2, 26], [10, 27], [17, 23]].forEach(([x, y], i) => { g.set(x, y, "#ff9ec4"); if (i % 2) g.set(x + 1, y, "#ffc4dc"); });
  g.fill((x, y) => y > 29.6 - Math.sin(x * 0.7) * 0.9, (x, y) => ((x + y) % 3 ? "#f47bad" : "#ffc4dc"));
  cape("cape_sakura", g);
}
{
  // Butterfly: two lobes, dark edge, veins and spots.
  const g = new Grid(36, 42);
  const lobe = (cx, cy, a, b, rot) => (x, y) => { const c = Math.cos(rot), s = Math.sin(rot), u = (x - cx) * c + (y - cy) * s, v = -(x - cx) * s + (y - cy) * c; return (u / a) ** 2 + (v / b) ** 2; };
  const up = lobe(18, 13, 18, 9.5, -0.5), low = lobe(12, 29, 12, 8, 0.7);
  const paint = (f) => {
    g.fill((x, y) => f(x, y) < 1, "#12141f");
    g.fill((x, y) => f(x, y) < 0.74, (x, y) => { const d = Math.hypot(x, y - 20); return d < 10 ? "+0.55!" : d < 17 ? "@1!" : "@0.72!"; });
  };
  paint(low); paint(up);
  [[33, 3], [34, 11], [30, 18]].forEach(([x, y]) => g.line(1, 20, x, y, 0.9, "#12141f"));
  [[20, 34], [11, 37]].forEach(([x, y]) => g.line(1, 22, x, y, 0.9, "#12141f"));
  [[31, 7], [30, 10], [27, 5], [26, 14], [18, 35], [15, 36], [20, 31]].forEach(([x, y]) => g.get(x, y) && g.set(x, y, "#ffffff!"));
  wing("wings_butterfly", [put(sprite("butterfly", g), 0, -9.4, 0, 0.47, 0.45)]);
}
{
  // Phoenix: long feathers of fire, from red to white.
  const arm = (t) => [1 + t * 21, 16 - Math.sin(t * 2.1) * 11];
  const row = (n, a0, a1, l0, l1, w, out, mid, hot) => {
    const g = new Grid(40, 42);
    for (let i = 0; i < n; i++) {
      const t = i / (n - 1), [x, y] = arm(t * 0.95 + 0.02), a = ((a0 + (a1 - a0) * t) * Math.PI) / 180, len = l0 + (l1 - l0) * Math.sin(t * 2), at = (k) => [x + Math.cos(a) * len * k, y + Math.sin(a) * len * k];
      g.line(x, y, ...at(1), w + 1.4, out, 0.7); g.line(x, y, ...at(0.8), w, mid, 0.6); g.line(x, y, ...at(0.45), w * 0.5, hot, 0.5);
    }
    return g;
  };
  const far = row(11, 100, 8, 15, 20, 3.4, "#b3261a!", "#e8501c!", "#ff8a1f!"), near = row(11, 94, 8, 8.5, 11, 3, "#ff8a1f!", "#ffc93d!", "#fff6cf!");
  for (let t = 0; t <= 1; t += 0.02) near.line(...arm(t), ...arm(Math.min(1, t + 0.02)), 2.6, "#fff6cf!");
  wing("wings_phoenix", [put(sprite("phoenix_far", far), 0, -7.5, 0, 0.47, 0.5), put(sprite("phoenix_near", near), 0, -7.5, 0.45, 0.47, 0.6)]);
}

/* ---------- hats ---------- */
const star5 = sprite("hat_star", Grid.text(["...Y...", "..YYY..", "YYYWYYY", ".YYYYY.", ".YY.YY.", ".Y...Y."], { Y: "#ffd34d!", W: "#fff6cf!" }));
{
  const card = sprite("ace", Grid.text(["WWWWW", "WWAWW", "WAAAW", "WAAAW", "WWAWW", "WWWWW"], { W: "#f4f6fb", A: "@1!" }));
  items.hat_tophat = [part("head", [0, -8.1, 0], [-4, 0, 6], [
    ...slab(-0.5, 0.8, 6.3, "#151722"), ...slab(-7.4, 7, 4.3, "#1e2130"), ...slab(-7.9, 0.7, 4.7, "#2c3045"), ...slab(-2.3, 1.6, 4.45, "@1"),
    box(-1.3, -2.6, -4.85, 2.6, 2.2, 0.5, "#fbd75f"), box(-0.7, -2.05, -4.95, 1.4, 1.1, 0.3, "#171a25"),
  ], { c: [{ p: [2.9, -4.6, -4.1], r: [0, -22, 16], e: [put(card, 0, -1.2, -0.2, 0.5, 0.25, true)] }] })];
}
{
  const cone = (r, h, col, rx, rz, extra = [], more = {}) => ({ p: [0, 0, 0], r: [rx, 0, rz], e: [...slab(-h, h + 0.35, r, col), ...extra], h, ...more });
  const segs = [cone(4.4, 2.5, "#33226a", 0, 0, slab(-1.5, 1.2, 4.6, "@1!")), cone(3.6, 2.5, "#402d86", -4, 2), cone(2.8, 2.5, "#33226a", -6, 5), cone(2, 2.4, "#402d86", -12, 12), cone(1.2, 2.2, "#513ca6", -16, 24, [], { m: "sway", k: 1, c: [{ p: [0, -2.6, 0], r: [0, 0, 0], e: [put(star5, 0, -1.3, -0.2, 0.4, 0.4, true)], m: "twinkle" }] })];
  for (let i = 1; i < segs.length; i++) segs[i].p = [0, round(-segs[i - 1].h), 0];
  segs.forEach((s) => delete s.h);
  const hat = { ...chain(segs), a: "head", p: [0, -8.3, 0], r: [-4, 0, 0] };
  hat.e.push(...slab(-0.2, 0.75, 6.9, "#281a55"), box(-1.1, -1.7, -4.95, 2.2, 1.9, 0.4, "#fbd75f"), put(star5, -1.5, -4.9, -3.95, 0.3, 0.5, true));
  items.hat_wizard = [hat];
}
{
  const ring = sprite("cup", Grid.text([".LLLLLLL.", "LAAAAAAAL", "LA.....AL", "LA.....AL", "LA.....AL", "LA.....AL", "LA.....AL", "LAAAAAAAL", ".LLLLLLL."].map((r) => r.replace(/\./g, (c, i) => (i > 0 && i < 8 ? "D" : "."))), { L: "#39425c", A: "@1!", D: "#141724" }));
  items.hat_headset = [
    part("head", [0, 0, 0], [0, 0, 0], [
      box(-5.3, -9.9, -1.2, 10.6, 1.1, 2.4, "#222840"), box(-4, -10.15, -0.4, 8, 0.35, 0.8, "@1!"), box(-3.6, -8.85, -1, 7.2, 0.4, 2, "#0d0f17"),
      box(-6, -2.5, -5.6, 0.5, 0.5, 4.2, "#39425c"), box(-6, -2.5, -6, 2.6, 0.5, 0.5, "#39425c"), box(-3.6, -2.75, -6.25, 1.4, 1, 1, "@1!"),
    ]),
    ...both(part("head", [4.5, 0, 0], [0, 0, 0], [box(0, -9.3, -0.9, 0.9, 4, 1.8, "#2c3245"), box(-0.1, -6, -2, 0.6, 4, 4, "#0d0f17"), box(0.4, -6.4, -2.4, 1.3, 4.8, 4.8, "#222840")],
      { c: [{ p: [1.7, -4, 0], r: [0, -90, 0], e: [put(ring, 0, -2.07, -0.25, 0.46, 0.3, true), put(smallK, 0, -1.05, -0.45, 0.3, 0.25, true)] }] })).map((q) => { q.c[0].e[1].f = 0; return q; }),
  ];
}
{
  const pal = { W: "#f7f3fa", S: "#d5cde0", A: "@1", H: "+0.4" };
  const base = sprite("bunny_low", Grid.text(["SWWAAWWS", "SWWAAWWS", "SWAAAAWS", "SWAAAAWS", "SWAHAAWS", "SWAHAAWS", "SWAHAAWS", "SWAAAAWS", ".SWAAWS.", ".SWWWWS."], pal));
  const tip = sprite("bunny_tip", Grid.text(["...SS...", "..SWWS..", ".SWWWWS.", ".SWAAWS.", "SWWAAWWS", "SWAAAAWS", "SWAAAAWS", "SWAAAAWS"], pal));
  const ear = (x, rz, fold) => part("head", [x, -7.8, 0], [0, 0, rz], [put(base, 0, -4.8, -0.5, 0.48, 1, true)], { m: "ear", c: [{ p: [0, -4.7, 0], r: fold, e: [put(tip, 0, -3.8, -0.5, 0.48, 1, true)] }] });
  items.hat_bunny = [ear(2.1, 8, [-5, 0, 3]), ear(-2.1, -8, [118, 0, 0])];
}
{
  items.hat_cap = [part("head", [0, 0, 0], [0, 0, 0], [
    box(-4.7, -9.3, -4.7, 9.4, 3, 9.4, "#1e2232"), box(-4, -10.1, -4, 8, 0.9, 8, "#262b3f"), box(-0.6, -10.5, -0.6, 1.2, 0.5, 1.2, "@1"),
    box(-4.8, -6.85, -4.8, 9.6, 0.5, 9.6, "@1!"), box(-2.2, -9.1, 4.5, 4.4, 1.2, 0.4, "#0d0f17"),
    put(smallK, 0, -9.55, -5, 0.42, 0.5, true),
  ], { c: [{ p: [0, -6.5, -4.6], r: [9, 0, 0], e: [box(-4.5, -0.3, -4, 9, 0.6, 4.3, "@0.85"), box(-3.6, -0.29, -4.9, 7.2, 0.58, 0.95, "@0.7"), box(-4.2, 0.2, -3.8, 8.4, 0.25, 3.8, "#10131b")] }] })];
}
{
  const seg = (w, h, col, r) => ({ p: [0, 0, 0], r, e: [box(-w / 2, -h, -w / 2, w, h + 0.3, w, col)], h });
  const segs = [seg(2.3, 1.6, "#c99b3f", [0, 0, 80]), seg(2, 1.8, "#efe6d2", [0, 0, -16]), seg(1.7, 1.8, "#e2d5b8", [0, 0, -24]), seg(1.3, 1.7, "#d2c19b", [0, 0, -24]), seg(0.8, 1.5, "#8d7a57", [0, 0, -16])];
  for (let i = 1; i < segs.length; i++) segs[i].p = [0, round(-segs[i - 1].h), 0];
  segs.forEach((s) => delete s.h);
  const rivets = [-3.6, -1.8, 1.2, 3].map((x) => box(x, -6.9, -5.15, 0.6, 0.6, 0.4, "#fff2c4"));
  items.hat_viking = [part("head", [0, 0, 0], [0, 0, 0], [
    box(-4.75, -9.3, -4.75, 9.5, 3.4, 9.5, "#7f8aa3"), box(-4, -10.3, -4, 8, 1.1, 8, "#97a2ba"), box(-2.6, -10.9, -2.6, 5.2, 0.7, 5.2, "#aeb8cd"),
    box(-4.95, -7.2, -4.95, 9.9, 1.3, 9.9, "#c99b3f"), box(-0.7, -10.6, -4.95, 1.4, 4, 9.9, "#e0b654"), box(-0.7, -11.2, -2.7, 1.4, 0.5, 5.4, "#e0b654"),
    box(-0.75, -6.4, -5.25, 1.5, 3.3, 0.6, "#c99b3f"), box(-0.45, -8.9, -5.2, 0.9, 0.9, 0.5, "@1!"), ...rivets,
  ]), ...both({ ...chain(segs), a: "head", p: [4.5, -8.1, 0] })];
}
{
  const dots = [[-1.2, -11.9, -1.2, 2.4, 0.4, 2.4], [2.4, -11, -3.2, 1.9, 0.5, 1.9], [-4.2, -11, 1, 1.9, 0.5, 2], [1.6, -11, 2, 1.7, 0.5, 1.7], [-3.6, -10.4, -5.35, 1.9, 1.6, 0.5], [1.9, -9.5, -6.75, 1.6, 1.2, 0.5], [-1, -9.7, -6.75, 1.5, 1.3, 0.5], [6.25, -9.7, -1, 0.5, 1.4, 1.9], [-6.75, -9.7, -1.6, 0.5, 1.4, 1.9], [-1.6, -9.7, 6.25, 2, 1.4, 0.5]];
  items.hat_mushroom = [part("head", [0, 0.5, 0], [-3, 0, 4], [
    ...slab(-8.2, 0.6, 5.5, "#f2e6d2"), ...slab(-9.9, 1.9, 6.6, "@0.9"), ...slab(-10.9, 1.1, 5.5, "@1"), ...slab(-11.7, 0.9, 3.8, "+0.12"),
    ...dots.map((d) => box(...d, "#fdfaf3")),
  ])];
}

/* ---------- face ---------- */
{
  const pal = { W: "#f6f3f7", S: "#c8c1d2", A: "@1!", K: "#11131c", E: "+0.5!", N: "#11131c" };
  const fox = sym([
    ".W.......", ".WW......", ".WAW.....", ".WAAW....", ".WAAWW...", ".WWAWWWWW", "WWWWWWWWA", "WWAWWWWWA", "WWWAAWWWW", "WKKWWAWWW", "WWKEKWWWW", "WWWKKKWWW", "SAWWWWWWW", ".SAAWWWWW", "..SWWWWWN", "...SWWWWN", "....SSWKW", "......SSS",
  ], pal);
  items.face_kitsune = [
    part("head", [0, -9.3, 0], [0, 0, 0], [put(sprite("kitsune", fox), 0, 0, -5.05, 0.52, 0.7, true), box(-1.6, 6.5, -5.75, 3.2, 1.9, 0.8, "#f6f3f7"), box(-0.55, 6.35, -5.95, 1.1, 0.75, 0.5, "#11131c")]),
    ...both(part("head", [4.1, -4.6, 0], [0, 0, 0], [box(0, 0, -4.6, 0.5, 0.7, 9, "#a3202c"), box(0.1, -0.4, -3.9, 0.7, 1.5, 1.3, "@1!")])),
    part("head", [0, -4.6, 4.1], [0, 0, 0], [box(-4.6, 0, 0, 9.2, 0.7, 0.5, "#a3202c")]),
  ];
}
{
  const g = Grid.text([".FFF.FFF.", "FAAAFAAAF", "FAWAAAAAF", "FAAAAAAAF", ".FAAAAAF.", "..FAAAF..", "...FAF...", "....F...."].map((r) => r + r), { F: "+0.35", A: "@1!/0.82", W: "#ffffff!/0.95" });
  items.face_hearts = [
    part("head", [0, -6, 0], [0, 0, 0], [put(sprite("hearts", g), 0, 0, -5.05, 0.52, 0.5, true)]),
    ...both(part("head", [4.15, -5.3, 0], [0, 0, 0], [box(0, 0, -4.9, 0.5, 0.7, 6.6, "+0.35"), box(0.02, 0.3, 1, 0.5, 1.4, 0.7, "+0.35")])),
  ];
}
{
  const hud = sprite("scouter_hud", Grid.text(["A.....", "A..AA.", "..A..A", "..A..A", "...AA.", "AAA..."], { A: "#ffffff!/0.9" }));
  items.face_scouter = [part("head", [0, 0, 0], [0, 0, 0], [
    box(4.3, -6.2, -2.2, 1.5, 4, 4.2, "#e9edf6"), box(5.7, -5.4, -1.3, 0.45, 2.4, 2.4, "@1!"), box(4.3, -5.3, -5.1, 0.9, 1.3, 3.2, "#c5cddd"),
    box(0.6, -6.3, -5.35, 4.5, 3.9, 0.35, "@1!/0.62"), box(0.4, -6.6, -5.45, 4.9, 0.4, 0.55, "#39425c"), box(0.4, -2.5, -5.45, 4.9, 0.4, 0.55, "#39425c"),
    put(hud, 2.8, -5.7, -5.5, 0.42, 0.12, true),
    box(4.6, -9, 0, 0.35, 3, 0.35, "#8a94aa"), box(4.5, -9.5, -0.1, 0.55, 0.6, 0.55, "@1!"),
  ])];
}

/* ---------- back ---------- */
{
  items.outfit_backpack = [
    part("body", [0, 1, 2.1], [0, 0, 0], [
      box(-3.3, 0.5, 0, 6.6, 8, 3, "#222840"), box(-3.5, -0.2, -0.05, 7, 3, 3.45, "@0.8"), box(-3.5, 2.7, -0.05, 7, 0.4, 3.5, "+0.25"),
      box(-2.5, 4.6, 2.9, 5, 3.4, 1.1, "#2c3450"), box(-2.5, 4.5, 2.9, 5, 0.9, 1.25, "@0.65"), box(-0.4, 2.3, 3.3, 0.8, 1.6, 0.45, "#fbd75f"),
      box(3.2, 4.5, 0.6, 1, 3.3, 1.9, "#1a1f31"), box(-4.2, 4.5, 0.6, 1, 3.3, 1.9, "#1a1f31"),
      box(-3.9, -1.9, 0.5, 7.8, 1.8, 1.9, "#8b6b45"), box(-2.6, -2, 0.4, 0.7, 2, 2.1, "#171a25"), box(1.9, -2, 0.4, 0.7, 2, 2.1, "#171a25"),
      flipped(put(smallK, 0, 5.6, 3.8, 0.33, 0.35, true)),
    ], { m: "overcape" }),
    ...both(part("body", [0, 0, 0], [0, 0, 0], [box(2, -0.4, -2.7, 1.3, 0.45, 5.2, "@0.65"), box(2, -0.2, -2.75, 1.3, 7, 0.45, "@0.65"), box(1.9, 3.6, -2.95, 1.5, 0.6, 0.4, "#fbd75f")])),
  ];
}
{
  const fire = flame("jet_flame", { O: "#ff7a1a!", Y: "#ffd34d!", W: "#ffffff!" });
  items.outfit_jetpack = [
    part("body", [0, 1, 2.1], [0, 0, 0], [
      box(-1.2, 1.2, 0.2, 2.4, 5, 2, "#2c3450"), box(-0.7, 2, 2, 1.4, 1.4, 0.5, "@1!"), box(-0.7, 4, 2, 1.4, 0.4, 0.4, "@0.6!"), box(-0.7, 4.8, 2, 1.4, 0.4, 0.4, "@0.6!"),
      ...[-2.5, 2.5].flatMap((x) => [...disc(0, 7, 1.75, "#d9dfeb", x, 1.8), ...disc(-0.8, 0.9, 1.3, "@1!", x, 1.8), ...disc(-1.4, 0.7, 0.7, "#8a94aa", x, 1.8), ...disc(1.6, 0.6, 1.85, "@1!", x, 1.8), ...disc(5.2, 0.5, 1.85, "#39425c", x, 1.8), ...disc(6.9, 1, 1.2, "#39425c", x, 1.8), ...disc(7.8, 0.8, 1.6, "#1a1f31", x, 1.8)]),
    ], { m: "overcape", c: [-2.5, 2.5].map((x, i) => ({ p: [x, 8.5, 1.8], r: [180, 0, 0], e: [], c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [], m: "twinkle", k: i * 2, c: cross(fire, -4.2, 0.44) }] })) }),
    ...both(part("body", [0, 0, 0], [0, 0, 0], [box(2.1, -0.35, -2.6, 1, 0.4, 5, "#1a1f31"), box(2.1, -0.2, -2.65, 1, 7.4, 0.4, "#1a1f31")])),
    part("body", [0, 0, 0], [0, 0, 0], [box(-3.1, 4, -2.8, 6.2, 0.8, 0.5, "#1a1f31"), box(-0.7, 3.8, -3, 1.4, 1.2, 0.5, "@1!")]),
  ];
}
{
  const g = new Grid(9, 42);
  g.rect(3, 1, 3, 9, "#262b3c"); for (let y = 2; y < 10; y += 2) g.rect(3, y, 3, 1, "@0.6");
  g.rect(3, 0, 3, 1, "#fbd75f"); g.rect(1, 10, 7, 2, "#e0b654").rect(0, 9, 2, 2, "#fbd75f").rect(7, 9, 2, 2, "#fbd75f").rect(4, 10, 1, 2, "@1!");
  g.poly([[2, 12], [7, 12], [7, 37], [4.5, 42], [2, 37]], "@1!"); g.fill((x, y) => x > 3 && x < 6 && y > 12 && y < 38, "+0.45!"); g.fill((x, y) => x > 4 && x < 5 && y > 12 && y < 39, "#ffffff!");
  const blade = sprite("twin_blade", g), one = (rz, z) => part("body", [0, 5.6, z], [0, 0, rz], [put(blade, 0, -9.6, 0, 0.46, 0.75, true)], { m: "overcape" });
  items.outfit_twin_blades = [one(38, 2.5), one(-38, 3.35), part("body", [0, 5.6, 2.2], [0, 0, 0], [box(-1.3, -1.3, 0, 2.6, 2.6, 2.2, "#222840"), box(-0.6, -0.6, 2.1, 1.2, 1.2, 0.4, "@1!")], { m: "overcape" })];
}
{
  const seg = (w, h, col, r, k) => ({ p: [0, 0, 0], r, e: [box(-w / 2, -0.35, -w / 2, w, h + 0.7, w, col), box(-w / 2 + 0.35, -0.2, -w / 2 - 0.3, w - 0.7, h + 0.4, w + 0.6, col)], m: k ? "sway" : undefined, k, h });
  const segs = [seg(1.5, 1.5, "@0.7", [62, 0, 0], 0), seg(2.3, 1.9, "@0.82", [4, 0, 5], 1), seg(3, 2.1, "@0.92", [12, 0, 5], 2), seg(3.4, 2.2, "@1", [16, 0, 5], 3), seg(3, 1.9, "+0.15", [18, 0, 4], 4), seg(2.3, 1.6, "#f7f3fa", [16, 0, 3], 5), seg(1.3, 1.3, "#ffffff", [12, 0, 2], 6)];
  for (let i = 1; i < segs.length; i++) segs[i].p = [0, round(segs[i - 1].h), 0];
  segs.forEach((s) => delete s.h);
  items.outfit_fox_tail = [{ ...chain(segs), a: "body", p: [0, 10.2, 1.7] }];
}
{
  const g = new Grid(20, 44);
  g.poly([[5, 24], [1, 21], [0, 25], [3, 30], [1, 36], [4, 42], [10, 44], [16, 42], [19, 36], [17, 30], [20, 24], [18, 20], [14, 24], [12, 26], [8, 26]], "@1");
  g.edge("@0.55"); g.poly([[7, 27], [13, 27], [16, 32], [13, 38], [8, 36]], "#f4f6fb");
  g.rect(8, 6, 4, 23, "#5d3c26"); for (let y = 8; y < 29; y += 3) g.rect(8, y, 4, 1, "#d9dfeb");
  g.rect(7, 30, 6, 1, "#171a25").rect(7, 33, 6, 1, "#171a25").rect(7, 37, 6, 2, "#8a94aa").rect(9, 7, 1, 30, "#fff2c4").rect(10, 7, 1, 30, "#e6ecf7");
  g.poly([[6, 0], [14, 1], [13, 6], [7, 6]], "@0.8"); [1, 3, 5].forEach((y) => { g.set(5, y, "#d9dfeb"); g.set(14, y, "#d9dfeb"); });
  g.set(14, 39, "#fbd75f").set(16, 37, "#fbd75f");
  items.outfit_guitar = [
    part("body", [0.2, 5, 2.5], [0, 0, 36], [flipped(put(sprite("guitar", g), 0, -11.5, 0, 0.44, 1.1, true))], { m: "overcape" }),
    part("body", [0, 5.4, -2.75], [0, 0, 40], [box(-0.55, -6.6, 0, 1.1, 13, 0.4, "#171a25"), box(-0.55, -1.2, -0.12, 1.1, 0.5, 0.3, "@1!")]),
  ];
}
{
  const g = new Grid(20, 24), shape = [[0, 2], [6, 2], [10, 0], [14, 2], [20, 2], [20, 12], [17, 18], [10, 24], [3, 18], [0, 12]];
  g.poly(shape, (x, y) => (x < 10 === y < 11 ? "#232a42" : "#1a1f31")); g.edge("#c5cddd");
  const rim = new Grid(20, 24); rim.poly(shape, "#8a94aa"); rim.edge("#e9edf6");
  rim.fill((x, y) => inside(shape.map(([a, b]) => [10 + (a - 10) * 0.8, 11 + (b - 11) * 0.8]), x, y), null);
  const k = Grid.text(K, { W: "#f4f6fb!", A: "@1!" });
  items.outfit_shield = [part("body", [0, 5.6, 2.3], [0, 0, 0], [
    flipped(put(sprite("shield", g), 0, -5.9, 0, 0.5, 0.8, true)), flipped(put(sprite("shield_rim", rim), 0, -5.9, 0.4, 0.5, 0.8, true)), flipped(put(sprite("big_k", k), 0, -3.5, 0.7, 0.5, 0.45, true)),
    ...[[-4.2, -4.3], [3.5, -4.3], [-0.35, 4.5]].map(([x, y]) => box(x, y, 1, 0.7, 0.7, 0.5, "@1!")),
  ], { m: "overcape" })];
}

/* ---------- auras ---------- */
{
  // A small companion that floats beside the shoulder.
  const eye = sprite("drone_eye", Grid.text([".KKKKKKKK.", "KKKKKKKKKK", "KKAKKKKAKK", "KAAAKKAAAK", "KKAKKKKAKK", "KKKKKKKKKK", ".KKKKKKKK."], { K: "#0c0e16", A: "+0.25!" }));
  const rotor = (x) => ({ p: [x, -2.4, 0], r: [0, 0, 0], e: [box(-0.25, 0, -0.25, 0.5, 1.4, 0.5, "#39425c")], m: undefined, c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [box(-1.9, -0.2, -0.3, 3.8, 0.2, 0.6, "@0.9!/0.75"), box(-0.3, -0.21, -1.9, 0.6, 0.2, 3.8, "@0.9!/0.75")], m: "spin" }] });
  items.aura_drone = [part("root", [10.5, -5.5, -0.5], [0, 8, 0], [], { m: "bob", c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [
    box(-2.6, -1.9, -2, 5.2, 3.8, 4, "#e9edf6"), box(-2.1, -2.4, -1.6, 4.2, 0.6, 3.2, "#c5cddd"), box(-2.1, 1.8, -1.6, 4.2, 0.6, 3.2, "#8a94aa"), box(-2.7, 0.9, -2.1, 5.4, 0.45, 4.2, "@1!"),
    put(eye, 0, -1.5, -2.3, 0.46, 0.4, true), box(-3.5, -0.9, -0.7, 1, 1.5, 1.4, "#39425c"), box(2.5, -0.9, -0.7, 1, 1.5, 1.4, "#39425c"), box(-0.5, 2.3, -0.5, 1, 0.8, 1, "@1!"),
  ], c: [rotor(-3), rotor(3)] }] })];
}
{
  const ball = (r, a, b) => [...disc(-r * 0.45, r * 0.9, r, a), ...disc(-r * 0.85, r * 0.45, r * 0.78, b), ...disc(r * 0.4, r * 0.45, r * 0.78, b)];
  const planet = (ang, r, k, e, c = []) => ({ p: [0, 0, 0], r: [0, ang, 0], e: [], m: "bob", k, c: [{ p: [0, 0, r], r: [0, 0, 14], e, c }] });
  const ring = new Grid(18, 18); ring.ring(9, 9, 6.2, 8.9, "#f6d9a0!").ring(9, 9, 7.2, 7.9, "#c9975a!");
  const trail = (from, n, r, col) => Array.from({ length: n }, (_, i) => ({ p: [0, 0, 0], r: [0, from - i * 9, 0], e: [box(-0.2, -0.2, r, 0.4, 0.4, 0.4, col)] }));
  const orbit = (y, rx, rz, m, c) => part("root", [0, y, 0], [rx, 0, rz], [], { c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [], m, c }] });
  items.aura_planets = [
    orbit(7, 10, 9, "spin", [planet(95, 11, 0, ball(2, "#e8b873", "#c98f4e"), [{ p: [0, 0, 0], r: [90, 0, 0], e: [put(sprite("saturn", ring), 0, -3.87, -0.1, 0.43, 0.2, true)] }]), planet(275, 11, 1, [...ball(1.7, "#3f8cff", "#6fb0ff"), box(-0.6, -0.7, -1.8, 1.4, 1, 0.5, "#56c271"), box(1.2, -0.3, -0.9, 0.6, 0.9, 1.2, "#56c271"), box(-0.9, -0.3, 1.35, 1.5, 1, 0.5, "#56c271")]), ...trail(66, 7, 11, "#ffffff!"), ...trail(252, 7, 11, "#ffffff!")]),
    orbit(13, -11, -8, "spinR", [planet(190, 9, 2, ball(1.3, "#e2593b", "#b83e2a")), planet(10, 9, 3, ball(1.5, "@1!", "+0.4!")), ...trail(246, 5, 9, "@0.8!"), ...trail(66, 5, 9, "@0.8!")]),
  ];
}
{
  const pal = { A: "@1!", H: "+0.6!" };
  const one = sprite("note_one", Grid.text(["...HA..", "...H.A.", "...H..A", "...H..A", "...H...", ".AAH...", "AAAH...", ".AA...."], pal)), two = sprite("note_two", Grid.text(["..HHHHHH", "..HAAAAH", "..H....H", "..H....H", "..H....H", "AAH..AAH", "AAA..AAA", ".A....A."], pal));
  const note = (sp, ang, y, r, s, k) => ({ p: [0, y, 0], r: [0, ang, 0], e: [], m: "bob", k, c: [{ p: [0, 0, r], r: [0, 0, 0], e: [], m: "twinkle", k, c: [{ p: [0, 0, 0], r: [0, 0, 0], e: [put(sp, 0, -4 * s, -0.4, s, 0.8, true)] }] }] });
  items.aura_notes = [
    part("root", [0, 0, 0], [0, 0, 0], [], { m: "spin", c: [note(two, 120, 15, 9.5, 0.56, 0), note(one, 200, 11, 9, 0.56, 1), note(two, 320, 18, 9.5, 0.5, 2)] }),
    part("root", [0, 0, 0], [0, 0, 0], [], { m: "spinR", c: [note(one, 130, 1, 9, 0.52, 3), note(two, 235, -3, 8.6, 0.48, 4), note(one, 20, 4, 9.2, 0.48, 5)] }),
  ];
}
{
  const fire = flame("aura_flame", { O: "@0.85!", Y: "+0.35!", W: "#ffffff!" });
  const ring = new Grid(44, 44); ring.ring(22, 22, 19.4, 21.9, "@0.6!").ring(22, 22, 20.3, 21.2, "+0.4!");
  const one = (i, n, r, s) => ({ p: [0, 0, 0], r: [0, (i * 360) / n, 0], e: [], c: [{ p: [0, 0, r], r: [0, 0, 0], e: [], m: "twinkle", k: i * 2, c: cross(fire, -10 * s, s) }] });
  items.aura_flames = [part("root", [0, 23.7, 0], [0, 0, 0], [], { m: "spin", c: [
    { p: [0, 0, 0], r: [90, 0, 0], e: [put(sprite("flame_ring", ring), 0, -8.8, 0, 0.4, 0.12, true)] },
    ...Array.from({ length: 10 }, (_, i) => one(i, 10, 8.3, i % 2 ? 0.34 : 0.48)),
  ] })];
}

/* ---------- output ---------- */
const clean = (q) => {
  const o = {};
  for (const key of ["a", "p", "r", "m", "k"]) if (q[key] !== undefined && !(key === "r" && q.r.every((v) => !v)) && !(key === "k" && !q.k)) o[key] = q[key];
  if (q.e?.length) o.e = q.e.map((e) => { if (Array.isArray(e)) return e; const { w, f, ...rest } = e; return f ? { ...rest, f: 1 } : rest; });
  if (q.c?.length) o.c = q.c.map(clean);
  return o;
};
const model = { version: 1, sprites, items: Object.fromEntries(Object.entries(items).map(([id, parts]) => [id, parts.map(clean)])) };
const json = JSON.stringify(model);
fs.writeFileSync(path.join(ROOT, "frontend/cosmetics-models.js"), `// Made by tools/build-cosmetics.mjs: edit that file, not this one.\nwindow.KZ_COSMETIC_MODELS = ${json};\n`);
fs.writeFileSync(path.join(ROOT, "companion-mod/src/main/resources/assets/kzclient/cosmetics.json"), json + "\n");
console.log(`${Object.keys(items).length} cosmetiques, ${Object.keys(sprites).length} dessins, ${Math.round(json.length / 1024)} Ko`);
