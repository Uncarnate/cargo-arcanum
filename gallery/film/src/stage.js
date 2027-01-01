function stageFilm({ sigil, width, height }) {
  const W = width,
    H = height,
    vertical = H > W,
    px = devicePixelRatio;
  // Draw the plot itself, keeping the margin free for the film's lettering.
  art.elements = [art.querySelector('.plot')];
  const brand = new DOMParser().parseFromString(sigil, 'image/svg+xml').documentElement;
  const glyph = brand.querySelector('g.heading > g > g');
  if (!glyph) throw Error('Missing name sigil');
  const clamp = (t, min = 0, max = 1) => Math.min(max, Math.max(min, t)),
    mix = (a, b, t) => a + (b - a) * t;
  const soft = (t) => clamp(t) ** 2 * (3 - 2 * clamp(t));
  const ramp = (t, a, b) => soft((t - a) / (b - a));
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(W * px);
  canvas.height = Math.round(H * px);
  const ctx = canvas.getContext('2d', { alpha: false, willReadFrequently: true });
  ctx.lineCap = ctx.lineJoin = 'round';
  function viewAt(cx, cy, s, tx = W / 2, ty = H / 2) {
    // Camera and overlays use the exact same projection as the viewer.
    x = tx - W / 2 - cx * s;
    y = ty - H / 2 - cy * s;
    zoom = s / camera().fitScale;
    // The shots preload all of their levels. Never queue work or repaint
    // the viewer asynchronously between two frames of a camera move.
    return { ...camera(), layers: new Set() };
  }
  function mapAt(cx, cy, s, tx, ty, focus = 0) {
    const v = viewAt(cx, cy, s, tx, ty);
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
  return {
    W,
    H,
    vertical,
    px,
    canvas,
    ctx,
    paintGroup,
    glyph,
    clamp,
    mix,
    ramp,
    viewAt,
    mapAt,
    pen,
  };
}

// Locate the actual dial and badge after every layout change.
function dialShot(ring, radius) {
  const { e, f, a } = ring.position;
  return [e, f, radius / (ring.radius * a)];
}

async function locateFunction(id) {
  const wave = await functionWave(id);
  const m = world(wave);
  const sigil = spokeLabel(wave).querySelector('.sigil');
  const centre = m.multiply(transform(sigil.parentElement));
  const mid = m.transformPoint(midpoint(wave));
  return {
    wave,
    sigil,
    member: wave.parentElement.querySelector('.region'),
    badge: [centre.e, centre.f],
    closeup: (size, k = 0.9) => [
      centre.e + k * (mid.x - centre.e),
      centre.f + k * (mid.y - centre.f),
      size / (wave.em * m.a),
    ],
  };
}

async function stageThread(scene) {
  const { clamp } = scene;
  const names = [
    'cargo_semver_checks_bin::main',
    'cargo_semver_checks::query::SemverQuery::all_queries',
  ];
  const pair = names.map((name) => ids.get(name));
  const line = linesByPair.get(pair.join(' '));
  if (!line || !line.firstElementChild.textContent.endsWith('× 2'))
    throw Error('Expected two sites');
  for (const disk of rings.values()) if (disk.children) await openInside(disk);
  const ends = await Promise.all(pair.map(locateFunction));
  const sigils = ends.map((end) => end.sigil);
  const lib = rings.get('cargo_semver_checks'),
    bin = rings.get('cargo_semver_checks_bin');
  function segment(path, m, reverse = false) {
    const n = path.getTotalLength();
    const pos = (t) => {
      const p = path.getPointAtLength(n * (reverse ? 1 - t : t));
      return [m.e + m.a * p.x, m.f + m.a * p.y];
    };
    return { path, m, length: n * m.a, pos };
  }
  // A free function's lead already touches its badge. Only a method
  // needs the additional guide from the type's rim to its name.
  function terminal(index) {
    const { wave, member } = ends[index];
    if (wave.ring.free?.includes(member)) return [];
    const port = ports.get((index ? 'in ' : 'out ') + pair[index]);
    if (!port?.guide) throw Error(`Missing rim guide for ${names[index]}`);
    const stem = port.firstElementChild;
    const rim = stem.getPointAtLength(stem.getTotalLength());
    const guide = port.guide.firstElementChild;
    const path = guide.cloneNode(false);
    path.setAttribute('d', `M${rim.x} ${rim.y}L${guide.getAttribute('d').slice(1)}`);
    return [segment(path, world(guide), index === 0)];
  }
  // A thread has one piece per level. Layers can load in any order.
  const pieces = (name) =>
    (line.leads || [])
      .filter((lead) => name.startsWith(lead.ring.label + '::'))
      .sort((a, b) => a.ring.label.length - b.ring.label.length)
      .map((lead) => segment(lead.lastElementChild, lead.ring.map));
  const wire = [
    ...terminal(0),
    ...pieces(names[0]).reverse(),
    segment(line.lastElementChild, world(line.lastElementChild)),
    ...pieces(names[1]),
    ...terminal(1),
  ];
  const len = wire.reduce((a, s) => a + s.length, 0);
  function along(dist) {
    for (const seg of wire) {
      if (dist <= seg.length) return seg.pos(clamp(dist / seg.length));
      dist -= seg.length;
    }
    return wire.at(-1).pos(1);
  }
  // Locate both flashes on the actual path, even without a break at the rim.
  function crossing(ring, inside, outside) {
    const { a, e, f } = ring.position;
    while (Math.abs(outside - inside) > 0.001) {
      const mid = (inside + outside) / 2;
      const [x, y] = along(mid);
      if (Math.hypot(x - e, y - f) < ring.radius * a) inside = mid;
      else outside = mid;
    }
    return inside;
  }
  const firstLen = crossing(bin, 0, len),
    lastLen = crossing(lib, len, 0);
  pin(line);
  return { ...scene, ends, sigils, lib, bin, wire, len, firstLen, lastLen, along };
}
