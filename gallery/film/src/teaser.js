function makeFrames(film, motion, art) {
  const { canvas, ctx: c, paintGroup, glyph, sigils, wire, len, ramp, along, mapAt, pen } = film;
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
  } = art;
  const framed = [61, 57, 1.045, 786, 360, 0.16];
  const v = mapAt(...framed);
  const x = 287;
  const screen = (D) => project(v, along(D));
  const start = screen(0),
    stop = screen(len);
  for (const { path, m } of wire) {
    c.save();
    const unit = v.scale * m.a;
    c.translate(v.cx + v.scale * m.e, v.cy + v.scale * m.f);
    c.scale(unit, unit);
    streak(pen(path), '#131320', 9 / unit, 0.87);
    streak(pen(path), mint, 6.5 / unit, 0.18);
    streak(pen(path), mint, 3 / unit);
    c.restore();
  }
  const w = screen(len - 3 / v.scale);
  const rot = Math.atan2(stop[1] - w[1], stop[0] - w[0]);
  c.save();
  c.translate(...stop);
  c.rotate(rot);
  c.fillStyle = mint;
  c.fill(new Path2D('M4 0L-12.3 -6.4 -8.5 0 -12.3 6.4Z'));
  c.restore();
  point(...start, 5, mint);
  night(0, v);
  c.save();
  c.translate(x, 355);
  c.scale(1.11, 1.11);
  emblem(0, glyph, star, -110, 42);
  label('Arcanum', 9, 105, star);
  label('Follow a Rust call', 93, 40, moon);
  separator(133);
  label('cargo-semver-checks', 170, 23, mint, { code: true });
  c.restore();
  const mark = (a, b, g, col) => {
    c.save();
    c.translate(a, b);
    point(0, 0, 25, ink);
    arc(0, 0, 24, col, 1.5);
    c.scale(1.85, 1.85);
    paintGroup(c, g, 1.85);
    c.restore();
  };
  const S = stop[0],
    T = stop[1],
    X = start[0],
    Y = start[1];
  const guide = (src, dx, dy, name, col, g) => {
    const [x, y] = src,
      ax = x + dx,
      ay = y + dy;
    streak('M' + (x + 11) + ' ' + y + ' L' + (ax - 29) + ' ' + ay, col, 1.2, 0.8);
    mark(ax, ay, g, col);
    label(name, ay, 40, col, { x: ax + (name === 'main()' ? 93 : 140) });
  };
  guide(stop, 1002 - stop[0], -78, 'all_queries()', blue, sigils[1]);
  guide(start, 1002 - start[0], -57, 'main()', mint, sigils[0]);
  const image = document.createElement('canvas');
  image.width = canvas.width;
  image.height = canvas.height;
  image.getContext('2d').drawImage(canvas, 0, 0);
  return (t, fmt = 'image/png', quality = 0.98) => {
    c.save();
    c.resetTransform();
    c.drawImage(image, 0, 0);
    c.restore();
    const loop = ((t % 8) + 8) % 8;
    const d = loop < 0.65 ? 0 : loop > 7.35 ? len : (len * (loop - 0.65)) / 6.7;
    const opacity = ramp(loop, 0.18, 0.68) * (1 - ramp(loop, 7.34, 7.83));
    const [u, q] = screen(d);
    if (opacity) {
      c.save();
      c.globalAlpha = opacity;
      for (let i = 0; i < 15; i++) {
        const f = i / 15,
          step = d - f * 48;
        if (step < 0) break;
        point(...screen(step), 2.2 * (1 - f) + 0.3, pearl, 1 - f);
      }
      const r = 18 + Math.cos(tau * loop * 1.5) * 1.7;
      glow(u, q, 55, star, 0.27);
      glow(u, q, 26, star, 0.46);
      glow(u, q, 15, star, 0.71);
      twinkle(u, q, r * 0.77, star, 0.9, tau / 8);
      twinkle(u, q, r * 1.25, pearl);
      point(u, q, 3.3, '#ffffff');
      c.restore();
    }
    return canvas.toDataURL(fmt, quality).split(',')[1];
  };
}
