/**
 * Lightweight, zero-dependency 3D Minecraft Skin Viewer using CSS 3D preserve-3d + Pixelated Canvas UVs.
 * Works 100% offline with local .png data URLs and supports 360° mouse drag, auto-spin, and walk animation.
 */
(function () {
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
        face.style.backgroundImage = `url(${faces[def.name]})`;
      }
      box.appendChild(face);
    }
    return box;
  }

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
      this._lastSkinUrl = "";
      this._lastVariant = "classic";
      this.dragging = false;
      this.lastX = 0;
      this.lastY = 0;
      this._raf = null;

      this.container.classList.add("mc3d-viewport");
      this.scene = document.createElement("div");
      this.scene.className = "mc3d-scene";
      this.rig = document.createElement("div");
      this.rig.className = "mc3d-rig";
      this.scene.appendChild(this.rig);
      this.container.innerHTML = "";
      this.container.appendChild(this.scene);

      this._bindPointer();
      this._applyTransform();
      this._startLoop();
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
      this.container.addEventListener("wheel", (e) => {
        e.preventDefault();
        const delta = e.deltaY < 0 ? 0.08 : -0.08;
        this.setZoom(this.zoom + delta);
      }, { passive: false });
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

    setHeadOnly(enabled) {
      this.headOnly = Boolean(enabled);
      this.rig.classList.toggle("mc3d-head-only", this.headOnly);
      if (this._lastSkinUrl) {
        this.loadSkin(this._lastSkinUrl, this._lastVariant);
      }
    }

    setCameraPreset(preset) {
      if (preset === "front") { this.yaw = 0; this.pitch = -4; }
      else if (preset === "back") { this.yaw = 180; this.pitch = -4; }
      else if (preset === "side") { this.yaw = -90; this.pitch = -4; }
      else { this.yaw = -24; this.pitch = -8; }
      this._applyTransform();
    }

    _startLoop() {
      const step = () => {
        if (
          this.autoRotate &&
          !this.dragging &&
          !document.hidden &&
          !document.body.classList.contains("in-game-paused") &&
          !document.body.classList.contains("fluid-mode") &&
          this.container.offsetParent !== null
        ) {
          this.yaw = (this.yaw + 0.35) % 360;
          this._applyTransform();
        }
        this._raf = requestAnimationFrame(step);
      };
      this._raf = requestAnimationFrame(step);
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
      this._lastVariant = variant;
      const img = new Image();
      img.onload = () => this._buildCharacter(img, variant === "slim" ? "slim" : "classic");
      img.src = dataUrl;
    }

    _buildCharacter(img, variant) {
      const U = this.headOnly ? this.unit * 1.95 : this.unit;
      const armW = variant === "slim" ? 3 : 4;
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

      // Helper for pivoted limbs so walk animation never overrides limb translation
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

      // Right Arm (viewer's left)
      const rArmFaces = {
        front: sliceFace(img, [44, 20, armW, 12], [44, 36, armW, 12]),
        back: sliceFace(img, [48 + armW, 20, armW, 12], [48 + armW, 36, armW, 12]),
        right: sliceFace(img, [40, 20, 4, 12], [40, 36, 4, 12]),
        left: sliceFace(img, [44 + armW, 20, 4, 12], [44 + armW, 36, 4, 12]),
        top: sliceFace(img, [44, 16, armW, 4], [44, 32, armW, 4]),
        bottom: sliceFace(img, [44 + armW, 16, armW, 4], [44 + armW, 32, armW, 4]),
      };
      attachLimb("mc3d-arm-r", -(4 + armW / 2) * U, -8 * U, armW * U, 12 * U, 4 * U, rArmFaces);

      // Left Arm (viewer's right)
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

      // Right Leg
      const rLegFaces = {
        front: sliceFace(img, [4, 20, 4, 12], [4, 36, 4, 12]),
        back: sliceFace(img, [12, 20, 4, 12], [12, 36, 4, 12]),
        right: sliceFace(img, [0, 20, 4, 12], [0, 36, 4, 12]),
        left: sliceFace(img, [8, 20, 4, 12], [8, 36, 4, 12]),
        top: sliceFace(img, [4, 16, 4, 4], [4, 32, 4, 4]),
        bottom: sliceFace(img, [8, 16, 4, 4], [8, 32, 4, 4]),
      };
      attachLimb("mc3d-leg-r", -2 * U, 4 * U, 4 * U, 12 * U, 4 * U, rLegFaces);

      // Left Leg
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
      this.setOverlayVisible(this.overlayVisible);
    }
  }

  window.MinecraftSkin3D = MinecraftSkin3D;
})();
