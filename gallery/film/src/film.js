function makeFrames(film, motion, art) {
  const {
    vertical,
    canvas,
    ctx: c,
    glyph,
    sigils,
    wire,
    len,
    firstLen,
    lastLen,
    clamp,
    ramp,
    along,
    mapAt,
    pen,
  } = film;
  const { pose, distance, project } = motion;
  const {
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
    star,
    moon,
    pearl,
    blue,
    mint,
    tau,
  } = art;
  function title(t) {
    c.save();
    c.translate(cx, cy);
    if (vertical) c.scale(1.08, 1.08);
    const beat = (a, b, d, e, fn) => {
      const start = ramp(t, a, b),
        end = ramp(t, d, e),
        op = start * (1 - end);
      if (!op) return;
      c.save();
      c.globalAlpha = op;
      c.translate(0, 10 * (1 - start) - 9 * end);
      fn();
      c.restore();
    };
    function logo(finish) {
      emblem(t, glyph, star, -110, 42);
      label('Arcanum', 9, 105, star);
      label(finish ? 'Draw your own map' : 'Follow a Rust call', 93, 40, moon);
      separator(133);
      label(finish ? 'cargo arcanum -o map.html' : 'cargo-semver-checks', 170, 24, mint, {
        code: true,
      });
    }
    beat(-1, -0.5, 3.18, 3.64, () => logo(false));
    beat(3.56, 4, 8.02, 8.42, () => {
      emblem(t, sigils[0], mint, -108, 44);
      label('main()', 12, 91, mint);
      label('The caller', 95, 38, moon);
      separator(135);
      label('cargo-semver-checks', 173, 22, star, { code: true });
    });
    beat(8.34, 8.77, 14.27, 14.72, () => {
      label('Two calls in main()', -120, 51, moon);
      label('--list', -44, 27, mint, { code: true, x: -109 });
      label('--explain', -44, 27, mint, { code: true, x: 109 });
      const k = ramp(t, 8.91, 10.19);
      for (const dir of [-1, 1]) {
        c.save();
        c.scale(dir, 1);
        const part = new Path2D('M109 -13C109 36 0 17 0 73');
        point(109, -13, 3.9, mint);
        streak(part, mint, 1.1, 0.22);
        c.setLineDash([148 * k, 200]);
        streak(part, mint, 1.9);
        c.restore();
      }
      const done = ramp(t, 10.02, 10.51);
      if (done) {
        c.save();
        c.globalAlpha *= done;
        glow(0, 73, 57, star, 0.24);
        twinkle(0, 73, 13.6, pearl);
        label('One thread', 138, 62, star);
        c.restore();
      }
    });
    beat(14.63, 15.02, 18.73, 19.23, () => {
      emblem(t, sigils[1], blue, -110, 42);
      label('SemverQuery::', -4, 28, moon, { code: true });
      label('all_queries()', 62, 74, blue);
      separator(126, star);
      label('The callee', 171, 38, moon);
    });
    beat(19.12, 19.59, 25, 26, () => logo(true));
    c.restore();
  }
  function guide(t, v) {
    const alpha = ramp(t, 6.95, 7.12) * (1 - ramp(t, 15.53, 15.95));
    if (!alpha) return;
    c.save();
    c.globalAlpha = alpha;
    for (const { path, m } of wire) {
      c.save();
      const unit = v.scale * m.a;
      c.translate(v.cx + v.scale * m.e, v.cy + v.scale * m.f);
      c.scale(unit, unit);
      streak(pen(path), mint, 11 / unit, 0.065);
      streak(pen(path), mint, 5.5 / unit, 0.17);
      streak(pen(path), mint, 2.25 / unit, 0.9);
      c.restore();
    }
    const [start, finish] = [0, len].map((d) => project(v, along(d)));
    const w = project(v, along(len - 3 / v.scale));
    const rot = Math.atan2(finish[1] - w[1], finish[0] - w[0]);
    c.save();
    c.translate(...finish);
    c.rotate(rot);
    c.fillStyle = mint;
    c.fill(new Path2D('M4.5 0L-10.3 -5.2 -7 0 -10.3 5.2Z'));
    c.restore();
    point(...start, 3.9, mint);
    c.restore();
  }
  function comet(t, v) {
    if (t < 6.75 || t > 17.1) return;
    const d = distance(t);
    const screen = (D) => project(v, along(D));
    const [x, y] = screen(d);
    const op = ramp(t, 7.08, 7.44) * (1 - ramp(t, 15.15, 15.61));
    const flash = (xx, yy, when, r, col) => {
      const u = clamp((t - when) / 1.24);
      if (u === 0 || u === 1) return;
      const k = (1 - u) ** 2;
      c.save();
      c.globalAlpha *= k;
      arc(xx, yy, 6 + r * (1 - k), col, 1.25, 0.92);
      for (let j = 0; j < 10; j++) {
        const a = (j * tau) / 10 + u * 0.1,
          dist = (1 - k) * (r * 1.1 + r * 0.41 * (j % 2));
        twinkle(xx + dist * Math.cos(a), yy + dist * Math.sin(a), j % 2 ? 6 : 3.2, col);
      }
      c.restore();
    };
    flash(...project(v, film.ends[0].badge), 6.8, 78, mint);
    flash(...screen(0), 7.36, 53, star);
    flash(...screen(firstLen), 10.28, 48, mint);
    flash(...screen(lastLen), 11.14, 48, mint);
    flash(...screen(len), 14.98, 78, star);
    flash(...project(v, film.ends[1].badge), 15.47, 60, blue);
    if (!op) return;
    c.save();
    c.globalAlpha *= op;
    const path = new Path2D(),
      tail = Math.min(d, 98 / v.scale);
    for (let i = 0; i <= 56; i++) path.lineTo(...screen(d - tail * (1 - i / 56)));
    const [tx, ty] = screen(d - tail);
    const g = c.createLinearGradient(tx, ty, x, y);
    g.addColorStop(0, mint + '00');
    g.addColorStop(0.44, mint + '90');
    g.addColorStop(1, pearl);
    streak(path, g, 11, 0.12);
    streak(path, g, 5, 0.32);
    streak(path, g, 2.1, 0.92);
    for (let i = 0; i < 18; i++) {
      const k = (i / 18 + t * 0.86) % 1;
      const [u, q] = screen(d - tail * k);
      const a = 2.39996 * i,
        sep = k * (4 + (i % 8) * 2);
      point(
        u + Math.cos(a) * sep,
        q + Math.sin(a) * sep,
        0.7 + (i % 3) * 0.6,
        i % 2 ? star : mint,
        (1 - k) ** 2 * 0.85
      );
    }
    const r = 13 + 2 * Math.cos(tau * t * 2) + 8 * Math.exp(-((t - 15) ** 2) / 0.018);
    glow(x, y, 70, star, 0.2);
    glow(x, y, 31, star, 0.48);
    glow(x, y, 15, pearl, 0.65);
    twinkle(x, y, r * 0.74, star, 0.96, tau / 8);
    twinkle(x, y, r * 1.28, pearl);
    point(x, y, 3.2, '#ffffff');
    c.restore();
  }
  const shutter = motionBlur(film, pose);
  return (t, fmt = 'image/png', quality = 0.98, titles = title, clock = t) => {
    const v = mapAt(...pose(t));
    guide(t, v);
    shutter(t, v);
    night(clock, v);
    comet(t, v);
    titles(t);
    return fmt === 'none' ? '' : canvas.toDataURL(fmt, quality).split(',')[1];
  };
}
