function lettering(film) {
  const { W, H, vertical, ctx: c, paintGroup, ramp } = film;
  const pi = Math.PI,
    tau = 2 * pi;
  const ink = '#1e1e2e',
    base = '#141421',
    star = '#f9e2af',
    moon = '#e4e9ff',
    pearl = '#fff8dd',
    blue = '#89b4fa',
    mint = '#94e2d5',
    lavender = '#cba6f7',
    rose = '#f2cdcd';
  const cx = vertical ? 360 : 270,
    cy = vertical ? 264 : 353;
  const glow = (x, y, r, col, op = 1) => {
    const g = c.createRadialGradient(x, y, 0, x, y, r);
    g.addColorStop(0, col);
    g.addColorStop(0.29, col + '67');
    g.addColorStop(1, col + '00');
    c.save();
    c.globalAlpha *= op;
    c.fillStyle = g;
    c.fillRect(x - r, y - r, 2 * r, 2 * r);
    c.restore();
  };
  const streak = (d, color, width = 1, alpha = 1) => {
    c.save();
    c.globalAlpha *= alpha;
    c.strokeStyle = color;
    c.lineWidth = width;
    c.stroke(typeof d === 'string' ? new Path2D(d) : d);
    c.restore();
  };
  const arc = (x, y, r, color, width = 1, alpha = 1, start = 0, end = tau) => {
    c.save();
    c.globalAlpha *= alpha;
    c.strokeStyle = color;
    c.lineWidth = width;
    c.beginPath();
    c.arc(x, y, r, start, end);
    c.stroke();
    c.restore();
  };
  const point = (x, y, r, color, alpha = 1) => {
    c.save();
    c.globalAlpha *= alpha;
    c.fillStyle = color;
    c.beginPath();
    c.arc(x, y, r, 0, tau);
    c.fill();
    c.restore();
  };
  const spark = new Path2D(
    'M0 -1 C.12 -.31 .27 -.15 .8 0 C.27 .13 .12 .3 0 1 C-.12 .3 -.27 .13 -.8 0 C-.27 -.15 -.12 -.31 0 -1Z'
  );
  function twinkle(x, y, r, color, alpha = 1, rotate = 0) {
    c.save();
    c.translate(x, y);
    c.rotate(rotate);
    c.scale(r, r);
    c.globalAlpha *= alpha;
    c.fillStyle = color;
    c.fill(spark);
    c.restore();
  }
  let seed = 0x41524341;
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 4294967296;
  };
  const stars = Array.from({ length: 232 }, (_, i) => {
    const x = random() * W,
      y = random() * H,
      r = random(),
      phase = tau * random();
    return {
      x,
      y,
      r,
      phase,
      kind: i % 6,
      period: Math.floor(3 + random() * 6),
      colour: [star, moon, blue, lavender, mint][Math.floor(random() * 5)],
    };
  });
  function night(t, v) {
    const p = (t * tau) / 24;
    const a = vertical ? 0 : 1,
      b = vertical ? 1 : 0;
    const g = c.createLinearGradient(0, 0, a * 685, b * 619);
    g.addColorStop(0, '#171725');
    g.addColorStop(0.3, '#191927');
    g.addColorStop(0.54, '#1b1b2bf8');
    g.addColorStop(vertical ? 0.749 : 0.7, vertical ? '#1c1c2cf5' : '#1c1c2cc8');
    g.addColorStop(0.91, '#1e1e2e24');
    g.addColorStop(1, '#1e1e2e00');
    c.fillStyle = g;
    c.fillRect(0, 0, W, H);
    const vig = c.createRadialGradient(
      W * 0.55,
      H * 0.47,
      W * 0.13,
      W * 0.56,
      H * 0.45,
      Math.hypot(W, H) * 0.61
    );
    vig.addColorStop(0, '#0e0e1a00');
    vig.addColorStop(0.62, '#0e0e1a07');
    vig.addColorStop(1, '#0a0a167c');
    c.fillStyle = vig;
    c.fillRect(0, 0, W, H);
    for (const { x, y, r, phase, kind, period, colour } of stars) {
      const dx = (x - cx) / (vertical ? 258 : 244),
        dy = (y - cy) / (vertical ? 182 : 192);
      const avoid = ramp(Math.hypot(dx, dy), 0.91, 1.27);
      const chart = vertical ? ramp(y, 403, 530) : ramp(x, 446, 665);
      const op = avoid * (1 - 0.88 * chart) * ramp(Math.min(x, W - x, y, H - y), 4, 30);
      if (!op) continue;
      const wave = Math.sin(p * period + phase) * 0.5 + 0.5;
      const u = x + r * (6 * Math.cos(p * 2 + phase) + 2.8 * Math.log(v.scale));
      const q = y + r * (8 * Math.sin(p * 2 + phase) - 2.9 * Math.log(v.scale));
      if (!kind && r > 0.58) {
        const size = r * (3.8 + 4.3 * wave ** 3);
        if (!chart) glow(u, q, size * 4, colour, 0.11 * wave);
        twinkle(u, q, size, colour, op * (0.53 + 0.46 * wave));
      } else point(u, q, 0.5 + r * 1.03, colour, (0.31 + wave * 0.41) * op);
    }
  }
  function label(message, y, size, color, opts = {}) {
    c.save();
    c.translate(opts.x || 0, y);
    c.font = opts.code
      ? size + 'px "Liberation Mono", monospace'
      : 'italic ' + size + 'px Almendra, serif';
    c.textAlign = 'center';
    c.textBaseline = 'alphabetic';
    c.fillStyle = color;
    const m = c.measureText(message),
      k = Math.min(1, (opts.limit || 465) / m.width);
    c.scale(k, k);
    c.fillText(
      message,
      (m.actualBoundingBoxLeft - m.actualBoundingBoxRight) * 0.5,
      (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) * 0.5
    );
    c.restore();
  }
  function jewel(t, g, r, col) {
    const angle = (t * tau) / 24;
    c.save();
    c.scale(r / 50, r / 50);
    glow(0, 0, 84, col, 0.086);
    arc(0, 0, 48, col, 1.1, 0.8);
    arc(0, 0, 53, moon, 0.75, 0.55);
    arc(0, 0, 60, col, 0.8, 0.49);
    arc(0, 0, 53, col, 1.8, 0.87, angle - 0.77, angle + 0.6);
    arc(0, 0, 53, col, 1.8, 0.87, angle + pi - 0.77, angle + pi + 0.6);
    for (let i = 0; i < 24; i++) {
      const f = (i * pi) / 12;
      if (i % 6)
        point(
          56.5 * Math.cos(f),
          56.5 * Math.sin(f),
          i % 3 ? 0.75 : 1.15,
          col,
          i % 3 ? 0.63 : 0.88
        );
      else twinkle(56.5 * Math.cos(f), 56.5 * Math.sin(f), 5.5, star, 1, f + pi * 0.5);
    }
    const theta = angle * 2 + 0.9;
    for (let i = 0; i < 2; i++) {
      const x = 60 * Math.cos(theta + i * pi),
        y = 60 * Math.sin(theta + i * pi);
      point(x, y, 3.6, ink);
      point(x, y, 2.18, pearl);
      glow(x, y, 10, star, 0.42);
    }
    c.save();
    c.scale(3.7, 3.7);
    paintGroup(c, g, 3.7);
    c.restore();
    c.restore();
  }
  function separator(y, colour = star, w = 110) {
    c.save();
    c.translate(0, y);
    twinkle(0, 0, 6.9, colour);
    for (const s of [-1, 1]) {
      c.save();
      c.scale(s, 1);
      const gr = c.createLinearGradient(10, 0, w, 0);
      gr.addColorStop(0, colour + 'ed');
      gr.addColorStop(1, colour + '19');
      streak('M12 0L' + w + ' 0', gr, 1);
      point(w + 6, 0, 1.6, colour, 0.72);
      c.restore();
    }
    c.restore();
  }
  function emblem(t, icon, colour, y, r) {
    c.save();
    c.translate(0, y);
    jewel(t, icon, r, colour);
    const theta = (t * tau) / 12;
    // The two short arcs orbit the original, name-derived sigil.
    for (const k of [-1, 1]) {
      c.save();
      c.scale(k, k);
      c.rotate(-0.17 + 0.04 * Math.cos(theta));
      const a = Math.acos((r * 1.26) / 122);
      c.beginPath();
      c.ellipse(0, 0, 122, 12, 0, -a, a);
      c.strokeStyle = colour;
      c.lineWidth = 0.9;
      c.save();
      c.globalAlpha *= 0.59;
      c.stroke();
      c.restore();
      const pos = 0.82 * Math.sin(theta);
      point(122 * Math.cos(pos), 12 * Math.sin(pos), 2.55, star);
      twinkle(144, 0, 6.0 + 1.8 * Math.cos((tau * t) / 3), star);
      point(159, 0, 1.4, moon, 0.88);
      c.restore();
    }
    c.restore();
  }
  return {
    night,
    glow,
    streak,
    arc,
    point,
    twinkle,
    emblem,
    label,
    separator,
    cx,
    cy,
    ink,
    base,
    star,
    moon,
    pearl,
    blue,
    mint,
    lavender,
    rose,
    tau,
  };
}
