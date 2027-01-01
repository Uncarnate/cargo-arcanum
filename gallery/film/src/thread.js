// Follow the two call sites in main along their shared route to all_queries.
function thread(shot, art, card) {
  const { ctx: c, ends, sigils, wire, len, firstLen, lastLen, clamp, ramp, along, mapAt, pen } = shot;
  const { pose, distance, project } = cameraMoves(shot);
  const { night, glow, streak, arc, point, twinkle, emblem, label, separator } = art;
  const { star, moon, pearl, blue, mint, tau } = art;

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
    flash(...project(v, ends[0].badge), 6.8, 78, mint);
    flash(...screen(0), 7.36, 53, star);
    flash(...screen(firstLen), 10.28, 48, mint);
    flash(...screen(lastLen), 11.14, 48, mint);
    flash(...screen(len), 14.98, 78, star);
    flash(...project(v, ends[1].badge), 15.47, 60, blue);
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
  const shutter = motionBlur(shot, pose);
  return (time) => {
    // Cut in during the approach to main and out as the camera settles on all_queries.
    const t = 6.54 + (time - 16) * 1.414;
    const v = mapAt(...pose(t));
    guide(t, v);
    shutter(t, v);
    night(time, v);
    comet(t, v);
    card(time, 16, 24, () => {
      const progress = ramp(t, 7.45, 15);
      const end = progress > 0.5 ? 1 : 0;
      c.save();
      c.globalAlpha *= Math.min(1, 5 * Math.abs(progress - 0.5));
      emblem(time, sigils[end], end ? blue : mint, -124, 37);
      c.restore();
      label('Trace one call', -31, 62, star);
      label('cargo-semver-checks', 26, 24, moon, { code: true });
      separator(73);
      label('main()', 121, 24, mint, { code: true, x: -129 });
      label('all_queries()', 121, 24, blue, { code: true, x: 87 });
      streak('M-74 121H-22L-30 115M-22 121L-30 127', moon, 1.5, 0.75);
      twinkle(-74 + 52 * progress, 121, 7, pearl);
    });
  };
}
