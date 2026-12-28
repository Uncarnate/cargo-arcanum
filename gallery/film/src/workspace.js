// Fly into a real nested ring and use the viewer's own Show traces
// selection for the pullback. No coordinates depend on the Bevy layout.
async function workspace(scene, art, card) {
  const { vertical, ctx: c, glyph, mapAt, viewAt, ramp } = scene;
  const {
    arc,
    streak,
    twinkle,
    label,
    emblem,
    separator,
    night,
    star,
    moon,
    mint,
    lavender,
    blue,
  } = art;
  const path = 'bevy_ecs::world::World::new';
  const id = ids.get(path);
  if (id == null) throw Error('Could not find ' + path);
  const { member, sigil, closeup } = await locateFunction(id);
  const incoming = member.calls.filter((line) => line.ends[1] === id);
  const { waves, lines, disks } = await selectionParts(member.calls);
  const { left, top, right, bottom } = traceBounds(waves, lines, disks);
  const span = Math.max(right - left, bottom - top);
  const ecs = rings.get('bevy_ecs'),
    worldRing = rings.get('bevy_ecs::world');
  const wide = [(left + right) / 2, (top + bottom) / 2, (vertical ? 625 : 599) / span];
  const centre = [vertical ? 360 : 872, vertical ? 789 : 360];
  const cameraPath = [
    [1.1, 6.35, dialShot(ecs, vertical ? 335 : 328)],
    [6.21, 10.73, dialShot(worldRing, 310)],
    [11.25, 15.4, closeup(vertical ? 28 : 31, 0.76)],
    [16.17, 22.37, wide],
  ];
  function pose(t) {
    let view = dialShot(ecs, vertical ? 80 : 87);
    for (const [start, end, goal] of cameraPath) {
      if (t < start) break;
      view = t >= end ? goal : blend(view, goal, move(t, start, end));
    }
    const [x, y, s] = view;
    return [
      x,
      y,
      s * (1 + 0.042 * Math.sin(t * 0.92 - 1)),
      centre[0] + 10 * Math.sin(t * 0.65),
      centre[1] + 11 * Math.cos(0.81 * t),
      ramp(t, 14.37, 15.46),
    ];
  }

  // Discover visible levels ahead of time so a still rendered in isolation
  // has the same detail as a frame reached by playing the entire film.
  let needed;
  do {
    needed = new Set();
    for (let t = 0; t <= 24; t += 0.25) {
      const view = viewAt(...pose(t));
      reveal(view);
      for (const ring of view.layers) if (!ring.interior) needed.add(ring);
    }
    await Promise.all([...needed].map(openInside));
  } while (needed.size);
  pin(member);
  const shutter = motionBlur(scene, pose);

  function find(t) {
    label('Find a function', -100, 57, star);
    c.save();
    c.fillStyle = '#181825';
    c.strokeStyle = '#797893';
    c.lineWidth = 1.5;
    c.beginPath();
    c.roundRect(-198, -35, 396, 68, 13);
    c.fill();
    c.stroke();
    arc(-164, -4, 10, moon, 2);
    streak('M-157 3L-147 13', moon, 2.2);
    const typed = 'World::new'.slice(0, Math.floor(11 * ramp(t, 11.21, 12.89)));
    const start = -126;
    label(typed, -1, 28, mint, { code: true, x: start + typed.length * 8.4 });
    const cursor = start + typed.length * 16.8 + 2;
    if (t < 13.05 || Math.cos(t * 7) > 0) streak('M' + cursor + ' -16V14', mint, 1.8);
    label('/', -1, 26, moon, { code: true, x: 162 });
    c.globalAlpha *= ramp(t, 12.63, 13.18);
    label('bevy_ecs::world', 82, 23, moon, { code: true });
    label(signature(path), 128, 24, mint, { code: true });
    c.restore();
  }

  return (t) => {
    const v = mapAt(...pose(t));
    shutter(t, v);
    night(t, v);
    card(t, -1, 4.04, () => {
      emblem(t, glyph, star, -114, 43);
      label('Arcanum', 7, 105, star);
      label('Explore a Rust workspace', 92, 38, moon);
      separator(134);
      label('Bevy', 178, 32, mint);
    });
    card(t, 3.98, 10.68, () => {
      const u = ramp(t, 6.89, 8.05);
      for (let i = 0; i < 3; i++) {
        const r = 54 - 16 * i,
          col = [lavender, blue, star][i];
        const a = t * 0.62 + i * 2;
        arc(0, -103, r, col, 1.5, 0.74);
        twinkle(r * Math.cos(a), -103 + r * Math.sin(a), i === 2 ? 8 : 5, col);
      }
      label('Zoom inside', 23, 67, star);
      separator(83);
      label('bevy_ecs', 139, 28, lavender, { code: true, x: -59 * u });
      c.globalAlpha *= u;
      label('::world', 139, 28, moon, { code: true, x: 67 });
    });
    card(t, 10.63, 16.25, () => find(t));
    card(t, 16.17, 24, () => {
      emblem(t, sigil, star, -122, 38);
      label('Show traces', -16, 65, star);
      label('World::new', 50, 27, mint, { code: true });
      separator(94);
      label(incoming.length + ' callers', 144, 43, moon);
      label('with --tests', 191, 23, mint, { code: true });
    });
  };
}
