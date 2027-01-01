// Keep the same two diamonds in view. First follow the parameters of
// lights, then select the trait they implement on the very same map.
async function harbour(scene, art, card) {
  const { vertical, ctx: c, mapAt, ramp } = scene;
  const { night, label, emblem, separator, streak, glow, twinkle, star, mint, moon } = art;
  const name = 'harbour::lights', trait = 'harbour::Beacon';
  const id = ids.get(name);
  const { wave, member, badge, sigil } = await locateFunction(id);
  await openInside(wave.ring);
  const peers = [...signatureTypes.get(id).peers.keys()];
  const impls = types.get(trait).peers;
  if (peers.length !== 2 || impls.size !== 2 || !peers.every((p) => impls.has(p))) {
    throw Error('The two lights parameters must both implement Beacon');
  }
  const typesOnMap = peers.map((p) => rings.get(p));
  const beacon = rings.get(trait);
  const symbol = beacon.chart.querySelector('.inscription .sigil');

  function frame(disks) {
    const { left, top, right, bottom } = traceBounds([wave], [], disks);
    const scale = Math.min((vertical ? 622 : 693) / (right - left), 596 / (bottom - top));
    return [(left + right) / 2, (top + bottom) / 2, scale];
  }
  const pair = frame(typesOnMap);
  const group = frame([...typesOnMap, beacon]);
  const start = [...badge, pair[2] * 2.8];
  const centre = vertical ? [360, 788] : [880, 360];

  // Match each line of code to a brief glint on its own diamond.
  function pulse(t, i) {
    const when = (t < 29 ? 26.03 : 30.94) + 1.38 * i;
    return ramp(t, when - 0.54, when) * (1 - ramp(t, when, when + 0.72));
  }

  return (t) => {
    const selected = t < 29 ? member : trait;
    if (currentPin?.item !== selected) {
      pin(selected);
      if (selected === member) setSignaturePaths(peers);
    }
    const camera = blend(blend(start, pair, move(t, 24.78, 26.4)), group, move(t, 28, 30.47));
    const focus = selected === member
      ? ramp(t, 24.42, 24.94) * (1 - ramp(t, 28.57, 29))
      : ramp(t, 29.25, 29.95);
    const v = mapAt(...camera, ...centre, focus);
    // Accent the real dashed paths and dotted frames for small screens.
    if (focus) typesOnMap.forEach(({ mini }, i) => {
      const flash = pulse(t, i);
      let x, y;
      c.save();
      c.translate(v.cx, v.cy);
      c.scale(v.scale, v.scale);
      if (selected === member) {
        const { path, distance, fn, rim, radius } = signatureRoutes[i];
        const unit = Math.min(1 / v.scale, distance / 33);
        c.setLineDash([6 * unit, 5 * unit]);
        streak(path, mint, (3.35 + flash) / v.scale, focus);
        const k = radius / Math.hypot(fn.e - rim.e, fn.f - rim.f);
        x = rim.e + (fn.e - rim.e) * k;
        y = rim.f + (fn.f - rim.f) * k;
      } else {
        const { a, e, f } = world(mini);
        const unit = a + 0.03 / v.scale;
        c.translate(e, f);
        c.scale(unit, unit);
        c.setLineDash([0.1 / (unit * v.scale), 6 / (unit * v.scale)]);
        streak(pen(mini.frame), star, (3.1 + flash) / (unit * v.scale), focus);
        x = e;
        y = f - 100 * unit;
      }
      c.restore();
      if (flash) {
        const px = v.cx + x * v.scale, py = v.cy + y * v.scale;
        glow(px, py, 33, star, 0.64 * flash);
        twinkle(px, py, 15 * flash, star);
      }
    });
    night(t, v);
    card(t, 24, 29, () => {
      emblem(t, sigil, mint, -132, 38);
      label('Show signature', -33, 58, star);
      label('lights()', 28, 29, mint, { code: true });
      separator(74);
      label('tower: &Lighthouse', 120, 26, pulse(t, 0) ? star : moon, { code: true });
      label('buoy: &Buoy', 162, 26, pulse(t, 1) ? star : moon, { code: true });
    });
    card(t, 29, 34, () => {
      emblem(t, symbol, mint, -132, 38);
      label('Select a trait', -33, 60, star);
      label('Beacon', 28, 29, mint, { code: true });
      separator(74);
      peers.forEach((path, i) => {
        label(types.get(path).impls[0], 120 + 42 * i, 24, pulse(t, i) ? star : moon, { code: true });
      });
    });
  };
}
