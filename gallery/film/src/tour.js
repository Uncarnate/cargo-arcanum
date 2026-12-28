// One clock runs through all three projects. The short film and the
// middle eight seconds of the tour follow the same call.
async function tour(scene, art, { project, room }) {
  const { W, H, vertical, canvas, ctx: c, ramp } = scene;
  const { cx, cy, star, pearl, mint, moon, blue, twinkle, glow, label, separator, emblem } = art;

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

  async function thread() {
    const shot = await stageThread(scene);
    const follow = makeFrames(shot, cameraMoves(shot), art);
    return (t) => {
      const local = 6.54 + (t - 24) * 1.414;
      follow(
        local,
        'none',
        1,
        () => {
          card(t, 24, 32, () => {
            const progress = ramp(local, 7.45, 15);
            const end = progress > 0.5 ? 1 : 0;
            c.save();
            c.globalAlpha *= Math.min(1, 5 * Math.abs(progress - 0.5));
            emblem(t, shot.sigils[end], end ? blue : mint, -124, 37);
            c.restore();
            label('Trace one call', -31, 62, star);
            label('cargo-semver-checks', 26, 24, moon, { code: true });
            separator(73);
            label('main()', 121, 24, mint, { code: true, x: -129 });
            label('all_queries()', 121, 24, blue, { code: true, x: 87 });
            art.streak('M-74 121H-22L-30 115M-22 121L-30 127', moon, 1.5, 0.75);
            twinkle(-74 + 52 * progress, 121, 7, pearl);
          });
        },
        t
      );
    };
  }

  const paint =
    project === 'bevy'
      ? await workspace(scene, art, card)
      : project === 'orbits'
        ? await poster(scene, art, card, room)
        : await thread();

  return (t) => {
    paint(t);
    // Both sides of each cut meet on the same four-pointed star.
    const d = Math.abs(t - (t < 28 ? 24 : 32));
    if (d < 0.4) {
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
