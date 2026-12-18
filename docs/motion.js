/* ==========================================================================
   Hyprland Studio — Instrument Motion & Topographic Canvas Engine
   Zero-dependency Perlin fbm + Marching Squares contours, live HUD telemetry,
   3D scroll-driven Hyprland stack strata, rotating SVG distro orbital map,
   count-up metrics, scroll reveals, UTC clock, and calibration boot.
   ========================================================================== */
(function () {
  "use strict";

  const $ = (s, r = document) => r.querySelector(s);
  const $$ = (s, r = document) => [...r.querySelectorAll(s)];
  const RM = matchMedia("(prefers-reduced-motion: reduce)").matches;
  const pad = (n, w = 4) => String(Math.round(n)).padStart(w, "0");

  function getThemePalette() {
    const isLight = document.documentElement.getAttribute("data-theme") === "light";
    return isLight
      ? { rgb: "0,108,128", amberRgb: "166,110,0", hex: "#006C80", amberHex: "#A66E00", mintHex: "#0A7D6B", skyHex: "#007791", alertHex: "#C42700" }
      : { rgb: "0,227,255", amberRgb: "221,163,34", hex: "#00E3FF", amberHex: "#DDA322", mintHex: "#4EFFE3", skyHex: "#28F9EB", alertHex: "#FF2C00" };
  }

  /* ===================== PERLIN FBM NOISE ===================== */
  const perm = new Uint8Array(512);
  let seed = 4219;
  const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const p0 = Uint8Array.from({ length: 256 }, (_, i) => i);
  for (let i = 255; i > 0; i--) {
    const j = (rnd() * (i + 1)) | 0;
    const t = p0[i]; p0[i] = p0[j]; p0[j] = t;
  }
  for (let i = 0; i < 512; i++) perm[i] = p0[i & 255];

  const fade = t => t * t * t * (t * (t * 6 - 15) + 10);
  const lerp = (a, b, t) => a + (b - a) * t;
  const grad = (h, x, y) => ((h & 1) ? -x : x) + ((h & 2) ? -y : y);

  function perlin(x, y) {
    const X = Math.floor(x) & 255;
    const Y = Math.floor(y) & 255;
    x -= Math.floor(x);
    y -= Math.floor(y);
    const u = fade(x);
    const v = fade(y);
    const A = perm[X] + Y;
    const B = perm[X + 1] + Y;
    return lerp(
      lerp(grad(perm[A], x, y), grad(perm[B], x - 1, y), u),
      lerp(grad(perm[A + 1], x, y - 1), grad(perm[B + 1], x - 1, y - 1), u),
      v
    );
  }

  function fbm(x, y, oct = 4) {
    let a = 0.5, f = 1, s = 0;
    for (let i = 0; i < oct; i++) {
      s += a * perlin(x * f, y * f);
      f *= 2.02;
      a *= 0.5;
    }
    return s;
  }

  /* ===================== MARCHING SQUARES ===================== */
  function contours(vals, cols, rows, cs, levels) {
    const paths = levels.map(() => new Path2D());
    for (let j = 0; j < rows - 1; j++) {
      for (let i = 0; i < cols - 1; i++) {
        const k = j * cols + i;
        const a = vals[k], b = vals[k + 1], c = vals[k + cols + 1], d = vals[k + cols];
        const mn = Math.min(a, b, c, d), mx = Math.max(a, b, c, d);
        const x = i * cs, y = j * cs;
        for (let L = 0; L < levels.length; L++) {
          const t = levels[L];
          if (t < mn || t > mx) continue;
          const idx = (a > t ? 8 : 0) | (b > t ? 4 : 0) | (c > t ? 2 : 0) | (d > t ? 1 : 0);
          if (idx === 0 || idx === 15) continue;
          const top = [x + cs * (t - a) / (b - a), y];
          const rgt = [x + cs, y + cs * (t - b) / (c - b)];
          const bot = [x + cs * (t - d) / (c - d), y + cs];
          const lft = [x, y + cs * (t - a) / (d - a)];
          const P = paths[L];
          const seg = (p, q) => { P.moveTo(p[0], p[1]); P.lineTo(q[0], q[1]); };
          switch (idx) {
            case 1: case 14: seg(lft, bot); break;
            case 2: case 13: seg(bot, rgt); break;
            case 3: case 12: seg(lft, rgt); break;
            case 4: case 11: seg(top, rgt); break;
            case 5: seg(lft, top); seg(bot, rgt); break;
            case 6: case 9: seg(top, bot); break;
            case 7: case 8: seg(lft, top); break;
            case 10: seg(top, rgt); seg(lft, bot); break;
          }
        }
      }
    }
    return paths;
  }

  /* ===================== TOPOGRAPHIC CANVAS ===================== */
  const LEVELS = Array.from({ length: 20 }, (_, i) => 0.08 + i * 0.044);
  const MAJOR = 4;
  const DATUM = 9;

  function heroField(x, y, t, W, H) {
    const s = 0.0024;
    let v = fbm(x * s + t * 0.011, y * s - t * 0.005, 4);
    const dx = x / Math.max(W, 1) - 0.68;
    const dy = y / Math.max(H, 1) - 0.42;
    v += 0.40 * Math.exp(-(dx * dx * 5 + dy * dy * 7));
    return Math.min(1, Math.max(0, v * 0.88 + 0.38));
  }

  function TopoLayer(canvas, opts = {}) {
    if (!canvas) return null;
    const ctx = canvas.getContext("2d");
    const st = { W: 0, H: 0, dpr: 1, cs: 11, cols: 0, rows: 0, vals: null, paths: null, t: opts.t0 || 0, mx: -9999, my: -9999 };

    function resize() {
      const r = canvas.getBoundingClientRect();
      st.dpr = Math.min(devicePixelRatio || 1, 2);
      st.W = Math.max(r.width, 1);
      st.H = Math.max(r.height, 1);
      canvas.width = Math.round(st.W * st.dpr);
      canvas.height = Math.round(st.H * st.dpr);
      st.cs = st.W < 720 ? 15 : 11;
      st.cols = Math.ceil(st.W / st.cs) + 2;
      st.rows = Math.ceil(st.H / st.cs) + 2;
      st.vals = new Float32Array(st.cols * st.rows);
    }

    function compute() {
      const { cols, rows, cs, vals, t, W, H } = st;
      for (let j = 0; j < rows; j++) {
        for (let i = 0; i < cols; i++) {
          vals[j * cols + i] = heroField(i * cs + (opts.offX || 0), j * cs + (opts.offY || 0), t, W, H);
        }
      }
      st.paths = contours(vals, cols, rows, cs, LEVELS);
    }

    function strokeAll(alphaMinor, alphaMajor, wMinor, wMajor, rgb) {
      const P = st.paths;
      if (!P) return;
      for (let L = 0; L < P.length; L++) {
        if (L === DATUM) continue;
        const major = L % MAJOR === 0;
        ctx.strokeStyle = `rgba(${rgb},${major ? alphaMajor : alphaMinor})`;
        ctx.lineWidth = major ? wMajor : wMinor;
        ctx.stroke(P[L]);
      }
    }

    function draw() {
      if (!st.paths) return;
      const { dpr, W, H } = st;
      const pal = getThemePalette();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, W, H);
      ctx.lineJoin = "round";
      const k = opts.dim || 1;
      strokeAll(0.12 * k, 0.38 * k, 0.7, 1.15, pal.rgb);

      ctx.save();
      ctx.setLineDash([6, 5]);
      ctx.strokeStyle = `rgba(${pal.amberRgb},${0.52 * k})`;
      ctx.lineWidth = 1.1;
      ctx.stroke(st.paths[DATUM]);
      ctx.restore();

      if (st.mx > -999) {
        ctx.save();
        ctx.beginPath();
        ctx.arc(st.mx, st.my, 165, 0, Math.PI * 2);
        ctx.clip();
        const g = ctx.createRadialGradient(st.mx, st.my, 0, st.mx, st.my, 165);
        g.addColorStop(0, `rgba(${pal.rgb},0.07)`);
        g.addColorStop(1, `rgba(${pal.rgb},0)`);
        ctx.fillStyle = g;
        ctx.fillRect(st.mx - 165, st.my - 165, 330, 330);
        strokeAll(0.48, 0.92, 0.9, 1.45, pal.rgb);
        ctx.restore();
      }
    }

    resize();
    return { st, resize, compute, draw };
  }

  /* ===================== HERO HUD & RETICLE ===================== */
  const hero = $("#hero");
  const topo = TopoLayer($("#topo"));
  const ctaTopo = TopoLayer($("#cta-topo"), { dim: 0.72, offX: 840, offY: 260, t0: 36 });
  const ret = $("#reticle");
  const retLbl = $("#ret-lbl");
  const hudElev = $("#hud-elev");
  const hudSlope = $("#hud-slope");
  const hudCoords = $("#hud-coords");
  const hudWarn = $("#hud-warn");
  const profile = $("#profile");
  const bars = $("#hud-bars");
  const wps = $$(".wp");

  let barEls = [];
  if (bars) {
    for (let i = 0; i < 24; i++) bars.appendChild(document.createElement("i"));
    barEls = [...bars.children];
  }

  let cursor = { x: 0, y: 0, in: false };

  function updateReadout() {
    if (!topo) return;
    const { W, H, t } = topo.st;
    const pal = getThemePalette();
    const x = cursor.in ? cursor.x : W * 0.64;
    const y = cursor.in ? cursor.y : H * 0.42;
    const v = heroField(x, y, t, W, H);
    const freq = Math.round(60 + v * 2340);
    const gx = heroField(x + 4, y, t, W, H) - heroField(x - 4, y, t, W, H);
    const gy = heroField(x, y + 4, t, W, H) - heroField(x, y - 4, t, W, H);
    const slope = Math.min(89.9, (Math.atan(Math.hypot(gx, gy) * 5200 / 4) * 180 / Math.PI) / 6);

    if (hudElev && hudElev.firstChild) hudElev.firstChild.nodeValue = pad(freq);
    if (hudSlope) hudSlope.textContent = slope.toFixed(1) + "°";
    if (hudCoords) hudCoords.textContent = `X ${pad(x, 3)} · Y ${pad(y, 3)}`;
    if (hudWarn) hudWarn.textContent = slope > 34 ? "Snapshot ready" : "Rollback armed";
    if (retLbl) retLbl.innerHTML = `SIG ${pad(freq)}HZ<br><span>X ${pad(x, 3)} · Y ${pad(y, 3)}</span>`;

    if (profile) {
      let d = "";
      const N = 44;
      for (let i = 0; i <= N; i++) {
        const px = (i / N) * W;
        const pv = heroField(px, y, t, W, H);
        d += (i ? "L" : "M") + (i / N * 264).toFixed(1) + " " + (44 - pv * 40).toFixed(1);
      }
      const cxp = (x / W) * 264;
      profile.innerHTML =
        `<path d="${d} L264 46 L0 46Z" fill="rgba(${pal.rgb},.09)"/>` +
        `<path d="${d}" fill="none" stroke="${pal.hex}" stroke-width="1" vector-effect="non-scaling-stroke"/>` +
        `<line x1="${cxp}" x2="${cxp}" y1="0" y2="46" stroke="${pal.amberHex}" stroke-dasharray="2 2" vector-effect="non-scaling-stroke"/>`;
    }

    barEls.forEach((b, i) => {
      const pv = heroField(x + (i - 12) * 14, y, t, W, H);
      b.style.height = (14 + pv * 86) + "%";
      b.style.background = i === 12 ? "var(--amber)" : "";
      b.style.opacity = i === 12 ? "1" : "";
    });
  }

  function placeWaypoints() {
    if (!topo) return;
    const { W, H } = topo.st;
    wps.forEach(w => {
      w.style.left = (+w.dataset.x * W) + "px";
      w.style.top = (+w.dataset.y * H) + "px";
    });
  }

  if (hero && topo) {
    hero.addEventListener("pointermove", e => {
      const r = hero.getBoundingClientRect();
      cursor = { x: e.clientX - r.left, y: e.clientY - r.top, in: true };
      topo.st.mx = cursor.x;
      topo.st.my = cursor.y;
      if (ret) ret.style.transform = `translate(${cursor.x}px, ${cursor.y}px)`;
      const railL = $("#rail-l");
      const railB = $("#rail-b");
      if (railL) railL.style.setProperty("--my", Math.max(0, Math.min(100, (cursor.y - 108) / Math.max(r.height - 216, 1) * 100)) + "%");
      if (railB) railB.style.setProperty("--mx", (cursor.x / Math.max(r.width, 1) * 100) + "%");
      if (RM) topo.draw();
      updateReadout();
    });

    hero.addEventListener("pointerleave", () => {
      topo.st.mx = -9999;
      cursor.in = false;
      if (RM) topo.draw();
    });
  }

  /* ===================== DISTRO TICKER ===================== */
  const ticker = $("#ticker");
  if (ticker) {
    const distros = [
      ["Arch Linux", "PACMAN / AUR · PRIMARY", 1],
      ["Fedora", "DNF / COPR", 0],
      ["NixOS", "FLAKE / MODULE", 0],
      ["Ubuntu", "APT", 0],
      ["Debian", "APT", 0],
      ["Gentoo", "EMERGE / USE", 0],
      ["openSUSE", "ZYPPER", 0],
      ["Void Linux", "XBPS-INSTALL", 0],
      ["Alpine", "APK", 0],
      ["Solus", "EOPKG", 0],
      ["Universal", "NIX PROFILE", 0],
    ];
    const row = distros.map(d => `<span class="${d[2] ? "primary" : ""}"><i></i>${d[0]} <b>${d[1]}</b></span>`).join("");
    ticker.innerHTML = row + row;
  }

  /* ===================== 3D STACK STRATA ===================== */
  const BANDS = [
    ["LYR 01", "Atomic rollback", "SNAPSHOT"],
    ["LYR 02", "NVIDIA Wayland", "ENV TUNING"],
    ["LYR 03", "Fastfetch", "SYS INFO"],
    ["LYR 04", "SwayNC", "NOTIFICATIONS"],
    ["LYR 05", "Kitty", "TERMINAL"],
    ["LYR 06", "Wofi", "LAUNCHER"],
    ["LYR 07", "Waybar", "STATUS BAR"],
    ["LYR 08", "Hyprland", "CONF / LUA"],
  ];

  const stack = $("#stack");
  const list = $("#layers-list");
  const strataSec = $("#strata");
  const sepVal = $("#sep-val");
  const sProg = $("#strata-prog");
  let listItems = [];
  let layerEls = [];

  if (list) {
    list.innerHTML = BANDS.slice().reverse().map((b, ri) => {
      const i = BANDS.length - 1 - ri;
      return `<li data-i="${i}" class="${i === 7 ? "top" : ""}"><span class="n">${b[0]}</span><span class="t">${b[1]}</span><span class="e">${b[2]}</span></li>`;
    }).join("");
    listItems = $$("li", list);
  }

  function islandField(N) {
    const f = new Float32Array(N * N);
    for (let j = 0; j < N; j++) {
      for (let i = 0; i < N; i++) {
        const u = i / N - 0.5, v = j / N - 0.5;
        const d = Math.hypot(u * 1.05, v);
        const n = fbm(i * 0.026 + 31, j * 0.026 + 7, 4);
        let h = (1 - d * 2.1) * 0.78 + n * 0.62;
        h += 0.24 * Math.exp(-((u - 0.08) ** 2 + (v + 0.06) ** 2) * 40);
        f[j * N + i] = h;
      }
    }
    return f;
  }

  function buildStrata() {
    if (!stack) return;
    stack.innerHTML = "";
    const pal = getThemePalette();
    const N = 180;
    const f = islandField(N);
    const th = [-0.05, 0.06, 0.16, 0.26, 0.36, 0.46, 0.56, 0.66];
    const topRgb = pal.amberRgb.split(",").map(Number);
    const baseRgb = pal.rgb.split(",").map(Number);

    layerEls = th.map((t, L) => {
      const el = document.createElement("div");
      el.className = "layer";
      const c = document.createElement("canvas");
      c.width = c.height = 400;
      const ctx = c.getContext("2d");

      const img = ctx.createImageData(N, N);
      const top = L === 7;
      const col = top ? topRgb : baseRgb;
      for (let j = 1; j < N - 1; j++) {
        for (let i = 1; i < N - 1; i++) {
          const k = j * N + i, v = f[k];
          if (v <= t) continue;
          const edge = f[k - 1] <= t || f[k + 1] <= t || f[k - N] <= t || f[k + N] <= t;
          const o = k * 4;
          img.data[o] = col[0];
          img.data[o + 1] = col[1];
          img.data[o + 2] = col[2];
          img.data[o + 3] = edge ? 245 : 18 + Math.min(38, (v - t) * 150);
        }
      }
      const tmp = document.createElement("canvas");
      tmp.width = tmp.height = N;
      tmp.getContext("2d").putImageData(img, 0, 0);
      ctx.imageSmoothingEnabled = true;
      ctx.drawImage(tmp, 0, 0, 400, 400);

      const sub = [t + 0.03, t + 0.06, t + 0.09];
      const paths = contours(f, N, N, 400 / N, sub);
      ctx.strokeStyle = top ? `rgba(${pal.amberRgb},.55)` : `rgba(${pal.rgb},.35)`;
      ctx.lineWidth = 0.8;
      paths.forEach(p => ctx.stroke(p));

      ctx.strokeStyle = top ? `rgba(${pal.amberRgb},.85)` : `rgba(${pal.rgb},.55)`;
      ctx.lineWidth = 2;
      [[0, 0, 1, 1], [400, 0, -1, 1], [0, 400, 1, -1], [400, 400, -1, -1]].forEach(([x, y, sx, sy]) => {
        ctx.beginPath();
        ctx.moveTo(x + sx * 20, y);
        ctx.lineTo(x, y);
        ctx.lineTo(x, y + sy * 20);
        ctx.stroke();
      });

      el.appendChild(c);
      const tag = document.createElement("div");
      tag.className = "tag-3d";
      tag.textContent = `${BANDS[L][0]} · ${BANDS[L][1].toUpperCase()}`;
      el.appendChild(tag);
      stack.appendChild(el);
      return el;
    });
    updateStrata();
  }

  function updateStrata() {
    if (!strataSec || !layerEls.length) return;
    const r = strataSec.getBoundingClientRect();
    const total = Math.max(r.height - innerHeight, 1);
    const p = Math.min(1, Math.max(0, -r.top / total));
    const e = p < 0.5 ? 4 * p * p * p : 1 - Math.pow(-2 * p + 2, 3) / 2;
    const gap = 6 + e * (innerWidth < 900 ? 30 : 52);
    const active = Math.min(7, Math.floor(p * 8.4));
    layerEls.forEach((el, i) => {
      el.style.transform = `translateZ(${i * gap}px)`;
      el.classList.toggle("on", i <= active);
      el.style.opacity = i <= active ? "1" : "0.34";
    });
    listItems.forEach(li => li.classList.toggle("on", +li.dataset.i <= active));
    if (sepVal && sepVal.firstChild) sepVal.firstChild.nodeValue = pad(e * 416, 3);
    if (sProg) sProg.style.width = (p * 100) + "%";
    if (stack) stack.style.transform = `rotateX(${58 - e * 4}deg) rotateZ(${-36 + e * 10}deg) translateZ(-110px)`;
  }

  /* ===================== ORBITAL DISTRO RADAR ===================== */
  const orb = $("#orb");
  let orbVisible = false;
  let orbTick = null;

  if (orb) {
    const svgNS = "http://www.w3.org/2000/svg";
    const mk = (tag, attrs, parent) => {
      const e = document.createElementNS(svgNS, tag);
      for (const k in attrs) e.setAttribute(k, attrs[k]);
      if (parent) parent.appendChild(e);
      return e;
    };

    const bodies = [
      { id: "ARCH", name: "Arch / AUR", r: 94, size: 9, color: "#00E3FF", speed: 0.30, a0: 0.5 },
      { id: "FEDORA", name: "Fedora / COPR", r: 148, size: 7.5, color: "#28F9EB", speed: 0.21, a0: 2.1 },
      { id: "NIXOS", name: "NixOS Flake", r: 206, size: 10, color: "#DDA322", speed: 0.14, a0: 3.9 },
      { id: "UBUNTU", name: "Ubuntu / Debian", r: 268, size: 6.5, color: "#4EFFE3", speed: 0.09, a0: 5.2 },
    ];
    let target = 0;

    const ring = mk("g", {}, orb);
    for (let i = 0; i < 120; i++) {
      const a = (i / 120) * Math.PI * 2;
      const L = i % 10 === 0 ? 12 : i % 5 === 0 ? 7 : 4;
      mk("line", {
        x1: Math.cos(a) * 308, y1: Math.sin(a) * 308,
        x2: Math.cos(a) * (308 - L), y2: Math.sin(a) * (308 - L),
        stroke: "var(--cyan)", "stroke-opacity": i % 10 === 0 ? ".65" : ".22"
      }, ring);
    }

    const rotRing = mk("g", {}, orb);
    mk("circle", { r: 294, fill: "none", stroke: "var(--cyan)", "stroke-opacity": ".22", "stroke-dasharray": "36 14 4 14" }, rotRing);
    mk("path", { d: "M-294 0H294M0 -294V294", stroke: "var(--cyan)", "stroke-opacity": ".09" }, orb);
    bodies.forEach(b => mk("circle", { r: b.r, fill: "none", stroke: "var(--cyan)", "stroke-opacity": ".2", "stroke-dasharray": "2 5" }, orb));

    const defs = mk("defs", {}, orb);
    const lg = mk("linearGradient", { id: "orbSw", x1: "0", y1: "0", x2: "1", y2: "0" }, defs);
    mk("stop", { offset: "0", "stop-color": "#00E3FF", "stop-opacity": "0" }, lg);
    mk("stop", { offset: "1", "stop-color": "#00E3FF", "stop-opacity": ".14" }, lg);
    const sweep = mk("path", { d: "M0 0 L294 0 A294 294 0 0 0 254.6 -147 Z", fill: "url(#orbSw)" }, orb);

    const core = mk("g", {}, orb);
    mk("circle", { r: 32, fill: "rgba(0,227,255,.06)", stroke: "var(--cyan)", "stroke-opacity": ".5" }, core);
    mk("circle", { r: 14, fill: "var(--cyan)", "fill-opacity": ".85" }, core);

    bodies.forEach(b => {
      b.g = mk("g", {}, orb);
      mk("circle", { r: b.size, fill: b.color }, b.g);
      mk("circle", { r: b.size + 5, fill: "none", stroke: b.color, "stroke-opacity": ".35" }, b.g);
      const t = mk("text", { x: b.size + 9, y: -b.size - 3, class: "orb-label" }, b.g);
      t.textContent = b.id;
    });

    const tgLine = mk("line", { stroke: "var(--amber)", "stroke-opacity": ".5", "stroke-dasharray": "3 4" }, orb);
    const tg = mk("g", {}, orb);
    const tgSpin = mk("g", {}, tg);
    mk("circle", { r: 24, fill: "none", stroke: "var(--amber)", "stroke-dasharray": "5 5" }, tgSpin);
    mk("path", { d: "M-32 0h7M25 0h7M0 -32v7M0 25v7", stroke: "var(--amber)" }, tg);
    const tgTxt = mk("text", { x: 34, y: 20, class: "orb-label", style: "fill:var(--amber)" }, tg);
    tgTxt.textContent = "LOCK · ARCH";

    // Sync target lock when user clicks a distro pill
    const sel = $("#distroSelector");
    if (sel) {
      sel.addEventListener("click", e => {
        const pill = e.target.closest(".distro-pill");
        if (!pill) return;
        const pills = $$(".distro-pill", sel);
        const idx = pills.indexOf(pill);
        if (idx >= 0) target = idx % bodies.length;
      });
    }

    new IntersectionObserver(es => es.forEach(e => { orbVisible = e.isIntersecting; })).observe(orb);

    let ot = 0;
    orbTick = function () {
      requestAnimationFrame(orbTick);
      if (!orbVisible && ot) return;
      ot += RM ? 0 : 0.015;
      rotRing.setAttribute("transform", `rotate(${ot * 6})`);
      sweep.setAttribute("transform", `rotate(${ot * 36})`);
      bodies.forEach(b => {
        const a = b.a0 + ot * b.speed;
        b.x = Math.cos(a) * b.r;
        b.y = Math.sin(a) * b.r;
        b.g.setAttribute("transform", `translate(${b.x.toFixed(2)},${b.y.toFixed(2)})`);
      });
      const b = bodies[target];
      tg.setAttribute("transform", `translate(${b.x.toFixed(2)},${b.y.toFixed(2)})`);
      tgSpin.setAttribute("transform", `rotate(${ot * 54})`);
      tgLine.setAttribute("x1", 0);
      tgLine.setAttribute("y1", 0);
      tgLine.setAttribute("x2", b.x.toFixed(2));
      tgLine.setAttribute("y2", b.y.toFixed(2));
      tgTxt.textContent = `LOCK · ${b.id}`;
    };
  }

  /* ===================== SCROLL REVEAL & COUNT-UPS ===================== */
  const io = new IntersectionObserver(es => es.forEach(e => {
    if (!e.isIntersecting) return;
    e.target.classList.add("in");
    $$("[data-count]", e.target).forEach(n => {
      if (n.dataset.done) return;
      n.dataset.done = "1";
      const to = parseFloat(n.dataset.count);
      const dec = +(n.dataset.dec || 0);
      const t0 = performance.now();
      const D = RM ? 1 : 1300;
      const step = now => {
        const k = Math.min(1, (now - t0) / D);
        const v = to * (1 - Math.pow(1 - k, 4));
        n.textContent = v.toFixed(dec);
        if (k < 1) requestAnimationFrame(step);
      };
      requestAnimationFrame(step);
    });
    io.unobserve(e.target);
  }), { threshold: 0.01, rootMargin: "0px 0px 0px 0px" });
  $$(".rv").forEach(n => io.observe(n));

  /* ===================== NAV, CLOCK & THEME SYNC ===================== */
  const navbar = $("#navbar");
  addEventListener("scroll", () => {
    if (navbar) navbar.classList.toggle("scrolled", scrollY > 28);
    updateStrata();
  }, { passive: true });

  const clock = $("#clock");
  const epoch = $("#epoch");
  function tickClock() {
    const d = new Date();
    if (clock) clock.textContent = "UTC " + d.toISOString().slice(11, 19);
    if (epoch) epoch.textContent = d.toISOString().slice(0, 10).replace(/-/g, ".");
  }
  tickClock();
  setInterval(tickClock, 1000);

  // Redraw canvases when user toggles dark/light theme
  new MutationObserver(() => {
    if (topo) topo.draw();
    if (ctaTopo) ctaTopo.draw();
    buildStrata();
    updateReadout();
  }).observe(document.documentElement, { attributes: true, attributeFilter: ["data-theme"] });

  /* ===================== ANIMATION LOOP & BOOT ===================== */
  let heroVisible = true;
  let ctaVisible = false;
  let frame = 0;
  let last = 0;

  if (hero) {
    new IntersectionObserver(es => es.forEach(e => { heroVisible = e.isIntersecting; })).observe(hero);
  }
  const aboutSec = $("#about");
  if (aboutSec) {
    new IntersectionObserver(es => es.forEach(e => { ctaVisible = e.isIntersecting; })).observe(aboutSec);
  }

  function loop(ts) {
    requestAnimationFrame(loop);
    if (ts - last < 33) return;
    last = ts;
    frame++;
    if (heroVisible && topo) {
      topo.st.t += 0.34;
      topo.compute();
      topo.draw();
      if (frame % 6 === 0) {
        placeWaypoints();
        updateReadout();
      }
    }
    if (ctaVisible && ctaTopo) {
      ctaTopo.st.t += 0.24;
      ctaTopo.compute();
      ctaTopo.draw();
    }
  }

  function initCanvases() {
    if (topo) { topo.resize(); topo.compute(); topo.draw(); }
    if (ctaTopo) { ctaTopo.resize(); ctaTopo.compute(); ctaTopo.draw(); }
    placeWaypoints();
    updateReadout();
  }

  let resizeTimer;
  addEventListener("resize", () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      initCanvases();
      buildStrata();
    }, 160);
  });

  const bootLines = [
    "INITIALISING COMPOSITOR DATUM…",
    "MAPPING 11 LINUX DISTRIBUTIONS",
    "VERIFYING 26 COMMIT-PINNED RICES",
    "HYPRLAND STUDIO READY",
  ];
  const bootEl = $("#boot");
  const bootBar = $("#boot-bar");
  const bootPct = $("#boot-pct");
  const bootLog = $("#boot-log");

  function boot() {
    initCanvases();
    buildStrata();
    const D = RM ? 10 : 900;
    const t0 = performance.now();
    const step = now => {
      const k = Math.min(1, (now - t0) / D);
      if (bootBar) bootBar.style.transform = `scaleX(${k})`;
      if (bootPct) bootPct.textContent = pad(k * 100, 3) + "%";
      if (bootLog) bootLog.textContent = bootLines[Math.min(3, Math.floor(k * 4))];
      if (k < 1) {
        requestAnimationFrame(step);
      } else {
        setTimeout(() => {
          if (bootEl) bootEl.classList.add("done");
          document.body.classList.add("ready");
        }, RM ? 0 : 140);
      }
    };
    requestAnimationFrame(step);
    if (!RM) requestAnimationFrame(loop);
    if (orbTick) requestAnimationFrame(orbTick);
  }

  (document.fonts && document.fonts.ready ? document.fonts.ready : Promise.resolve()).then(boot);
})();
