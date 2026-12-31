/**
 * Lightweight, zero-dependency 3D Minecraft Skin & K4ZOKU Cosmetics Viewer (CSS 3D preserve-3d + Pixelated Canvas UVs).
 * Supports 360° drag, poses, real 3D capes, flapping 3D wings, 3D crowns/halos/horns/ears, auras,
 * AND pixel-exact 64x64 skin overlay compositing (for real in-game Mojang skin fusion!).
 */
(function () {
  function hexToRgb(hex) {
    const clean = String(hex || "#22c55e").replace("#", "");
    const n = parseInt(clean.length === 6 ? clean : "22c55e", 16);
    return { r: (n >> 16) & 255, g: (n >> 8) & 255, b: n & 255 };
  }

  function shadeHex(hex, factor) {
    const { r, g, b } = hexToRgb(hex);
    const clamp = (v) => Math.max(0, Math.min(255, Math.round(v)));
    return `rgb(${clamp(r * factor)}, ${clamp(g * factor)}, ${clamp(b * factor)})`;
  }

  function rgbaHex(hex, a) {
    const { r, g, b } = hexToRgb(hex);
    return `rgba(${r}, ${g}, ${b}, ${a})`;
  }

  function sliceFace(img, baseRect, overlayRect, scale = 4) {
    const [, , sw, sh] = baseRect;
    const c = document.createElement("canvas");
    c.width = sw * scale;
    c.height = sh * scale;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(img, baseRect[0], baseRect[1], sw, sh, 0, 0, c.width, c.height);
    if (overlayRect && img.height >= 64) {
      ctx.drawImage(img, overlayRect[0], overlayRect[1], sw, sh, 0, 0, c.width, c.height);
    }
    return c.toDataURL("image/png");
  }

  /* ==================== PIXEL-ART 64x64 SKIN OVERLAY COMPOSITOR ==================== */
  function drawSkinOverlayCosmetics(ctx, equipped, color) {
    if (!equipped) return;
    const accent = color || "#22c55e";
    const accentDark = shadeHex(accent, 0.65);
    const accentBright = shadeHex(accent, 1.32);

    const px = (x, y, w, h, fill) => {
      ctx.fillStyle = fill;
      ctx.fillRect(x, y, w, h);
    };

    // --- HAT: BANDANA (Head overlay y=8..15, x=32..63) ---
    if (equipped.hat === "hat_bandana") {
      // Wrap dark band around all 4 sides of head overlay
      px(32, 9, 32, 2, "#151821");
      px(32, 10, 32, 1, "#202432");
      // Front K4ZOKU metal/accent plate (front face is x=40..47)
      px(42, 9, 4, 2, accent);
      px(43, 9, 2, 1, accentBright);
      // Back knot + tails (back face is x=56..63)
      px(59, 9, 2, 2, accent);
      px(58, 11, 1, 2, accentDark);
      px(61, 11, 1, 3, accent);
    }

    // --- FACE: VISOR / SHADES / MASK / BLUSH (Front head overlay x=40..47, y=8..15) ---
    if (equipped.face === "face_visor") {
      px(40, 11, 8, 2, "#10131a");
      px(41, 11, 6, 2, accent);
      px(41, 11, 2, 1, accentBright);
      px(42, 11, 1, 1, "#ffffff");
      // Side temples
      px(38, 11, 2, 1, "#181c26");
      px(48, 11, 2, 1, "#181c26");
    } else if (equipped.face === "face_shades") {
      px(40, 11, 8, 1, "#0b0c10");
      px(41, 12, 2, 1, "#0b0c10");
      px(45, 12, 2, 1, "#0b0c10");
      px(41, 11, 1, 1, "#e2e8f0");
      px(45, 11, 1, 1, "#e2e8f0");
      px(38, 11, 2, 1, "#111318");
      px(48, 11, 2, 1, "#111318");
    } else if (equipped.face === "face_mask") {
      px(40, 13, 8, 3, "#14161e");
      px(41, 14, 6, 1, "#1f2330");
      px(42, 14, 4, 1, accent);
      px(32, 13, 8, 1, "#14161e");
      px(48, 13, 8, 1, "#14161e");
    } else if (equipped.face === "face_blush") {
      px(40, 13, 2, 1, "rgba(249, 168, 212, 0.85)");
      px(46, 13, 2, 1, "rgba(249, 168, 212, 0.85)");
      px(40, 13, 1, 1, "rgba(255, 241, 247, 0.9)");
      px(47, 13, 1, 1, "rgba(255, 241, 247, 0.9)");
    }

    // --- OUTFITS: HOODIE / TECHWEAR JACKET / ESPORT JERSEY ---
    if (equipped.outfit === "outfit_hoodie_kz") {
      // Torso jacket overlay (x=16..39, y=32..47)
      px(16, 36, 24, 12, "#171922");
      px(20, 32, 8, 4, "#171922");
      // Hem & hood collar
      px(16, 46, 24, 2, "#101219");
      px(22, 36, 4, 1, accent);
      // Drawstrings
      px(22, 37, 1, 3, "#e5e7eb");
      px(25, 37, 1, 3, "#e5e7eb");
      // Pocket
      px(21, 43, 6, 3, "#1f2330");
      px(21, 43, 6, 1, accentDark);
      // Bold K emblem on Back (back torso overlay x=32..39, y=36..47)
      px(34, 38, 1, 6, "#f3f4f6");
      px(35, 40, 1, 2, "#f3f4f6");
      px(36, 39, 1, 1, accent);
      px(37, 38, 1, 1, accent);
      px(36, 42, 1, 1, "#f3f4f6");
      px(37, 43, 1, 1, "#f3f4f6");
      // Right Arm overlay (x=40..55, y=32..47) & Left Arm overlay (x=48..63, y=48..63)
      px(40, 36, 16, 9, "#171922");
      px(44, 32, 8, 4, "#171922");
      px(40, 44, 16, 1, accent);
      px(48, 52, 16, 9, "#171922");
      px(52, 48, 8, 4, "#171922");
      px(48, 60, 16, 1, accent);
    } else if (equipped.outfit === "outfit_jacket_tech") {
      // Dark techwear shell with glowing stripes
      px(16, 36, 24, 12, "#11131a");
      px(20, 32, 8, 4, "#11131a");
      // Open V zipper + glowing core line
      px(23, 36, 2, 12, "#0b0d12");
      px(22, 37, 1, 10, accent);
      px(25, 37, 1, 10, accent);
      // Back circuit bars
      px(33, 38, 6, 1, accent);
      px(34, 41, 4, 1, accentBright);
      px(33, 44, 6, 1, accentDark);
      // Sleeves with neon shoulder & wrist strips
      px(40, 36, 16, 10, "#131620");
      px(40, 37, 16, 1, accent);
      px(40, 44, 16, 1, accentBright);
      px(48, 52, 16, 10, "#131620");
      px(48, 53, 16, 1, accent);
      px(48, 60, 16, 1, accentBright);
    } else if (equipped.outfit === "outfit_jersey_esport") {
      // Competitive K4ZOKU Jersey
      px(16, 36, 24, 12, "#161923");
      px(20, 32, 8, 4, accentDark);
      // Diagonal accent slash across front chest
      for (let i = 0; i < 8; i++) {
        px(20 + i, 37 + Math.floor(i * 1.1), 2, 2, accent);
      }
      // White collar trim
      px(22, 36, 4, 1, "#f8fafc");
      // Back number/K block
      px(34, 38, 4, 1, accent);
      px(34, 39, 1, 5, "#f8fafc");
      px(36, 40, 2, 1, accent);
      px(36, 42, 2, 2, "#f8fafc");
      // Short esport sleeves with accent cuff
      px(40, 36, 16, 6, "#161923");
      px(40, 41, 16, 1, accent);
      px(48, 52, 16, 6, "#161923");
      px(48, 57, 16, 1, accent);
    }
  }

  function composeSkinCanvas(img, equipped, color) {
    const c = document.createElement("canvas");
    c.width = 64;
    c.height = 64;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(img, 0, 0, Math.min(64, img.width), Math.min(64, img.height));
    // If legacy 64x32 skin, copy right arm/leg to left arm/leg
    if (img.height < 64) {
      ctx.drawImage(img, 40, 16, 16, 16, 32, 48, 16, 16);
      ctx.drawImage(img, 0, 16, 16, 16, 16, 48, 16, 16);
    }
    drawSkinOverlayCosmetics(ctx, equipped, color);
    return c;
  }

  window.composeSkinWithCosmeticsDataUrl = function (skinDataUrl, equipped, color) {
    return new Promise((resolve, reject) => {
      if (!skinDataUrl) return reject(new Error("Aucun skin de base sélectionné."));
      const img = new Image();
      img.onload = () => {
        try {
          const canvas = composeSkinCanvas(img, equipped, color);
          resolve(canvas.toDataURL("image/png"));
        } catch (err) {
          reject(err);
        }
      };
      img.onerror = () => reject(new Error("Impossible de charger le skin."));
      img.src = skinDataUrl;
    });
  };

  /* ==================== 3D COSMETIC TEXTURE GENERATORS ==================== */
  function makeCapeTexture(capeId, color) {
    const c = document.createElement("canvas");
    c.width = 20;
    c.height = 32;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    const accent = color || "#22c55e";
    const dark = shadeHex(accent, 0.55);
    const bright = shadeHex(accent, 1.3);

    if (capeId === "cape_k4zoku_cozy") {
      const grad = ctx.createLinearGradient(0, 0, 0, 32);
      grad.addColorStop(0, "#3b2345");
      grad.addColorStop(0.55, "#f9a8d4");
      grad.addColorStop(1, "#93c5fd");
      ctx.fillStyle = grad;
      ctx.fillRect(0, 0, 20, 32);
      ctx.fillStyle = "#fff1f7";
      [[4, 6], [14, 9], [7, 16], [15, 22], [5, 25], [10, 12]].forEach(([x, y]) => {
        ctx.fillRect(x, y, 2, 2);
      });
      ctx.strokeStyle = "rgba(255,255,255,0.45)";
      ctx.lineWidth = 2;
      ctx.strokeRect(1, 1, 18, 30);
      return c.toDataURL("image/png");
    }

    // Matte dark base
    ctx.fillStyle = capeId === "cape_k4zoku_royal" ? "#161224" : "#11131a";
    ctx.fillRect(0, 0, 20, 32);

    if (capeId === "cape_k4zoku_royal") {
      ctx.fillStyle = "#f59e0b";
      ctx.fillRect(0, 0, 20, 2);
      ctx.fillRect(0, 30, 20, 2);
      ctx.fillRect(0, 0, 2, 32);
      ctx.fillRect(18, 0, 2, 32);
      // Pixel Crown
      ctx.fillStyle = "#fbbf24";
      ctx.fillRect(5, 13, 10, 5);
      ctx.fillRect(5, 10, 2, 3);
      ctx.fillRect(9, 9, 2, 4);
      ctx.fillRect(13, 10, 2, 3);
      ctx.fillStyle = accent;
      ctx.fillRect(9, 15, 2, 2);
    } else if (capeId === "cape_k4zoku_cyber") {
      ctx.fillStyle = dark;
      for (let y = 2; y < 30; y += 6) ctx.fillRect(2, y, 16, 1);
      ctx.fillStyle = accent;
      ctx.fillRect(0, 0, 20, 2);
      ctx.fillRect(0, 30, 20, 2);
      ctx.fillRect(4, 9, 3, 14);
      ctx.fillRect(7, 14, 2, 4);
      ctx.fillRect(9, 12, 3, 3);
      ctx.fillRect(12, 9, 3, 3);
      ctx.fillRect(9, 17, 3, 3);
      ctx.fillRect(12, 20, 3, 3);
    } else if (capeId === "cape_k4zoku_eclipse") {
      ctx.fillStyle = dark;
      ctx.fillRect(2, 2, 16, 28);
      ctx.fillStyle = "#090a0f";
      ctx.fillRect(4, 6, 12, 20);
      ctx.fillStyle = accent;
      ctx.fillRect(6, 10, 8, 12);
      ctx.fillStyle = "#090a0f";
      ctx.fillRect(8, 12, 4, 8);
      ctx.fillStyle = bright;
      ctx.fillRect(5, 9, 3, 2);
      ctx.fillRect(12, 21, 3, 2);
    } else {
      // cape_k4zoku_carbon (signature K emblem)
      ctx.fillStyle = "#1c202b";
      ctx.fillRect(1, 1, 18, 30);
      ctx.fillStyle = "#11131a";
      ctx.fillRect(2, 2, 16, 28);
      ctx.fillStyle = accent;
      ctx.fillRect(2, 28, 16, 2);
      // Crisp white/accent K
      ctx.fillStyle = "#f3f4f6";
      ctx.fillRect(5, 9, 3, 14);
      ctx.fillRect(8, 15, 2, 3);
      ctx.fillRect(10, 17, 2, 3);
      ctx.fillRect(12, 20, 3, 3);
      // Signature accent upper slash
      ctx.fillStyle = accent;
      ctx.fillRect(8, 13, 2, 2);
      ctx.fillRect(10, 11, 2, 2);
      ctx.fillRect(12, 9, 3, 2);
    }
    return c.toDataURL("image/png");
  }

  function makeWingTexture(wingId, color) {
    const c = document.createElement("canvas");
    c.width = 16;
    c.height = 16;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    const accent = color || "#22c55e";
    const dark = shadeHex(accent, 0.52);
    const bright = shadeHex(accent, 1.32);

    const drawGrid = (rows, palette) => {
      rows.forEach((row, y) => {
        for (let x = 0; x < row.length; x++) {
          const ch = row[x];
          if (palette[ch]) {
            ctx.fillStyle = palette[ch];
            ctx.fillRect(x, y, 1, 1);
          }
        }
      });
    };

    if (wingId === "wings_angel") {
      drawGrid(
        [
          "................",
          "..WW............",
          ".WWWWWW.........",
          "WWBBBBWWWW......",
          "WWBBBBBBWWWW....",
          ".WWBBBBBBBWWWW..",
          ".WWBBBBBBBBBWW..",
          "..WWBBBBBBBWW...",
          "..WWBBBBBBWW....",
          "...WWBBBBWW.....",
          "...WWBBBWW......",
          "....WWBWW.......",
          ".....WWW........",
          "......W.........",
          "................",
          "................",
        ],
        { W: "#f8fafc", B: "#e2e8f0" }
      );
    } else if (wingId === "wings_dragon") {
      drawGrid(
        [
          "..............B.",
          "............BBB.",
          "..........BBBB..",
          ".BB.....BBBBB...",
          "BBBB..BBABBB....",
          "B.BBBBAAABBB....",
          "..BBAADDDDBB....",
          "..BBADDDDBB.....",
          "...BADDDDB......",
          "...BBADDB.......",
          "....BBAB........",
          ".....BBB........",
          "......B.........",
          "................",
          "................",
          "................",
        ],
        { B: "#14161f", D: "#232635", A: accent }
      );
    } else if (wingId === "wings_phantom") {
      drawGrid(
        [
          "................",
          "...........AAAA.",
          "........AAADDDD.",
          ".....AAADDDDDD..",
          "..AAADDDDDDDD...",
          ".AADDDDDDDDD....",
          "ADDDDDDDDD......",
          ".ADDDDDD........",
          "..ADDDD.........",
          "...ADD..........",
          "....A...........",
          "................",
          "................",
          "................",
          "................",
          "................",
        ],
        { A: accent, D: "#1a2030" }
      );
    } else {
      // wings_cyber (sharp energy blades)
      drawGrid(
        [
          ".............BB.",
          "..........BBBAA.",
          ".......BBBAAA...",
          "....BBBAAA......",
          ".BBBAAA.........",
          ".BBAA....BBBAA..",
          "..BA..BBBAAA....",
          ".....BBAAA......",
          "....BAAA...BBAA.",
          "........BBBAA...",
          "......BBAAA.....",
          ".....BAAA.......",
          "....BA..........",
          "................",
          "................",
          "................",
        ],
        { B: bright, A: accent }
      );
    }
    return c.toDataURL("image/png");
  }

  function makeCrownFace(color) {
    const c = document.createElement("canvas");
    c.width = 16;
    c.height = 6;
    const ctx = c.getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.fillStyle = "#f59e0b";
    ctx.fillRect(0, 3, 16, 3);
    ctx.fillStyle = "#fbbf24";
    ctx.fillRect(0, 2, 16, 1);
    ctx.fillRect(1, 0, 2, 2);
    ctx.fillRect(7, 0, 2, 2);
    ctx.fillRect(13, 0, 2, 2);
    // Gemstones in user's accent color
    ctx.fillStyle = color || "#22c55e";
    ctx.fillRect(7, 3, 2, 2);
    ctx.fillStyle = "#fef3c7";
    ctx.fillRect(2, 4, 1, 1);
    ctx.fillRect(13, 4, 1, 1);
    return c.toDataURL("image/png");
  }

  // Light on each side of a box, same values as the .mc3d-* filters in styles.css.
  const FACE_LIGHT = { top: 1.06, left: 0.86, right: 0.86, back: 0.78, bottom: 0.68 };

  /** Draw the light into the texture: a live CSS filter would be recomputed at every frame. */
  function bakeLight(face, url, light) {
    const img = new Image();
    img.onload = () => {
      const c = document.createElement("canvas");
      c.width = img.width;
      c.height = img.height;
      const ctx = c.getContext("2d");
      ctx.filter = `brightness(${light})`;
      ctx.drawImage(img, 0, 0);
      face.style.backgroundImage = `url(${c.toDataURL("image/png")})`;
      face.style.filter = "none";
    };
    img.src = url;
  }

  function buildBox(wPx, hPx, dPx, faces, extraClass = "") {
    const box = document.createElement("div");
    box.className = `mc3d-box ${extraClass}`;
    box.style.width = `${wPx}px`;
    box.style.height = `${hPx}px`;
    box.style.marginLeft = `${-wPx / 2}px`;
    box.style.marginTop = `${-hPx / 2}px`;

    const defs = [
      { name: "front", w: wPx, h: hPx, t: `translateZ(${dPx / 2}px)` },
      { name: "back", w: wPx, h: hPx, t: `rotateY(180deg) translateZ(${dPx / 2}px)` },
      { name: "right", w: dPx, h: hPx, t: `rotateY(-90deg) translateZ(${wPx / 2}px)` },
      { name: "left", w: dPx, h: hPx, t: `rotateY(90deg) translateZ(${wPx / 2}px)` },
      { name: "top", w: wPx, h: dPx, t: `rotateX(90deg) translateZ(${hPx / 2}px)` },
      { name: "bottom", w: wPx, h: dPx, t: `rotateX(-90deg) translateZ(${hPx / 2}px)` },
    ];

    for (const def of defs) {
      const face = document.createElement("div");
      face.className = `mc3d-face mc3d-${def.name}`;
      face.style.width = `${def.w}px`;
      face.style.height = `${def.h}px`;
      face.style.marginLeft = `${-def.w / 2}px`;
      face.style.marginTop = `${-def.h / 2}px`;
      face.style.transform = def.t;
      if (faces[def.name]) {
        if (faces[def.name].startsWith("data:")) {
          face.style.backgroundImage = `url(${faces[def.name]})`;
          if (FACE_LIGHT[def.name]) bakeLight(face, faces[def.name], FACE_LIGHT[def.name]);
        } else {
          face.style.background = faces[def.name];
        }
      } else {
        face.style.filter = "none";
      }
      box.appendChild(face);
    }
    return box;
  }

  /* ==================== COSMETIC THUMBNAIL PREVIEW FOR LOCKER CARDS ==================== */
  window.getCosmeticPreviewHtml = function (item, color) {
    const accent = color || "#22c55e";
    if (item.slot === "cape") {
      return `<img class="cos-thumb-pixel" src="${makeCapeTexture(item.id, accent)}" alt="" />`;
    }
    if (item.slot === "wings") {
      const url = makeWingTexture(item.id, accent);
      return `<div class="cos-thumb-wings"><img class="cos-thumb-wing-l" src="${url}" alt="" /><img class="cos-thumb-wing-r" src="${url}" alt="" /></div>`;
    }
    if (item.id === "hat_crown") {
      return `<img class="cos-thumb-crown" src="${makeCrownFace(accent)}" alt="" />`;
    }
    if (item.id === "hat_halo") {
      return `<div class="cos-thumb-halo" style="border-color:${accent};box-shadow:0 0 12px ${rgbaHex(accent, 0.65)}"></div>`;
    }
    if (item.id === "hat_horns") {
      return `<svg width="34" height="34" viewBox="0 0 24 24" fill="none"><path d="M5 18C3 13 4 8 8 5c-1 4 0 7 2 10H5Z" fill="${accent}"/><path d="M19 18c2-5 1-10-3-13 1 4 0 7-2 10h5Z" fill="${accent}"/></svg>`;
    }
    if (item.id === "hat_cat_ears") {
      return `<svg width="36" height="34" viewBox="0 0 24 24" fill="none"><polygon points="3,18 6,6 11,16" fill="#1d202b" stroke="${accent}" stroke-width="1.6"/><polygon points="21,18 18,6 13,16" fill="#1d202b" stroke="${accent}" stroke-width="1.6"/></svg>`;
    }
    if (item.id === "hat_bandana") {
      return `<div class="cos-thumb-band" style="background:#181c26;border:1px solid #303647;"><span style="background:${accent};width:14px;height:6px;border-radius:2px;display:block;"></span></div>`;
    }
    if (item.id === "face_visor") {
      return `<div class="cos-thumb-visor" style="background:${accent};box-shadow:0 0 12px ${rgbaHex(accent, 0.7)};"></div>`;
    }
    if (item.id === "face_shades") {
      return `<svg width="40" height="20" viewBox="0 0 40 20"><rect x="2" y="4" width="36" height="4" fill="#0b0c10"/><rect x="5" y="8" width="11" height="6" fill="#0b0c10"/><rect x="24" y="8" width="11" height="6" fill="#0b0c10"/><rect x="7" y="5" width="3" height="2" fill="#fff"/><rect x="26" y="5" width="3" height="2" fill="#fff"/></svg>`;
    }
    if (item.id === "face_mask") {
      return `<div class="cos-thumb-mask" style="border-bottom:3px solid ${accent};"></div>`;
    }
    if (item.id === "face_blush") {
      return `<svg width="42" height="26" viewBox="0 0 42 26" fill="none"><path d="M11 4l1.8 4.2L17 10l-4.2 1.8L11 16l-1.8-4.2L5 10l4.2-1.8L11 4Z" fill="#f9a8d4"/><path d="M31 8l1.6 3.6L36 13l-3.4 1.4L31 18l-1.6-3.6L26 13l3.4-1.4L31 8Z" fill="#93c5fd"/></svg>`;
    }
    if (item.id === "outfit_hoodie_kz") {
      // Katana K4ZOKU icon
      return `<svg width="42" height="42" viewBox="0 0 24 24" fill="none"><path d="M5 19L16 8" stroke="#e2e8f0" stroke-width="2.4" stroke-linecap="round"/><path d="M14 6l4 4" stroke="${accent}" stroke-width="2.4" stroke-linecap="round"/><path d="M16.5 7.5L20 4" stroke="#1e222f" stroke-width="2.6" stroke-linecap="round"/><path d="M17.2 6.8L19.4 4.6" stroke="${accent}" stroke-width="1.2" stroke-linecap="round"/></svg>`;
    }
    if (item.id === "outfit_jacket_tech") {
      // Cyber Shoulder Pads icon
      return `<svg width="44" height="32" viewBox="0 0 44 32" fill="none"><path d="M4 18L10 8h8v12H4v-2Z" fill="#181c28" stroke="${accent}" stroke-width="1.8"/><path d="M40 18L34 8h-8v12h14v-2Z" fill="#181c28" stroke="${accent}" stroke-width="1.8"/><line x1="7" y1="14" x2="15" y2="14" stroke="${accent}" stroke-width="2"/><line x1="29" y1="14" x2="37" y2="14" stroke="${accent}" stroke-width="2"/></svg>`;
    }
    if (item.id === "outfit_jersey_esport") {
      // 3D Scarf icon
      return `<svg width="42" height="36" viewBox="0 0 42 36" fill="none"><rect x="7" y="6" width="28" height="9" rx="3" fill="${accent}"/><rect x="11" y="13" width="8" height="17" rx="2" fill="${shadeHex(accent, 0.78)}"/><rect x="11" y="25" width="8" height="3" fill="#f8fafc"/></svg>`;
    }
    if (item.id === "aura_ring") {
      return `<div class="cos-thumb-halo" style="width:40px;height:14px;border-color:${accent};box-shadow:0 0 14px ${rgbaHex(accent, 0.75)}"></div>`;
    }
    return `<div style="display:flex;gap:5px;align-items:center;"><span style="width:8px;height:8px;border-radius:2px;background:${accent};"></span><span style="width:11px;height:11px;border-radius:2px;background:${accent};opacity:0.7;"></span><span style="width:7px;height:7px;border-radius:2px;background:${accent};"></span></div>`;
  };

  const _skin3dInstances = new Set();

  // One clock moves the characters and the endless CSS animations, which styles.css keeps paused.
  const CLOCK_MS = 1000 / 30;
  const CLOCK_STOPPERS = ["in-background", "in-game-paused", "fluid-mode"];
  let _clock = null;
  let _clockLast = 0;

  function _tickClock() {
    const now = performance.now();
    const elapsed = Math.min(now - _clockLast, 100);
    _clockLast = now;
    _skin3dInstances.forEach((inst) => inst._advance(elapsed));
    for (const anim of document.getAnimations()) {
      if (anim instanceof CSSAnimation && anim.playState === "paused") {
        anim.currentTime = (anim.currentTime || 0) + elapsed;
      }
    }
  }

  function _syncClock() {
    const run = !document.hidden && !CLOCK_STOPPERS.some((c) => document.body.classList.contains(c));
    if (run && _clock === null) {
      _clockLast = performance.now();
      _clock = setInterval(_tickClock, CLOCK_MS);
    } else if (!run && _clock !== null) {
      clearInterval(_clock);
      _clock = null;
    }
  }

  document.addEventListener("visibilitychange", _syncClock);
  new MutationObserver(_syncClock).observe(document.body, {
    attributes: true,
    attributeFilter: ["class"],
  });
  _syncClock();

  class MinecraftSkin3D {
    constructor(container, opts = {}) {
      this.container = container;
      this.unit = opts.unit || 5.2;
      this.yaw = opts.yaw ?? -24;
      this.pitch = opts.pitch ?? -8;
      this.zoom = opts.zoom ?? 1.0;
      this.autoRotate = opts.autoRotate ?? true;
      this.pose = opts.walking === false ? "idle" : (opts.pose || "walk");
      this.overlayVisible = true;
      this.headOnly = Boolean(opts.headOnly);
      this.cosmetics = { equipped: {}, color: "#22c55e" };
      this._lastSkinUrl = "";
      this._lastVariant = "classic";
      this._lastImg = null;
      this.dragging = false;
      this.lastX = 0;
      this.lastY = 0;

      this.container.classList.add("mc3d-viewport");
      this.scene = document.createElement("div");
      this.scene.className = "mc3d-scene";
      this.rig = document.createElement("div");
      this.rig.className = "mc3d-rig";
      this.scene.appendChild(this.rig);
      this.container.innerHTML = "";
      this.container.appendChild(this.scene);

      _skin3dInstances.add(this);
      this._bindPointer();
      this._applyTransform();
    }

    _bindPointer() {
      this.container.addEventListener("pointerdown", (e) => {
        if (e.target.closest("button")) return;
        this.dragging = true;
        this.lastX = e.clientX;
        this.lastY = e.clientY;
        this.container.setPointerCapture?.(e.pointerId);
      });
      window.addEventListener("pointermove", (e) => {
        if (!this.dragging) return;
        const dx = e.clientX - this.lastX;
        const dy = e.clientY - this.lastY;
        this.lastX = e.clientX;
        this.lastY = e.clientY;
        this.yaw += dx * 0.65;
        this.pitch = Math.max(-42, Math.min(35, this.pitch - dy * 0.45));
        this._applyTransform();
      });
      window.addEventListener("pointerup", () => {
        this.dragging = false;
      });
      this.container.addEventListener(
        "wheel",
        (e) => {
          e.preventDefault();
          const delta = e.deltaY < 0 ? 0.08 : -0.08;
          this.setZoom(this.zoom + delta);
        },
        { passive: false }
      );
    }

    _applyTransform() {
      this.rig.style.transform = `scale3d(${this.zoom}, ${this.zoom}, ${this.zoom}) rotateX(${this.pitch.toFixed(1)}deg) rotateY(${this.yaw.toFixed(1)}deg)`;
    }

    setZoom(z) {
      this.zoom = Math.max(0.65, Math.min(1.55, Number(z) || 1.0));
      this._applyTransform();
    }

    setPose(poseName) {
      this.pose = poseName || "idle";
      this.rig.classList.remove("mc3d-walking", "mc3d-running", "mc3d-waving");
      if (this.pose === "walk") this.rig.classList.add("mc3d-walking");
      else if (this.pose === "run") this.rig.classList.add("mc3d-running");
      else if (this.pose === "wave") this.rig.classList.add("mc3d-waving");
    }

    setOverlayVisible(visible) {
      this.overlayVisible = Boolean(visible);
      this.rig.querySelectorAll(".mc3d-overlay").forEach((el) => {
        el.style.display = this.overlayVisible ? "" : "none";
      });
    }

    setCosmetics(cosmeticsState) {
      if (!cosmeticsState) return;
      this.cosmetics = {
        equipped: { ...(cosmeticsState.equipped || {}) },
        color: cosmeticsState.color || "#22c55e",
      };
      if (this._lastImg) {
        this._buildCharacter(this._lastImg, this._lastVariant);
      }
    }

    setHeadOnly(enabled) {
      this.headOnly = Boolean(enabled);
      this.rig.classList.toggle("mc3d-head-only", this.headOnly);
      if (this._lastImg) {
        this._buildCharacter(this._lastImg, this._lastVariant);
      }
    }

    setCameraPreset(preset) {
      if (preset === "front") {
        this.yaw = 0;
        this.pitch = -4;
      } else if (preset === "back") {
        this.yaw = 180;
        this.pitch = -4;
      } else if (preset === "side") {
        this.yaw = -90;
        this.pitch = -4;
      } else {
        this.yaw = -24;
        this.pitch = -8;
      }
      this._applyTransform();
    }

    /** Turn the character: 21 degrees per second, whatever the screen's refresh rate. */
    _advance(elapsedMs) {
      if (!this.autoRotate || this.dragging || this.container.offsetParent === null) return;
      this.yaw = (this.yaw + 0.021 * elapsedMs) % 360;
      this._applyTransform();
    }

    setWalking(enabled) {
      this.setPose(enabled ? "walk" : "idle");
    }

    get walking() {
      return this.pose !== "idle";
    }

    setAutoRotate(enabled) {
      this.autoRotate = Boolean(enabled);
    }

    resetView() {
      this.zoom = 1.0;
      this.setCameraPreset("iso");
    }

    loadSkin(dataUrl, variant = "classic") {
      if (!dataUrl) return;
      this._lastSkinUrl = dataUrl;
      this._lastVariant = variant === "slim" ? "slim" : "classic";
      const img = new Image();
      img.onload = () => {
        this._lastImg = img;
        this._buildCharacter(img, this._lastVariant);
      };
      img.src = dataUrl;
    }

    _attachHeadCosmetics(headWrap, U) {
      const eq = this.cosmetics.equipped || {};
      const color = this.cosmetics.color || "#22c55e";
      const dark = shadeHex(color, 0.58);
      const bright = shadeHex(color, 1.32);

      // --- HATS (All pure separate 3D voxel models) ---
      if (eq.hat === "hat_crown") {
        const crownUrl = makeCrownFace(color);
        const crown = buildBox(
          9.0 * U,
          3.1 * U,
          9.0 * U,
          { front: crownUrl, back: crownUrl, left: crownUrl, right: crownUrl },
          "mc3d-cos-crown"
        );
        crown.style.transform = `translate3d(0px, ${-5.4 * U}px, 0px)`;
        headWrap.appendChild(crown);
      } else if (eq.hat === "hat_halo") {
        const haloWrap = document.createElement("div");
        haloWrap.className = "mc3d-part mc3d-cos-halo-wrap";
        haloWrap.style.transform = `translate3d(0px, ${-6.8 * U}px, 0px)`;
        const halo = document.createElement("div");
        halo.className = "mc3d-cos-halo";
        const sz = 9.4 * U;
        halo.style.width = `${sz}px`;
        halo.style.height = `${sz}px`;
        halo.style.marginLeft = `${-sz / 2}px`;
        halo.style.marginTop = `${-sz / 2}px`;
        halo.style.borderColor = color;
        halo.style.boxShadow = `0 0 14px ${rgbaHex(color, 0.75)}, inset 0 0 8px ${rgbaHex(color, 0.55)}`;
        haloWrap.appendChild(halo);
        headWrap.appendChild(haloWrap);
      } else if (eq.hat === "hat_horns") {
        const hornFaces = { front: color, back: dark, left: color, right: dark, top: bright, bottom: dark };
        [-1, 1].forEach((dir) => {
          const horn = buildBox(1.8 * U, 4.2 * U, 1.8 * U, hornFaces, "mc3d-cos-horn");
          horn.style.transform = `translate3d(${dir * 4.2 * U}px, ${-4.8 * U}px, ${1.0 * U}px) rotateZ(${dir * 26}deg) rotateX(12deg)`;
          headWrap.appendChild(horn);
        });
      } else if (eq.hat === "hat_cat_ears") {
        const earDark = "#181a24";
        const earFaces = { front: color, back: earDark, left: earDark, right: earDark, top: earDark, bottom: earDark };
        [-1, 1].forEach((dir) => {
          const ear = buildBox(2.5 * U, 2.7 * U, 1.4 * U, earFaces, "mc3d-cos-ear");
          ear.style.transform = `translate3d(${dir * 2.8 * U}px, ${-5.1 * U}px, ${0.4 * U}px) rotateZ(${dir * 10}deg)`;
          headWrap.appendChild(ear);
        });
      } else if (eq.hat === "hat_bandana") {
        // Real 3D Tactical Bandana Ring + Glowing Front Crest + Flowing Back Tails
        const band = buildBox(
          9.3 * U,
          1.7 * U,
          9.3 * U,
          { front: "#151822", back: "#151822", left: "#191d29", right: "#191d29", top: "#1e2230", bottom: "#11131a" },
          "mc3d-cos-bandana"
        );
        band.style.transform = `translate3d(0px, ${-2.4 * U}px, 0px)`;
        headWrap.appendChild(band);

        const crest = buildBox(
          4.2 * U,
          1.3 * U,
          0.6 * U,
          { front: color, back: dark, left: dark, right: dark, top: bright, bottom: dark },
          "mc3d-cos-bandana-crest"
        );
        crest.style.transform = `translate3d(0px, ${-2.4 * U}px, ${4.8 * U}px)`;
        headWrap.appendChild(crest);

        [-1, 1].forEach((dir) => {
          const tail = buildBox(
            1.1 * U,
            4.2 * U,
            0.5 * U,
            { front: color, back: dark, left: dark, right: dark, top: bright, bottom: dark },
            "mc3d-cos-bandana-tail"
          );
          tail.style.transform = `translate3d(${dir * 1.1 * U}px, ${-0.6 * U}px, ${-5.15 * U}px) rotateZ(${dir * 14}deg) rotateX(-20deg)`;
          headWrap.appendChild(tail);
        });
      }

      // --- FACE (All pure separate 3D voxel accessories, zero skin clipping!) ---
      if (eq.face === "face_visor") {
        // Sculpted 3D Cyber Visor + Twin Side Temple Arms
        const visor = buildBox(
          9.0 * U,
          2.0 * U,
          0.9 * U,
          {
            front: `linear-gradient(135deg, ${bright} 0%, ${color} 55%, ${dark} 100%)`,
            back: dark,
            left: "#12151e",
            right: "#12151e",
            top: "#181c26",
            bottom: "#12151e",
          },
          "mc3d-cos-visor"
        );
        visor.style.transform = `translate3d(0px, ${-0.3 * U}px, ${4.75 * U}px)`;
        headWrap.appendChild(visor);

        [-1, 1].forEach((dir) => {
          const arm = buildBox(
            0.7 * U,
            1.0 * U,
            5.2 * U,
            { front: color, back: "#141720", left: "#181c26", right: "#181c26", top: "#202534", bottom: "#11131a" }
          );
          arm.style.transform = `translate3d(${dir * 4.55 * U}px, ${-0.3 * U}px, ${2.2 * U}px)`;
          headWrap.appendChild(arm);
        });
      } else if (eq.face === "face_shades") {
        // Crisp 3D Pixel Shades
        const c = document.createElement("canvas");
        c.width = 16;
        c.height = 4;
        const sctx = c.getContext("2d");
        sctx.imageSmoothingEnabled = false;
        sctx.fillStyle = "#0b0d12";
        sctx.fillRect(0, 0, 16, 2);
        sctx.fillRect(1, 2, 5, 2);
        sctx.fillRect(10, 2, 5, 2);
        sctx.fillStyle = "#f8fafc";
        sctx.fillRect(2, 1, 2, 1);
        sctx.fillRect(11, 1, 2, 1);
        const shadesUrl = c.toDataURL("image/png");

        const front = buildBox(
          9.1 * U,
          2.1 * U,
          0.6 * U,
          { front: shadesUrl, back: "#0b0d12", left: "#0b0d12", right: "#0b0d12", top: "#151821", bottom: "transparent" }
        );
        front.style.transform = `translate3d(0px, ${-0.25 * U}px, ${4.72 * U}px)`;
        headWrap.appendChild(front);

        [-1, 1].forEach((dir) => {
          const temple = buildBox(0.55 * U, 0.75 * U, 5.4 * U, {
            front: "#0b0d12",
            back: "#0b0d12",
            left: "#13161f",
            right: "#13161f",
            top: "#191d28",
            bottom: "#0b0d12",
          });
          temple.style.transform = `translate3d(${dir * 4.55 * U}px, ${-0.6 * U}px, ${2.1 * U}px)`;
          headWrap.appendChild(temple);
        });
      } else if (eq.face === "face_mask") {
        // 3D Tactical Ninja Mask
        const mask = buildBox(
          9.0 * U,
          3.1 * U,
          0.9 * U,
          { front: "#141720", back: "#0f1118", left: "#181c26", right: "#181c26", top: "#1e2230", bottom: "#0e1017" }
        );
        mask.style.transform = `translate3d(0px, ${2.35 * U}px, ${4.68 * U}px)`;
        headWrap.appendChild(mask);

        const stripe = buildBox(
          5.0 * U,
          0.75 * U,
          0.35 * U,
          { front: color, back: dark, left: dark, right: dark, top: bright, bottom: dark }
        );
        stripe.style.transform = `translate3d(0px, ${2.45 * U}px, ${5.18 * U}px)`;
        headWrap.appendChild(stripe);

        const strap = buildBox(
          9.2 * U,
          0.9 * U,
          9.2 * U,
          { front: "transparent", back: "#13161f", left: "#13161f", right: "#13161f", top: "transparent", bottom: "transparent" }
        );
        strap.style.transform = `translate3d(0px, ${2.1 * U}px, 0px)`;
        headWrap.appendChild(strap);
      } else if (eq.face === "face_blush") {
        // Twin Floating 3D Pastel Sparkle Cubes beside cheeks
        [-1, 1].forEach((dir) => {
          const star = buildBox(
            1.2 * U,
            1.2 * U,
            1.2 * U,
            {
              front: dir === -1 ? "#f9a8d4" : "#93c5fd",
              back: dir === -1 ? "#f472b6" : "#60a5fa",
              left: "#fff1f7",
              right: "#fff1f7",
              top: "#ffffff",
              bottom: "#e2e8f0",
            },
            "mc3d-cos-spark"
          );
          star.style.transform = `translate3d(${dir * 5.4 * U}px, ${1.0 * U}px, ${4.2 * U}px) rotateZ(45deg)`;
          headWrap.appendChild(star);
        });
      }
    }

    _attachBodyCosmetics(U) {
      const eq = this.cosmetics.equipped || {};
      const color = this.cosmetics.color || "#22c55e";
      const dark = shadeHex(color, 0.58);
      const bright = shadeHex(color, 1.32);

      // 3D Cape
      if (eq.cape) {
        const capeUrl = makeCapeTexture(eq.cape, color);
        const pivot = document.createElement("div");
        pivot.className = "mc3d-part mc3d-cape-pivot";
        pivot.style.transform = `translate3d(0px, ${-7.8 * U}px, ${-2.55 * U}px)`;
        const swing = document.createElement("div");
        swing.className = "mc3d-cape-swing";
        const capeBox = buildBox(
          9.8 * U,
          15.5 * U,
          0.7 * U,
          {
            front: capeUrl,
            back: capeUrl,
            left: "#14161e",
            right: "#14161e",
            top: "#14161e",
            bottom: color,
          },
          "mc3d-cos-cape"
        );
        capeBox.style.transform = `translate3d(0px, ${7.75 * U}px, ${-0.55 * U}px)`;
        swing.appendChild(capeBox);
        pivot.appendChild(swing);
        this.rig.appendChild(pivot);
      }

      // 3D Wings
      if (eq.wings) {
        const wingUrl = makeWingTexture(eq.wings, color);
        const wW = 12.5 * U;
        const wH = 13.5 * U;
        [
          { cls: "mc3d-wing-r", dir: -1 },
          { cls: "mc3d-wing-l", dir: 1 },
        ].forEach(({ cls, dir }) => {
          const pivot = document.createElement("div");
          pivot.className = `mc3d-part mc3d-wing-pivot ${cls}`;
          pivot.style.transform = `translate3d(${dir * 1.5 * U}px, ${-4.5 * U}px, ${-2.9 * U}px)`;
          const flap = document.createElement("div");
          flap.className = "mc3d-wing-flap";
          const panel = document.createElement("div");
          panel.className = "mc3d-wing-panel";
          panel.style.width = `${wW}px`;
          panel.style.height = `${wH}px`;
          panel.style.marginTop = `${-wH / 2}px`;
          panel.style.marginLeft = dir === 1 ? "0px" : `${-wW}px`;
          panel.style.backgroundImage = `url(${wingUrl})`;
          if (dir === -1) {
            panel.style.transform = "scaleX(-1)";
          }
          flap.appendChild(panel);
          pivot.appendChild(flap);
          this.rig.appendChild(pivot);
        });
      }

      // 3D Back & Style Accessories (Pure separate 3D voxel geometry!)
      if (eq.outfit === "outfit_hoodie_kz") {
        // Real 3D K4ZOKU Katana mounted diagonally across the back
        const katanaWrap = document.createElement("div");
        katanaWrap.className = "mc3d-part mc3d-cos-katana";
        katanaWrap.style.transform = `translate3d(${0.4 * U}px, ${-2.6 * U}px, ${(eq.cape ? -3.6 : -2.9) * U}px) rotateZ(-36deg)`;

        // Scabbard / Blade
        const scabbard = buildBox(1.3 * U, 15.0 * U, 1.2 * U, {
          front: "#151822",
          back: "#1b1f2c",
          left: color,
          right: dark,
          top: "#222736",
          bottom: color,
        });
        scabbard.style.transform = `translate3d(0px, ${2.0 * U}px, 0px)`;
        katanaWrap.appendChild(scabbard);

        // Glowing Guard (Tsuba)
        const guard = buildBox(3.4 * U, 0.9 * U, 2.2 * U, {
          front: color,
          back: color,
          left: dark,
          right: dark,
          top: bright,
          bottom: dark,
        });
        guard.style.transform = `translate3d(0px, ${-5.7 * U}px, 0px)`;
        katanaWrap.appendChild(guard);

        // Wrapped Hilt (Tsuka)
        const hilt = buildBox(1.1 * U, 5.0 * U, 1.1 * U, {
          front: "#e2e8f0",
          back: "#cbd5e1",
          left: "#141720",
          right: "#141720",
          top: color,
          bottom: "#141720",
        });
        hilt.style.transform = `translate3d(0px, ${-8.5 * U}px, 0px)`;
        katanaWrap.appendChild(hilt);

        this.rig.appendChild(katanaWrap);
      } else if (eq.outfit === "outfit_jacket_tech") {
        // Twin 3D Cyber Shoulder Pads
        [-1, 1].forEach((dir) => {
          const pad = buildBox(4.8 * U, 2.2 * U, 5.4 * U, {
            front: "#161924",
            back: "#131620",
            left: dir === 1 ? color : "#1c202e",
            right: dir === -1 ? color : "#1c202e",
            top: "#232838",
            bottom: "#0f1118",
          });
          pad.style.transform = `translate3d(${dir * 6.1 * U}px, ${-7.6 * U}px, 0px) rotateZ(${dir * 8}deg)`;
          this.rig.appendChild(pad);

          const strip = buildBox(4.9 * U, 0.65 * U, 5.55 * U, {
            front: color,
            back: color,
            left: bright,
            right: bright,
            top: bright,
            bottom: dark,
          });
          strip.style.transform = `translate3d(${dir * 6.1 * U}px, ${-8.2 * U}px, 0px) rotateZ(${dir * 8}deg)`;
          this.rig.appendChild(strip);
        });
      } else if (eq.outfit === "outfit_jersey_esport") {
        // Real 3D Wrapped K4ZOKU Scarf + Animated Flowing Tail
        const collar = buildBox(9.2 * U, 2.3 * U, 5.4 * U, {
          front: color,
          back: dark,
          left: color,
          right: color,
          top: bright,
          bottom: dark,
        });
        collar.style.transform = `translate3d(0px, ${-7.4 * U}px, 0px)`;
        this.rig.appendChild(collar);

        const tailPivot = document.createElement("div");
        tailPivot.className = "mc3d-part";
        tailPivot.style.transform = `translate3d(${2.3 * U}px, ${-6.5 * U}px, ${-2.8 * U}px)`;
        const tailSwing = document.createElement("div");
        tailSwing.className = "mc3d-cape-swing";
        const tailBox = buildBox(2.5 * U, 8.2 * U, 0.8 * U, {
          front: color,
          back: dark,
          left: dark,
          right: dark,
          top: bright,
          bottom: "#f8fafc",
        });
        tailBox.style.transform = `translate3d(0px, ${4.1 * U}px, 0px)`;
        tailSwing.appendChild(tailBox);
        tailPivot.appendChild(tailSwing);
        this.rig.appendChild(tailPivot);
      }

      // 3D Auras
      if (eq.aura === "aura_ring") {
        const ringWrap = document.createElement("div");
        ringWrap.className = "mc3d-part mc3d-aura-ring-wrap";
        ringWrap.style.transform = `translate3d(0px, ${16.1 * U}px, 0px) rotateX(90deg)`;
        const ring = document.createElement("div");
        ring.className = "mc3d-aura-ring";
        const sz = 16.5 * U;
        ring.style.width = `${sz}px`;
        ring.style.height = `${sz}px`;
        ring.style.marginLeft = `${-sz / 2}px`;
        ring.style.marginTop = `${-sz / 2}px`;
        ring.style.borderColor = color;
        ring.style.boxShadow = `0 0 18px ${rgbaHex(color, 0.7)}, inset 0 0 14px ${rgbaHex(color, 0.4)}`;
        ringWrap.appendChild(ring);
        this.rig.appendChild(ringWrap);
      } else if (eq.aura === "aura_sparks") {
        const orbit = document.createElement("div");
        orbit.className = "mc3d-part mc3d-aura-orbit";
        const radius = 10.5 * U;
        const heights = [-8 * U, -1 * U, 5 * U, -4 * U];
        for (let i = 0; i < 4; i++) {
          const angle = i * 90;
          const spark = document.createElement("div");
          spark.className = "mc3d-aura-spark";
          const sz = 2.0 * U;
          spark.style.width = `${sz}px`;
          spark.style.height = `${sz}px`;
          spark.style.marginLeft = `${-sz / 2}px`;
          spark.style.marginTop = `${-sz / 2}px`;
          spark.style.background = color;
          spark.style.boxShadow = `0 0 10px ${color}`;
          spark.style.transform = `rotateY(${angle}deg) translate3d(${radius}px, ${heights[i]}px, 0px)`;
          orbit.appendChild(spark);
        }
        this.rig.appendChild(orbit);
      }
    }

    _buildCharacter(rawImg, variant) {
      const U = this.headOnly ? this.unit * 1.95 : this.unit;
      const armW = variant === "slim" ? 3 : 4;
      // Keep the base skin 100% pure & untouched — ALL cosmetics are separate 3D models!
      const img = rawImg;
      const is64 = img.height >= 64;

      this.rig.innerHTML = "";
      this.setPose(this.headOnly ? "idle" : this.pose);

      // Head (8x8x8) + Hat Layer (8.7x8.7x8.7)
      const headWrap = document.createElement("div");
      headWrap.className = "mc3d-part mc3d-head";
      headWrap.style.transform = this.headOnly ? "translate3d(0px, 0px, 0px)" : `translate3d(0px, ${-12 * U}px, 0px)`;
      headWrap.appendChild(
        buildBox(8 * U, 8 * U, 8 * U, {
          front: sliceFace(img, [8, 8, 8, 8]),
          back: sliceFace(img, [24, 8, 8, 8]),
          right: sliceFace(img, [0, 8, 8, 8]),
          left: sliceFace(img, [16, 8, 8, 8]),
          top: sliceFace(img, [8, 0, 8, 8]),
          bottom: sliceFace(img, [16, 0, 8, 8]),
        })
      );
      headWrap.appendChild(
        buildBox(
          8.7 * U,
          8.7 * U,
          8.7 * U,
          {
            front: sliceFace(img, [40, 8, 8, 8]),
            back: sliceFace(img, [56, 8, 8, 8]),
            right: sliceFace(img, [32, 8, 8, 8]),
            left: sliceFace(img, [48, 8, 8, 8]),
            top: sliceFace(img, [40, 0, 8, 8]),
            bottom: sliceFace(img, [48, 0, 8, 8]),
          },
          "mc3d-overlay"
        )
      );
      this._attachHeadCosmetics(headWrap, U);
      this.rig.appendChild(headWrap);

      if (this.headOnly) {
        this.setOverlayVisible(this.overlayVisible);
        return;
      }

      // Ground Shadow Disc beneath feet
      const shadow = document.createElement("div");
      shadow.className = "mc3d-ground-shadow";
      shadow.style.width = `${13 * U}px`;
      shadow.style.height = `${13 * U}px`;
      shadow.style.marginLeft = `${-6.5 * U}px`;
      shadow.style.marginTop = `${-6.5 * U}px`;
      shadow.style.transform = `translate3d(0px, ${16.4 * U}px, 0px) rotateX(90deg)`;
      this.rig.appendChild(shadow);

      // Torso (8x12x4)
      const torsoWrap = document.createElement("div");
      torsoWrap.className = "mc3d-part mc3d-torso";
      torsoWrap.style.transform = `translate3d(0px, ${-2 * U}px, 0px)`;
      torsoWrap.appendChild(
        buildBox(8 * U, 12 * U, 4 * U, {
          front: sliceFace(img, [20, 20, 8, 12], [20, 36, 8, 12]),
          back: sliceFace(img, [32, 20, 8, 12], [32, 36, 8, 12]),
          right: sliceFace(img, [16, 20, 4, 12], [16, 36, 4, 12]),
          left: sliceFace(img, [28, 20, 4, 12], [28, 36, 4, 12]),
          top: sliceFace(img, [20, 16, 8, 4], [20, 32, 8, 4]),
          bottom: sliceFace(img, [28, 16, 8, 4], [28, 32, 8, 4]),
        })
      );
      this.rig.appendChild(torsoWrap);

      const attachLimb = (pivotClass, px, py, w, h, d, faces) => {
        const pivot = document.createElement("div");
        pivot.className = `mc3d-part mc3d-pivot ${pivotClass}`;
        pivot.style.transform = `translate3d(${px}px, ${py}px, 0px)`;
        const swing = document.createElement("div");
        swing.className = "mc3d-swing";
        const box = buildBox(w, h, d, faces);
        box.style.transform = `translate3d(0px, ${h / 2}px, 0px)`;
        swing.appendChild(box);
        pivot.appendChild(swing);
        this.rig.appendChild(pivot);
      };

      const rArmFaces = {
        front: sliceFace(img, [44, 20, armW, 12], [44, 36, armW, 12]),
        back: sliceFace(img, [48 + armW, 20, armW, 12], [48 + armW, 36, armW, 12]),
        right: sliceFace(img, [40, 20, 4, 12], [40, 36, 4, 12]),
        left: sliceFace(img, [44 + armW, 20, 4, 12], [44 + armW, 36, 4, 12]),
        top: sliceFace(img, [44, 16, armW, 4], [44, 32, armW, 4]),
        bottom: sliceFace(img, [44 + armW, 16, armW, 4], [44 + armW, 32, armW, 4]),
      };
      attachLimb("mc3d-arm-r", -(4 + armW / 2) * U, -8 * U, armW * U, 12 * U, 4 * U, rArmFaces);

      const lArmFaces = is64
        ? {
            front: sliceFace(img, [36, 52, armW, 12], [52, 52, armW, 12]),
            back: sliceFace(img, [40 + armW, 52, armW, 12], [56 + armW, 52, armW, 12]),
            right: sliceFace(img, [32, 52, 4, 12], [48, 52, 4, 12]),
            left: sliceFace(img, [36 + armW, 52, 4, 12], [52 + armW, 52, 4, 12]),
            top: sliceFace(img, [36, 48, armW, 4], [52, 48, armW, 4]),
            bottom: sliceFace(img, [36 + armW, 48, armW, 4], [52 + armW, 48, armW, 4]),
          }
        : rArmFaces;
      attachLimb("mc3d-arm-l", (4 + armW / 2) * U, -8 * U, armW * U, 12 * U, 4 * U, lArmFaces);

      const rLegFaces = {
        front: sliceFace(img, [4, 20, 4, 12], [4, 36, 4, 12]),
        back: sliceFace(img, [12, 20, 4, 12], [12, 36, 4, 12]),
        right: sliceFace(img, [0, 20, 4, 12], [0, 36, 4, 12]),
        left: sliceFace(img, [8, 20, 4, 12], [8, 36, 4, 12]),
        top: sliceFace(img, [4, 16, 4, 4], [4, 32, 4, 4]),
        bottom: sliceFace(img, [8, 16, 4, 4], [8, 32, 4, 4]),
      };
      attachLimb("mc3d-leg-r", -2 * U, 4 * U, 4 * U, 12 * U, 4 * U, rLegFaces);

      const lLegFaces = is64
        ? {
            front: sliceFace(img, [20, 52, 4, 12], [4, 52, 4, 12]),
            back: sliceFace(img, [28, 52, 4, 12], [12, 52, 4, 12]),
            right: sliceFace(img, [16, 52, 4, 12], [0, 52, 4, 12]),
            left: sliceFace(img, [24, 52, 4, 12], [8, 52, 4, 12]),
            top: sliceFace(img, [20, 48, 4, 4], [4, 48, 4, 4]),
            bottom: sliceFace(img, [24, 48, 4, 4], [8, 48, 4, 4]),
          }
        : rLegFaces;
      attachLimb("mc3d-leg-l", 2 * U, 4 * U, 4 * U, 12 * U, 4 * U, lLegFaces);

      this._attachBodyCosmetics(U);
      this.setOverlayVisible(this.overlayVisible);
    }
  }

  window.MinecraftSkin3D = MinecraftSkin3D;
})();
