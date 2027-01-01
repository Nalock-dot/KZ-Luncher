/* Small still pictures of a skin seen in 3D, for the cards of the skin library.
   One canvas per card: far lighter than one live 3D character per card. */
(() => {
  const W = 260;
  const H = 300;
  const PITCH = (13 * Math.PI) / 180;
  const textures = new Map();

  const loadImage = (url) =>
    new Promise((resolve, reject) => {
      const img = new Image();
      img.onload = () => resolve(img);
      img.onerror = () => reject(new Error("image illisible"));
      img.src = url;
    });

  /** The skin as Minecraft reads it: in the old 64x32 format, a hat layer without any hole is not a hat. */
  async function read(url) {
    const img = await loadImage(url);
    if (img.height !== 32) return img;
    const c = document.createElement("canvas");
    c.width = 64;
    c.height = 32;
    const x = c.getContext("2d", { willReadFrequently: true });
    x.drawImage(img, 0, 0);
    const { data } = x.getImageData(32, 0, 32, 16);
    for (let i = 3; i < data.length; i += 4) if (data[i] < 128) return img;
    x.clearRect(32, 0, 32, 16);
    return c;
  }

  /** The skin three times: as it is, darker for the sides and lighter for the top. */
  async function texturesOf(url) {
    if (textures.has(url)) return textures.get(url);
    const img = await read(url);
    const paint = (tint) => {
      const c = document.createElement("canvas");
      c.width = 64;
      c.height = 64;
      const x = c.getContext("2d");
      x.drawImage(img, 0, 0);
      if (tint) {
        x.globalCompositeOperation = "source-atop";
        x.fillStyle = tint;
        x.fillRect(0, 0, 64, 64);
      }
      return c;
    };
    const set = { legacy: img.height < 64, plain: paint(""), side: paint("rgba(0,0,0,0.24)"), top: paint("rgba(255,255,255,0.1)") };
    if (textures.size > 80) textures.delete(textures.keys().next().value);
    textures.set(url, set);
    return set;
  }

  /** Thin arms ("Alex") leave two columns of the arm empty. */
  async function isSlim(url) {
    try {
      const img = await loadImage(url);
      if (img.width !== 64 || img.height !== 64) return false;
      const c = document.createElement("canvas");
      c.width = c.height = 64;
      const x = c.getContext("2d", { willReadFrequently: true });
      x.drawImage(img, 0, 0);
      const { data } = x.getImageData(54, 20, 2, 12);
      for (let i = 3; i < data.length; i += 4) if (data[i] !== 0) return false;
      return true;
    } catch {
      return false;
    }
  }

  // Model units are skin pixels: x to the right of the picture, y down, z towards the viewer.
  function partsOf(slim, legacy) {
    const a = slim ? 3 : 4;
    return {
      head: { at: [-4, 0, -4], size: [8, 8, 8], uv: [0, 0], over: [32, 0], grow: 0.5 },
      body: { at: [-4, 8, -2], size: [8, 12, 4], uv: [16, 16], over: legacy ? null : [16, 32], grow: 0.27 },
      armR: { at: [-4 - a, 8, -2], size: [a, 12, 4], uv: [40, 16], over: legacy ? null : [40, 32], grow: 0.27 },
      armL: legacy
        ? { at: [4, 8, -2], size: [a, 12, 4], uv: [40, 16], flip: true }
        : { at: [4, 8, -2], size: [a, 12, 4], uv: [32, 48], over: [48, 48], grow: 0.27 },
      legR: { at: [-4, 20, -2], size: [4, 12, 4], uv: [0, 16], over: legacy ? null : [0, 32], grow: 0.24 },
      legL: legacy
        ? { at: [0, 20, -2], size: [4, 12, 4], uv: [0, 16], flip: true }
        : { at: [0, 20, -2], size: [4, 12, 4], uv: [16, 48], over: [0, 48], grow: 0.24 },
    };
  }

  function paintBox(ctx, view, tex, part, uv, grow) {
    const [w, h, d] = part.size;
    const [u, v] = uv;
    const [x0, y0, z0] = part.at.map((n) => n - grow);
    const [x1, y1, z1] = part.at.map((n, i) => n + part.size[i] + grow);
    // Each face: first corner, where its width and its height go, place in the skin, size there.
    const faces = [];
    if (view.sin > 0.001) faces.push([tex.side, [x0, y0, z0], [0, 0, z1 - z0], [0, y1 - y0, 0], part.flip ? u + d + w : u, v + d, d, h]);
    if (view.sin < -0.001) faces.push([tex.side, [x1, y0, z1], [0, 0, z0 - z1], [0, y1 - y0, 0], part.flip ? u : u + d + w, v + d, d, h]);
    if (view.cos > 0.001) faces.push([tex.plain, [x0, y0, z1], [x1 - x0, 0, 0], [0, y1 - y0, 0], u + d, v + d, w, h]);
    if (view.cos < -0.001) faces.push([tex.plain, [x1, y0, z0], [x0 - x1, 0, 0], [0, y1 - y0, 0], u + d + w + d, v + d, w, h]);
    faces.push([tex.top, [x0, y0, z0], [x1 - x0, 0, 0], [0, 0, z1 - z0], u + d, v, w, d]);
    for (const [img, corner, across, down, su, sv, sw, sh] of faces) {
      const o = view.point(corner);
      const a = view.move(across);
      const b = view.move(down);
      ctx.setTransform(a[0] / sw, a[1] / sw, b[0] / sh, b[1] / sh, o[0], o[1]);
      // Slightly too large, so that no thin line shows between two faces.
      const e = 0.04;
      if (part.flip) {
        ctx.transform(-1, 0, 0, 1, sw, 0);
      }
      ctx.drawImage(img, su, sv, sw, sh, -e, -e, sw + 2 * e, sh + 2 * e);
    }
  }

  function paint(canvas, tex, variant, yawDeg) {
    canvas.width = W;
    canvas.height = H;
    const ctx = canvas.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    const yaw = (yawDeg * Math.PI) / 180;
    const sin = Math.sin(yaw);
    const cos = Math.cos(yaw);
    const sp = Math.sin(PITCH);
    const cp = Math.cos(PITCH);
    const unit = H / 37;
    const move = ([x, y, z]) => [(x * cos + z * sin) * unit, (y * cp + (z * cos - x * sin) * sp) * unit];
    const view = {
      sin,
      cos,
      move,
      point: (p) => {
        const m = move([p[0], p[1] - 16, p[2]]);
        return [m[0] + W / 2, m[1] + H / 2];
      },
    };
    const parts = partsOf(variant === "slim", tex.legacy);
    // From the farthest to the nearest.
    const order = sin > 0 ? ["legL", "legR", "armL", "body", "armR", "head"] : ["legR", "legL", "armR", "body", "armL", "head"];
    for (const name of order) {
      const part = parts[name];
      paintBox(ctx, view, tex, part, part.uv, 0);
      if (part.over) paintBox(ctx, view, tex, part, part.over, part.grow);
    }
    canvas._yaw = yawDeg;
  }

  async function draw(canvas, url, variant, yaw = 28) {
    if (!canvas || !url) return;
    try {
      const tex = await texturesOf(url);
      canvas._skin = { tex, variant };
      paint(canvas, tex, variant, yaw);
    } catch {
      /* unreadable picture: the card keeps its name and its buttons */
    }
  }

  /** Turn the character of a card. `still` jumps to the end, for the "Fluide" mode. */
  function turn(canvas, yaw, still) {
    if (!canvas?._skin) return;
    cancelAnimationFrame(canvas._turning);
    const { tex, variant } = canvas._skin;
    const from = canvas._yaw;
    if (still || from === yaw) return paint(canvas, tex, variant, yaw);
    let start = 0;
    const step = (now) => {
      start ||= now;
      const t = Math.min(1, (now - start) / 380);
      paint(canvas, tex, variant, from + (yaw - from) * (1 - (1 - t) ** 3));
      if (t < 1 && canvas.isConnected) canvas._turning = requestAnimationFrame(step);
    };
    canvas._turning = requestAnimationFrame(step);
  }

  window.KzSkinPicture = { draw, turn, isSlim, read };
})();
