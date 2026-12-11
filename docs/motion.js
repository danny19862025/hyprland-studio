/* ==========================================================================
   Hyprland Studio — Motion Layer
   Decorative animation only: the page works the same without this file.
   Everything is skipped when the visitor prefers reduced motion.
   ========================================================================== */
(function () {
  "use strict";

  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finePointer = window.matchMedia("(hover: hover) and (pointer: fine)").matches;

  // --------------------------------------------------------------------------
  // 1. Starfield: drifting, twinkling stars that lean away from the pointer
  // --------------------------------------------------------------------------
  function initStarfield() {
    const host = document.querySelector(".ambient-bg");
    if (!host) return;
    const canvas = document.createElement("canvas");
    canvas.className = "starfield";
    host.prepend(canvas);
    const ctx = canvas.getContext("2d");

    const colors = ["#ffffff", "#33ccff", "#a78bfa", "#7fe0b4", "#ff7a66"];
    let stars = [];
    let w = 0;
    let h = 0;
    let dpr = 1;
    let px = 0;
    let py = 0;
    let tx = 0;
    let ty = 0;
    let shooting = null;

    function resize() {
      dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = window.innerWidth;
      h = window.innerHeight;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      const count = Math.round(Math.min(220, (w * h) / 7000));
      stars = Array.from({ length: count }, () => ({
        x: Math.random() * w,
        y: Math.random() * h,
        z: Math.random() * 0.9 + 0.1, // depth: closer stars move more
        r: Math.random() * 1.3 + 0.2,
        c: colors[Math.random() < 0.7 ? 0 : 1 + Math.floor(Math.random() * 4)],
        t: Math.random() * Math.PI * 2,
        s: Math.random() * 0.02 + 0.005,
      }));
    }

    window.addEventListener("resize", resize, { passive: true });
    window.addEventListener(
      "pointermove",
      (e) => {
        tx = (e.clientX / w - 0.5) * 2;
        ty = (e.clientY / h - 0.5) * 2;
      },
      { passive: true }
    );
    resize();

    let lastScroll = window.scrollY;
    let scrollVel = 0;

    function frame() {
      if (document.hidden) {
        requestAnimationFrame(frame);
        return;
      }
      px += (tx - px) * 0.04;
      py += (ty - py) * 0.04;
      const sy = window.scrollY;
      scrollVel += (sy - lastScroll - scrollVel) * 0.2;
      lastScroll = sy;

      ctx.clearRect(0, 0, w, h);
      for (const s of stars) {
        s.t += s.s;
        s.y -= s.z * 0.08 + scrollVel * s.z * 0.15;
        if (s.y < -4) s.y = h + 4;
        if (s.y > h + 4) s.y = -4;
        const x = s.x - px * 18 * s.z;
        const y = s.y - py * 18 * s.z;
        ctx.globalAlpha = (0.35 + Math.sin(s.t) * 0.35 + 0.3) * s.z;
        ctx.fillStyle = s.c;
        ctx.beginPath();
        ctx.arc(x, y, s.r * (0.6 + s.z), 0, Math.PI * 2);
        ctx.fill();
      }

      // Occasional shooting star
      if (!shooting && Math.random() < 0.004) {
        shooting = { x: Math.random() * w * 0.7, y: Math.random() * h * 0.4, life: 0 };
      }
      if (shooting) {
        shooting.life += 1;
        const len = 120;
        const x = shooting.x + shooting.life * 9;
        const y = shooting.y + shooting.life * 4;
        const grad = ctx.createLinearGradient(x, y, x - len, y - len * 0.45);
        grad.addColorStop(0, "rgba(255,255,255,0.9)");
        grad.addColorStop(1, "rgba(51,204,255,0)");
        ctx.globalAlpha = Math.max(0, 1 - shooting.life / 45);
        ctx.strokeStyle = grad;
        ctx.lineWidth = 1.6;
        ctx.beginPath();
        ctx.moveTo(x, y);
        ctx.lineTo(x - len, y - len * 0.45);
        ctx.stroke();
        if (shooting.life > 45) shooting = null;
      }
      ctx.globalAlpha = 1;
      requestAnimationFrame(frame);
    }
    requestAnimationFrame(frame);

    // Nebula orbs drift a little with the pointer too (parallax depth)
    const orbs = Array.from(document.querySelectorAll(".nebula-orb"));
    orbs.forEach((orb, i) => {
      const parent = document.createElement("div");
      parent.style.position = "absolute";
      parent.style.inset = "0";
      parent.style.transition = "transform 1.2s cubic-bezier(0.2, 0.8, 0.2, 1)";
      orb.replaceWith(parent);
      parent.appendChild(orb);
      parent.dataset.depth = String((i + 1) * 14);
    });
    window.addEventListener(
      "pointermove",
      () => {
        document.querySelectorAll(".ambient-bg > div[data-depth]").forEach((p) => {
          const d = Number(p.dataset.depth);
          p.style.transform = `translate3d(${-tx * d}px, ${-ty * d}px, 0)`;
        });
      },
      { passive: true }
    );
  }

  // --------------------------------------------------------------------------
  // 2. Cursor glow
  // --------------------------------------------------------------------------
  function initCursorGlow() {
    const glow = document.createElement("div");
    glow.className = "cursor-glow";
    glow.setAttribute("aria-hidden", "true");
    document.body.appendChild(glow);
    let x = 0;
    let y = 0;
    let gx = 0;
    let gy = 0;
    window.addEventListener(
      "pointermove",
      (e) => {
        x = e.clientX;
        y = e.clientY;
        glow.classList.add("active");
      },
      { passive: true }
    );
    document.addEventListener("pointerleave", () => glow.classList.remove("active"));
    (function loop() {
      gx += (x - gx) * 0.12;
      gy += (y - gy) * 0.12;
      glow.style.transform = `translate3d(${gx}px, ${gy}px, 0)`;
      requestAnimationFrame(loop);
    })();
  }

  // --------------------------------------------------------------------------
  // 3. Hero entrance: split the title into words that rise in one by one
  // --------------------------------------------------------------------------
  function initHeroEntrance() {
    const title = document.querySelector(".hero-title");
    if (title) {
      let i = 0;
      Array.from(title.childNodes).forEach((node) => {
        if (node.nodeType === Node.TEXT_NODE) {
          const frag = document.createDocumentFragment();
          node.textContent.split(/(\s+)/).forEach((part) => {
            if (!part) return;
            if (/^\s+$/.test(part)) {
              frag.appendChild(document.createTextNode(" "));
            } else {
              const span = document.createElement("span");
              span.className = "motion-word";
              span.style.setProperty("--i", i++);
              span.textContent = part;
              frag.appendChild(span);
            }
          });
          node.replaceWith(frag);
        } else if (node.nodeType === Node.ELEMENT_NODE && node.tagName !== "BR") {
          // Keep gradient spans whole so their background-clip text still works
          node.classList.add("motion-word");
          node.style.setProperty("--i", i++);
        }
      });
      title.setAttribute("aria-label", title.textContent.replace(/\s+/g, " ").trim());
    }

    const pieces = [".hero-emblem-row", ".hero-lead", ".hero-cta-row", ".hero-quick-cmd"];
    pieces.forEach((sel, idx) => {
      const el = document.querySelector(sel);
      if (!el) return;
      el.classList.add("motion-fade-up");
      el.style.setProperty("--d", `${idx === 0 ? 0 : 500 + idx * 140}ms`);
    });
  }

  // --------------------------------------------------------------------------
  // 4. Typewriter on the hero install command (copy always gets the full text)
  // --------------------------------------------------------------------------
  function initTypewriter() {
    const el = document.getElementById("heroInstallCmd");
    if (!el) return;
    const full = el.textContent;
    let n = 0;
    let done = false;
    el.textContent = "";
    el.classList.add("typing-caret");

    function finish() {
      if (done) return;
      done = true;
      el.textContent = full;
      setTimeout(() => el.classList.remove("typing-caret"), 2400);
    }
    // Runs before app.js's own copy handler, so a quick click still copies it all
    document.addEventListener(
      "click",
      (e) => {
        if (e.target.closest('[data-copy-target="heroInstallCmd"]')) finish();
      },
      true
    );

    setTimeout(function tick() {
      if (done) return;
      n += 2;
      el.textContent = full.slice(0, n);
      if (n >= full.length) finish();
      else setTimeout(tick, 18 + Math.random() * 26);
    }, 1300);
  }

  // --------------------------------------------------------------------------
  // 5. Count-up numbers in the stats strip
  // --------------------------------------------------------------------------
  function initCounters() {
    const vals = Array.from(document.querySelectorAll(".stat-val"));
    if (!vals.length || !("IntersectionObserver" in window)) return;
    const io = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (!entry.isIntersecting) return;
          io.unobserve(entry.target);
          const el = entry.target;
          const m = el.textContent.trim().match(/^(\d+)(.*)$/);
          if (!m) return;
          const target = Number(m[1]);
          const suffix = m[2];
          const start = performance.now();
          const dur = 1400;
          (function step(now) {
            const p = Math.min(1, (now - start) / dur);
            const eased = 1 - Math.pow(1 - p, 4);
            el.textContent = Math.round(target * eased) + suffix;
            if (p < 1) requestAnimationFrame(step);
            else el.classList.add("counted");
          })(start);
        });
      },
      { threshold: 0.6 }
    );
    vals.forEach((v) => io.observe(v));
  }

  // --------------------------------------------------------------------------
  // 6. Staggered reveal for cards inside grids (incl. the dynamic rice grid)
  // --------------------------------------------------------------------------
  let staggerIO = null;
  function staggerChildren(container) {
    if (!container || !staggerIO) return;
    const vh = window.innerHeight;
    Array.from(container.children).forEach((child, i) => {
      if (child.classList.contains("stagger-child")) return;
      child.style.setProperty("--si", i % 8);
      child.classList.add("stagger-child");
      // Once it has arrived, drop the stagger classes so hover/tilt stays snappy
      child.addEventListener("transitionend", function done(e) {
        if (e.target !== child || !child.classList.contains("in")) return;
        child.removeEventListener("transitionend", done);
        child.classList.remove("stagger-child", "in");
        child.style.removeProperty("--si");
      });
      if (child.getBoundingClientRect().top < vh) {
        requestAnimationFrame(() => child.classList.add("in"));
      } else {
        staggerIO.observe(child);
      }
    });
  }

  function initStagger() {
    if (!("IntersectionObserver" in window)) return;
    staggerIO = new IntersectionObserver(
      (entries) => {
        entries.forEach((entry) => {
          if (entry.isIntersecting) {
            entry.target.classList.add("in");
            staggerIO.unobserve(entry.target);
          }
        });
      },
      { threshold: 0.08 }
    );
    [".stats-strip", ".steps-grid", ".safety-grid", "#riceGrid"].forEach((sel) =>
      staggerChildren(document.querySelector(sel))
    );

    // Rice cards are re-rendered when searching/filtering: animate new ones in
    const grid = document.getElementById("riceGrid");
    if (grid) {
      new MutationObserver(() => {
        staggerChildren(grid);
        bindTilt(grid.querySelectorAll(".rice-card"));
      }).observe(grid, { childList: true });
    }
  }

  // --------------------------------------------------------------------------
  // 7. 3D tilt + pointer spotlight on cards
  // --------------------------------------------------------------------------
  function bindTilt(nodes) {
    nodes.forEach((card) => {
      if (card.dataset.tiltBound) return;
      card.dataset.tiltBound = "1";
      card.classList.add("tilt", "spotlight");
      const max = card.classList.contains("rice-card") ? 7 : 4;
      card.addEventListener("pointermove", (e) => {
        const r = card.getBoundingClientRect();
        const x = (e.clientX - r.left) / r.width;
        const y = (e.clientY - r.top) / r.height;
        card.style.setProperty("--mx", `${x * 100}%`);
        card.style.setProperty("--my", `${y * 100}%`);
        card.classList.add("tilting");
        card.style.transform = `perspective(900px) rotateX(${(0.5 - y) * max}deg) rotateY(${(x - 0.5) * max}deg) translateY(-4px)`;
      });
      card.addEventListener("pointerleave", () => {
        card.classList.remove("tilting");
        card.style.transform = "";
      });
    });
  }

  function initTilt() {
    bindTilt(document.querySelectorAll(".rice-card, .step-card, .safety-card, .stat-item"));
    // Large panels get the spotlight + a slowly orbiting border instead of tilt
    document
      .querySelectorAll(".showcase-shell, .instant-studio, .distro-explorer, .install-card, .about-card")
      .forEach((panel) => {
        panel.classList.add("spotlight", "glow-border");
        panel.addEventListener("pointermove", (e) => {
          const r = panel.getBoundingClientRect();
          panel.style.setProperty("--mx", `${e.clientX - r.left}px`);
          panel.style.setProperty("--my", `${e.clientY - r.top}px`);
        });
      });
  }

  // --------------------------------------------------------------------------
  // 8. Magnetic hero buttons + click ripples
  // --------------------------------------------------------------------------
  function initButtons() {
    if (finePointer) {
      document.querySelectorAll(".hero-cta-row .btn").forEach((btn) => {
        btn.classList.add("magnetic");
        btn.addEventListener("pointermove", (e) => {
          const r = btn.getBoundingClientRect();
          const dx = e.clientX - (r.left + r.width / 2);
          const dy = e.clientY - (r.top + r.height / 2);
          btn.style.transform = `translate(${dx * 0.18}px, ${dy * 0.3}px)`;
        });
        btn.addEventListener("pointerleave", () => {
          btn.style.transform = "";
        });
      });
    }

    document.addEventListener("pointerdown", (e) => {
      const btn = e.target.closest(".btn, .chip, .distro-pill, .showcase-tab, .instant-item");
      if (!btn) return;
      const r = btn.getBoundingClientRect();
      const size = Math.max(r.width, r.height) * 2;
      const ripple = document.createElement("span");
      ripple.className = "ripple";
      ripple.style.width = ripple.style.height = `${size}px`;
      ripple.style.left = `${e.clientX - r.left - size / 2}px`;
      ripple.style.top = `${e.clientY - r.top - size / 2}px`;
      if (getComputedStyle(btn).position === "static") btn.style.position = "relative";
      btn.style.overflow = "hidden";
      btn.appendChild(ripple);
      ripple.addEventListener("animationend", () => ripple.remove());
    });
  }

  // --------------------------------------------------------------------------
  // Bootstrap (after app.js has rendered its dynamic content)
  // --------------------------------------------------------------------------
  document.addEventListener("DOMContentLoaded", () => {
    if (reduceMotion) return;
    initStarfield();
    initHeroEntrance();
    initTypewriter();
    initCounters();
    initStagger();
    initTilt();
    initButtons();
    if (finePointer) initCursorGlow();
  });
})();
