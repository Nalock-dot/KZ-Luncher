/**
 * Shows the models of cosmetics-models.js: on the 3D character (CSS 3D) and on the cards (small drawn pictures).
 * The KZ-Client mod draws the same models in game.
 */
(function () {
  const MODELS = window.KZ_COSMETIC_MODELS || { sprites: {}, items: {} };
  const RAD = Math.PI / 180;

  /* ==================== COLORS ==================== */
  function rgbOf(hex) {
    const n = parseInt(String(hex || "").replace("#", ""), 16);
    return Number.isFinite(n) ? [(n >> 16) & 255, (n >> 8) & 255, n & 255] : [34, 197, 94];
  }

  /** "@0.6!/0.8" -> { rgb, a, glow }. See tools/build-cosmetics.mjs. */
  function parseColor(spec, accent) {
    const [, base, glow1, alpha, glow2] = /^([#@+][0-9a-f.]+)(!?)(?:\/([\d.]+))?(!?)$/i.exec(spec) || [null, "#ff00ff"];
    let rgb;
    if (base[0] === "#") rgb = rgbOf(base);
    else {
      const f = Number(base.slice(1));
      rgb = accent.map((v) => (base[0] === "@" ? Math.min(255, v * f) : v + (255 - v) * f));
    }
    return { rgb, a: alpha ? Number(alpha) : 1, glow: Boolean(glow1 || glow2) };
  }
  const css = (c, light) => `rgba(${c.rgb.map((v) => Math.min(255, Math.round(v * (c.glow ? 1 : light)))).join(",")},${c.a})`;

  /* ==================== ON THE 3D CHARACTER ==================== */
  const _textures = new Map();
  function texture(key, w, h, paint) {
    let url = _textures.get(key);
    if (!url) {
      const c = document.createElement("canvas");
      c.width = w;
      c.height = h;
      paint(c.getContext("2d"));
      url = c.toDataURL("image/png");
      if (_textures.size > 1500) _textures.clear();
      _textures.set(key, url);
    }
    return url;
  }

  function spriteTexture(name, accentHex, light, flip) {
    const sp = MODELS.sprites[name];
    const w = sp.g[0].length;
    return texture(`${name}|${accentHex}|${light}|${flip ? 1 : 0}`, w, sp.g.length, (ctx) => {
      const accent = rgbOf(accentHex);
      const pal = Object.fromEntries(Object.entries(sp.pal).map(([ch, spec]) => [ch, css(parseColor(spec, accent), light)]));
      sp.g.forEach((row, y) => {
        for (let x = 0; x < w; x++) {
          if (row[x] === ".") continue;
          ctx.fillStyle = pal[row[x]];
          ctx.fillRect(flip ? w - 1 - x : x, y, 1, 1);
        }
      });
    });
  }

  function plane(w, h, transform, background) {
    const el = document.createElement("div");
    el.className = "kzc-plane";
    el.style.cssText = `width:${w}px;height:${h}px;transform:${transform};`;
    if (background.startsWith("data:")) el.style.backgroundImage = `url(${background})`;
    else el.style.background = background;
    return el;
  }

  function boxElements(e, U, accent) {
    const [x, y, z, w, h, d, spec] = e;
    const c = parseColor(spec, accent);
    const W = w * U, H = h * U, D = d * U;
    const at = `translate3d(${x * U}px,${y * U}px,${-z * U}px)`;
    return [
      plane(W, H, at, css(c, 1)),
      plane(W, H, `${at} translateZ(${-D}px)`, css(c, 0.8)),
      plane(D, H, `${at} rotateY(90deg)`, css(c, 0.86)),
      plane(D, H, `${at} translateX(${W}px) rotateY(90deg)`, css(c, 0.86)),
      plane(W, D, `${at} rotateX(-90deg)`, css(c, 1.1)),
      plane(W, D, `${at} translateY(${H}px) rotateX(-90deg)`, css(c, 0.66)),
    ];
  }

  /** A drawing with some thickness: the same picture several times, close together. */
  function spriteElements(e, U, accentHex) {
    const sp = MODELS.sprites[e.s];
    const W = sp.g[0].length * e.px * U;
    const H = sp.g.length * e.px * U;
    const n = Math.max(1, Math.min(5, Math.round(e.d / 0.28)));
    const out = [];
    for (let i = 0; i <= n; i++) {
      const light = i === 0 ? 1 : i === n ? 0.9 : 0.72;
      if (n === 1 && i === 1 && e.d < 0.2) break;
      out.push(plane(W, H, `translate3d(${e.x * U}px,${e.y * U}px,${-(e.z + (e.d * i) / n) * U}px)`, spriteTexture(e.s, accentHex, light, e.f)));
    }
    return out;
  }

  function buildPart(q, U, accentHex, equipped) {
    const el = document.createElement("div");
    el.className = "kzc-part";
    const [x, y, z] = q.p;
    const [rx, ry, rz] = q.r || [0, 0, 0];
    // What is worn on the back goes behind the cape and the wings.
    const onBack = /^overcape/.test(q.m || "");
    const behind = (equipped.cape && (onBack || /^flap/.test(q.m || "")) ? 1.5 : 0) + (equipped.wings && onBack ? 2 : 0);
    el.style.transform = `translate3d(${x * U}px,${y * U}px,${-(z + behind) * U}px) rotateZ(${rz}deg) rotateY(${-ry}deg) rotateX(${-rx}deg)`;
    let holder = el;
    if (q.m && !q.m.startsWith("overcape")) {
      holder = document.createElement("div");
      holder.className = `kzc-part kzc-${q.m}`;
      holder.style.setProperty("--kzc-bob", `${0.45 * U}px`);
      if (q.k) holder.style.animationDelay = `${-3 + q.k * 0.22}s`;
      el.appendChild(holder);
    }
    const accent = rgbOf(accentHex);
    for (const e of q.e || []) holder.append(...(Array.isArray(e) ? boxElements(e, U, accent) : spriteElements(e, U, accentHex)));
    for (const c of q.c || []) holder.appendChild(buildPart(c, U, accentHex, equipped));
    return el;
  }

  /** Elements of the equipped cosmetics for one anchor (head, body, armL, armR or root). */
  function elementsFor(anchor, equipped, color, U) {
    return Object.values(equipped || {})
      .flatMap((id) => MODELS.items[id] || [])
      .filter((q) => q.a === anchor)
      .map((q) => buildPart(q, U, color, equipped));
  }

  /* ==================== PICTURES FOR THE CARDS ==================== */
  // 3x4 matrices, row by row.
  const ID = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0];
  function mul(a, b) {
    const o = [];
    for (let r = 0; r < 3; r++)
      for (let c = 0; c < 4; c++)
        o.push(a[r * 4] * b[c] + a[r * 4 + 1] * b[4 + c] + a[r * 4 + 2] * b[8 + c] + (c === 3 ? a[r * 4 + 3] : 0));
    return o;
  }
  const move = (x, y, z) => [1, 0, 0, x, 0, 1, 0, y, 0, 0, 1, z];
  const rotX = (d) => { const c = Math.cos(d * RAD), s = Math.sin(d * RAD); return [1, 0, 0, 0, 0, c, -s, 0, 0, s, c, 0]; };
  const rotY = (d) => { const c = Math.cos(d * RAD), s = Math.sin(d * RAD); return [c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0]; };
  const rotZ = (d) => { const c = Math.cos(d * RAD), s = Math.sin(d * RAD); return [c, -s, 0, 0, s, c, 0, 0, 0, 0, 1, 0]; };
  const apply = (m, [x, y, z]) => [m[0] * x + m[1] * y + m[2] * z + m[3], m[4] * x + m[5] * y + m[6] * z + m[7], m[8] * x + m[9] * y + m[10] * z + m[11]];

  const ANCHORS = { head: [0, 0, 0], body: [0, 0, 0], armL: [5, 2, 0], armR: [-5, 2, 0], root: [0, 0, 0] };
  // Pose of the moving parts on the cards, in degrees around x, y, z.
  const STILL = { flapL: [0, -24, 0], flapR: [0, 24, 0], tipL: [0, 14, 0], tipR: [0, -14, 0], cape: [9, 0, 0], sway: [1.2, 0, 0], spin: [0, 24, 0], spinR: [0, -16, 0] };

  function boxQuads(out, m, x, y, z, w, h, d, c) {
    const X = x + w, Y = y + h, Z = z + d;
    const f = (n, ...p) => out.push({ p: p.map((v) => apply(m, v)), n, c, m });
    f([0, 0, -1], [x, y, z], [X, y, z], [X, Y, z], [x, Y, z]);
    f([0, 0, 1], [X, y, Z], [x, y, Z], [x, Y, Z], [X, Y, Z]);
    f([-1, 0, 0], [x, y, Z], [x, y, z], [x, Y, z], [x, Y, Z]);
    f([1, 0, 0], [X, y, z], [X, y, Z], [X, Y, Z], [X, Y, z]);
    f([0, -1, 0], [x, y, Z], [X, y, Z], [X, y, z], [x, y, z]);
    f([0, 1, 0], [x, Y, z], [X, Y, z], [X, Y, Z], [x, Y, Z]);
  }

  function partQuads(out, q, parent, accent) {
    let m = mul(parent, move(...q.p));
    const [rx, ry, rz] = q.r || [0, 0, 0];
    m = mul(mul(mul(m, rotZ(rz)), rotY(ry)), rotX(rx));
    const still = STILL[q.m];
    if (still) m = mul(mul(mul(m, rotZ(still[2])), rotY(still[1])), rotX(still[0]));
    for (const e of q.e || []) {
      if (Array.isArray(e)) {
        boxQuads(out, m, e[0], e[1], e[2], e[3], e[4], e[5], parseColor(e[6], accent));
        continue;
      }
      const sp = MODELS.sprites[e.s];
      const w = sp.g[0].length;
      const pal = Object.fromEntries(Object.entries(sp.pal).map(([ch, spec]) => [ch, parseColor(spec, accent)]));
      sp.g.forEach((row, j) => {
        for (let i = 0; i < w; ) {
          const ch = row[i];
          let n = 1;
          while (i + n < w && row[i + n] === ch) n++;
          if (ch !== ".") boxQuads(out, m, e.x + (e.f ? w - i - n : i) * e.px, e.y + j * e.px, e.z, n * e.px, e.px, e.d, pal[ch]);
          i += n;
        }
      });
    }
    for (const c of q.c || []) partQuads(out, c, m, accent);
  }

  // Grey dummy, so that each object is seen where it is worn.
  const DUMMY = {
    head: [-4, -8, -4, 8, 8, 8],
    body: [-4, 0, -2, 8, 12, 4],
    armL: [4.02, 0, -2, 4, 12, 4],
    armR: [-8.02, 0, -2, 4, 12, 4],
    legs: [-4, 12.02, -2, 8, 12, 4],
  };
  // Parts of the dummy, center, size of the view and angle.
  const VIEWS = {
    cape: { on: ["head", "body", "armL", "armR"], at: [0, 6.6, 0], size: 25, yaw: 205, pitch: 6 },
    wings: { on: ["head", "body"], at: [0, 2.4, 0], size: 27, yaw: 194, pitch: 6 },
    hat: { on: ["head"], at: [0, -6.6, 0], size: 17, yaw: 30, pitch: 14 },
    face: { on: ["head"], at: [0, -4.2, 0], size: 13.5, yaw: 30, pitch: 7 },
    outfit: { on: ["head", "body", "armL", "armR"], at: [0, 1.5, 0], size: 21, yaw: 28, pitch: 12 },
    aura: { on: ["head", "body", "armL", "armR", "legs"], at: [0, 10, 0], size: 36, yaw: 26, pitch: 24 },
    wings_cyber: { on: ["head", "body"], at: [0, 1.6, 0], size: 34, yaw: 194, pitch: 6 },
    hat_horns: { on: ["head"], at: [0, -7.8, 0], size: 19, yaw: 28, pitch: 10 },
    hat_cat_ears: { on: ["head"], at: [0, -7, 0], size: 17, yaw: 18, pitch: 8 },
    outfit_jacket_tech: { on: ["head", "body", "armL", "armR"], at: [0, 1, 0], size: 20, yaw: 34, pitch: 18 },
    hat_halo: { on: ["head"], at: [0, -8, 0], size: 19, yaw: 26, pitch: -12 },
    hat_bandana: { on: ["head"], at: [0, -4.8, 1], size: 17, yaw: 40, pitch: 10 },
    wings_butterfly: { on: ["head", "body"], at: [0, 2.6, 0], size: 29, yaw: 194, pitch: 6 },
    wings_phoenix: { on: ["head", "body"], at: [0, 3, 0], size: 31, yaw: 194, pitch: 6 },
    hat_tophat: { on: ["head"], at: [0, -8.4, 0], size: 20, yaw: 28, pitch: 12 },
    hat_wizard: { on: ["head"], at: [0, -12, 0], size: 27, yaw: 34, pitch: 12 },
    hat_headset: { on: ["head"], at: [0, -5.2, 0], size: 16, yaw: 34, pitch: 10 },
    hat_bunny: { on: ["head"], at: [0, -8.6, 0], size: 20, yaw: 22, pitch: 8 },
    hat_cap: { on: ["head"], at: [0, -6, -1.5], size: 17, yaw: 34, pitch: 14 },
    hat_viking: { on: ["head"], at: [0, -7.6, 0], size: 20, yaw: 24, pitch: 12 },
    hat_mushroom: { on: ["head"], at: [0, -6.4, 0], size: 18, yaw: 28, pitch: 18 },
    face_kitsune: { on: ["head"], at: [0, -4.8, 0], size: 14.5, yaw: 28, pitch: 7 },
    face_scouter: { on: ["head"], at: [0, -4.8, 0], size: 14.5, yaw: -38, pitch: 7 },
    outfit_backpack: { on: ["head", "body", "armL", "armR"], at: [0, 3, 0], size: 22, yaw: 212, pitch: 12 },
    outfit_jetpack: { on: ["head", "body", "armL", "armR"], at: [0, 4, 0], size: 25, yaw: 212, pitch: 10 },
    outfit_twin_blades: { on: ["head", "body", "armL", "armR"], at: [0, 4, 0], size: 26, yaw: 202, pitch: 8 },
    outfit_fox_tail: { on: ["body", "armL", "armR", "legs"], at: [0, 10, 3], size: 24, yaw: 232, pitch: 10 },
    outfit_guitar: { on: ["head", "body", "armL", "armR"], at: [0, 4, 0], size: 26, yaw: 204, pitch: 8 },
    outfit_shield: { on: ["head", "body", "armL", "armR"], at: [0, 3.4, 0], size: 23, yaw: 210, pitch: 10 },
    aura_drone: { on: ["head", "body", "armL", "armR"], at: [5, -1.5, 0], size: 25, yaw: 20, pitch: 8 },
    outfit_hoodie_kz: { on: ["head", "body", "armL", "armR"], at: [0, 2.5, 0], size: 25, yaw: 206, pitch: 8 },
  };

  function drawItem(item, color, W, H) {
    const view = VIEWS[item.id] || VIEWS[item.slot];
    const accent = rgbOf(color);
    const quads = [];
    for (const name of view.on) {
      const [x, y, z, w, h, d] = DUMMY[name];
      boxQuads(quads, ID, x, y, z, w, h, d, { rgb: name === "head" ? [74, 82, 102] : name === "body" ? [62, 69, 88] : [54, 61, 79], a: 1, glow: false });
    }
    for (const q of MODELS.items[item.id] || []) partQuads(quads, q, move(...ANCHORS[q.a]), accent);

    // Camera: in front of the character (low z), turned by yaw and pitch, with a little perspective.
    const cam = mul(mul(rotX(view.pitch), rotY(-view.yaw)), move(-view.at[0], -view.at[1], -view.at[2]));
    const S = 2, w = W * S, h = H * S, scale = h / view.size, dist = view.size * 2.6;
    const rgba = new Float32Array(w * h * 4), depth = new Float32Array(w * h).fill(1e9), glow = new Uint8ClampedArray(w * h * 4);
    const sun = [-0.38, -0.72, -0.58];
    quads.sort((a, b) => b.c.a - a.c.a);
    for (const q of quads) {
      const n = q.n, rn = [0, 4, 8].map((r) => q.m[r] * n[0] + q.m[r + 1] * n[1] + q.m[r + 2] * n[2]);
      const cn = [0, 4, 8].map((r) => cam[r] * rn[0] + cam[r + 1] * rn[1] + cam[r + 2] * rn[2]);
      const light = q.c.glow ? 1 : 0.62 + 0.5 * Math.max(0, cn[0] * sun[0] + cn[1] * sun[1] + cn[2] * sun[2]);
      const pts = q.p.map((v) => {
        const [x, y, z] = apply(cam, v), k = (scale * dist) / (dist + z);
        return [w / 2 + x * k, h / 2 + y * k, z];
      });
      for (const [a, b, c] of [[pts[0], pts[1], pts[2]], [pts[0], pts[2], pts[3]]]) {
        const area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if (Math.abs(area) < 1e-6) continue;
        const x0 = Math.max(0, Math.ceil(Math.min(a[0], b[0], c[0]) - 0.5)), x1 = Math.min(w - 1, Math.floor(Math.max(a[0], b[0], c[0]) - 0.5));
        const y0 = Math.max(0, Math.ceil(Math.min(a[1], b[1], c[1]) - 0.5)), y1 = Math.min(h - 1, Math.floor(Math.max(a[1], b[1], c[1]) - 0.5));
        for (let y = y0; y <= y1; y++) {
          for (let x = x0; x <= x1; x++) {
            const px = x + 0.5, py = y + 0.5;
            const u = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / area;
            const v = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / area;
            const t = 1 - u - v;
            if (u < 0 || v < 0 || t < 0) continue;
            const z = u * a[2] + v * b[2] + t * c[2], i = y * w + x;
            if (z >= depth[i]) continue;
            depth[i] = z;
            const o = i * 4, A = q.c.a;
            for (let k = 0; k < 3; k++) {
              rgba[o + k] = rgba[o + k] * (1 - A) + q.c.rgb[k] * light * A;
              glow[o + k] = q.c.rgb[k];
            }
            rgba[o + 3] = Math.max(rgba[o + 3], A * 255);
            glow[o + 3] = q.c.glow ? 255 : 0;
          }
        }
      }
    }
    const big = document.createElement("canvas");
    big.width = w;
    big.height = h;
    const halo = document.createElement("canvas");
    halo.width = w;
    halo.height = h;
    big.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(rgba), w, h), 0, 0);
    halo.getContext("2d").putImageData(new ImageData(glow, w, h), 0, 0);
    const c = document.createElement("canvas");
    c.width = w;
    c.height = h;
    const ctx = c.getContext("2d");
    ctx.drawImage(big, 0, 0);
    // Light around the object, and only a little over it so that the details stay visible.
    ctx.filter = `blur(${S * 4}px)`;
    ctx.globalCompositeOperation = "screen";
    ctx.globalAlpha = 0.16;
    ctx.drawImage(halo, 0, 0);
    ctx.globalCompositeOperation = "destination-over";
    ctx.globalAlpha = 0.6;
    ctx.drawImage(halo, 0, 0);
    return c.toDataURL("image/png");
  }

  const _pictures = new Map();
  /** Picture of one cosmetic, drawn once per color. */
  function picture(item, color, W = 190, H = 118) {
    const key = `${item.id}|${color}|${W}`;
    if (!_pictures.has(key)) {
      if (_pictures.size > 300) _pictures.clear();
      _pictures.set(key, MODELS.items[item.id] ? drawItem(item, color, W, H) : "");
    }
    return _pictures.get(key);
  }

  window.KzCosmetics = { elementsFor, picture, has: (id) => Boolean(MODELS.items[id]) };
})();
