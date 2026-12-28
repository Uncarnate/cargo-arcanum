async function stageFilm({ sigil, width, height }) {
  const W = width,
    H = height,
    vertical = H > W,
    size = Math.min(W, H),
    px = devicePixelRatio;
  const names = [
    'cargo_semver_checks_bin::main',
    'cargo_semver_checks::query::SemverQuery::all_queries',
  ];
  const pair = names.map((name) => ids.get(name));
  const line = linesByPair.get(pair.join(' '));
  if (!line || !line.firstElementChild.textContent.endsWith('× 2'))
    throw Error('Expected two sites');
  for (const disk of rings.values()) if (disk.children) await openInside(disk);
  // Use the map itself and reserve its paper margins for the film's titles.
  art.elements = [...art.children].filter(
    (el) => el.dataset.from || el.querySelector('[data-functions]')
  );
  const brand = new DOMParser().parseFromString(sigil, 'image/svg+xml').documentElement;
  const glyph = brand.querySelector('g.heading > g > g');
  const sigils = await Promise.all(
    pair.map(async (id) => spokeLabel(await functionWave(id)).querySelector('.sigil'))
  );
  if (!glyph) throw Error('Missing name sigil');
  const lib = rings.get('cargo_semver_checks'),
    bin = rings.get('cargo_semver_checks_bin');
  function readEdge(el) {
    const path = el.lastElementChild;
    const m = el.ring ? el.ring.map : world(path),
      n = path.getTotalLength();
    const pos = (t) => {
      const p = path.getPointAtLength(n * t);
      return [m.e + m.a * p.x, m.f + m.a * p.y];
    };
    return { path, m, length: n * m.a, pos };
  }
  const wire = [
    line.leads.find((g) => g.ring === bin),
    line,
    line.leads.find((g) => g.ring === lib),
  ].map(readEdge);
  const len = wire.reduce((a, s) => a + s.length, 0);
  const firstLen = wire[0].length,
    lastLen = firstLen + wire[1].length;
  const clamp = (t, min = 0, max = 1) => Math.min(max, Math.max(min, t)),
    mix = (a, b, t) => a + (b - a) * t;
  const soft = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
  const ease = (t) => clamp(t) ** 3 * (10 - 15 * clamp(t) + 6 * clamp(t) ** 2);
  const ramp = (t, a, b) => soft((t - a) / (b - a));
  function along(dist) {
    for (const seg of wire) {
      if (dist <= seg.length) return seg.pos(clamp(dist / seg.length));
      dist -= seg.length;
    }
    return wire.at(-1).pos(1);
  }
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(W * px);
  canvas.height = Math.round(H * px);
  const ctx = canvas.getContext('2d', { alpha: false, willReadFrequently: true });
  function mapAt(cx, cy, s, tx = W / 2, ty = H / 2, focus = 0) {
    // Camera and overlays use the exact same projection as the viewer.
    x = tx - W / 2 - cx * s;
    y = ty - H / 2 - cy * s;
    zoom = s / camera().fitScale;
    const v = camera();
    render(canvas, v, W, H, v.cx, v.cy);
    if (focus) {
      refreshHighlights();
      emphasize();
      ctx.save();
      ctx.resetTransform();
      ctx.globalAlpha = focus;
      ctx.drawImage(overlay, 0, 0, canvas.width, canvas.height);
      ctx.restore();
    }
    ctx.setTransform(px, 0, 0, px, 0, 0);
    ctx.globalAlpha = 1;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    return v;
  }
  pin(line);
  return {
    W,
    H,
    vertical,
    size,
    px,
    canvas,
    ctx,
    art,
    paintGroup,
    glyph,
    sigils,
    lib,
    bin,
    wire,
    len,
    firstLen,
    lastLen,
    clamp,
    mix,
    soft,
    ease,
    ramp,
    along,
    mapAt,
    place,
    pen,
    world,
    line,
    names,
  };
}
