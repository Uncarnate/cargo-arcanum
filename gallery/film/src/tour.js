// Share cut times with the renderer so both sides meet on the same star.
async function tour(scene, art, { project, room, preview, cuts }) {
  const { W, H, vertical, canvas, ctx: c, ramp } = scene;
  const { cx, cy, star, pearl, twinkle, glow } = art;

  function card(time, start, end, paint) {
    const enter = ramp(time, start, start + 0.42);
    const leave = ramp(time, end - 0.42, end);
    if (!enter || leave === 1) return;
    c.save();
    c.translate(cx, cy + 11 * (1 - enter - leave));
    if (vertical) c.scale(1.11, 1.11);
    c.globalAlpha *= enter * (1 - leave);
    paint();
    c.restore();
  }

  let paint;
  if (project === 'bevy') {
    paint = await workspace(scene, art, card);
  } else if (project === 'beacons') {
    paint = await harbour(scene, art, card);
  } else if (project === 'orbits') {
    paint = await poster(scene, art, card, room);
  } else {
    const shot = await stageThread(scene);
    paint = preview ? teaser(shot, art) : thread(shot, art, card);
  }

  return (t) => {
    paint(t);
    const d = Math.min(...cuts.map((cut) => Math.abs(t - cut)));
    if (!preview && d < 0.4) {
      const u = 1 - ramp(d, 0, 0.4);
      const x = vertical ? 360 : 868,
        y = vertical ? 788 : 360;
      c.save();
      c.globalAlpha = u;
      c.fillStyle = '#1b1b2b';
      c.fillRect(0, 0, W, H);
      glow(x, y, 140, star, 0.17);
      glow(x, y, 58, star, 0.5);
      twinkle(x, y, 10 + 29 * u, pearl);
      c.restore();
    }
    return canvas.toDataURL('image/png').split(',')[1];
  };
}
