// Print the very circle we just explored. The real proof supplies the ink,
// including its embedded lettering, without a screenshot or a mock drawing.
async function printOrrery(theme) {
  const svg = await compose('selection', Math.SQRT1_2, theme, false, () => false);
  setSheetShape(svg, Math.SQRT1_2);
  if (theme === 'mocha') setBackground(svg, true);
  if (!svg.querySelector('.poster')) throw Error('Missing poster frame');
  const xml = new XMLSerializer().serializeToString(inPalette(svg, theme));
  // render.py saves this same sheet beside the still for the README.
  if (theme === 'ink') window.inkProof = xml;
  const image = new Image();
  image.src = URL.createObjectURL(new Blob([xml], { type: 'image/svg+xml' }));
  await image.decode();
  return image;
}

async function poster(scene, art, card, room) {
  const { W, H, vertical, glyph, ctx: c, mix, ramp, mapAt } = scene;
  const {
    night,
    label,
    emblem,
    separator,
    arc,
    star,
    moon,
    pearl,
    mint,
    lavender,
    point,
    twinkle,
    glow,
    streak,
  } = art;
  const name = 'orrery::Orbit::velocity';
  const { wave, sigil } = await locateFunction(ids.get(name));
  const ring = wave.ring,
    m = ring.position;
  const middle = midpoint(wave);
  const angle = Math.atan2(middle.y, middle.x);
  const half = Math.PI / ring.waves.length;
  const detail = [
    m.e + m.a * 354 * Math.cos(angle - half * 0.63),
    m.f + m.a * 354 * Math.sin(angle - half * 0.63),
    (vertical ? 770 : 908) / (m.a * ring.radius),
  ];
  pin(ring.label);
  const colour = await printOrrery('mocha');
  const ink = await printOrrery('ink');
  const wall = new Image();
  wall.src = 'data:image/webp;base64,' + room;
  await wall.decode();
  const sig = signature(name);
  const parts = /^(pub fn \w+\()(.+)(\) -> .+)$/.exec(sig);
  if (!parts) throw Error('Check the new velocity signature');

  // The live rim and the ink rim have the same centre and magnification.
  // Pull back optically from the print until the whole frame comes into view.
  const start = 322 / (0.42 * 0.45),
    end = vertical ? 765 : 754;
  function lens(t) {
    const show = move(t, 36.1, 38.6);
    const k = move(t, 40.1, 43.4);
    const sheet = mix(start, vertical ? 1100 : 1024, show);
    const scale = mix(sheet, end, k) * (1 - 0.02 * ramp(t, 42, 48));
    const x = vertical ? 360 : mix(870, 826, k);
    const y = vertical ? mix(788 + 46 * show, 810, k) : mix(360, 312, k);
    return [x, y, scale];
  }
  function pose(t) {
    const [x, y, scale] = lens(t);
    const inspect = move(t, 32.22, 34.7) * (1 - move(t, 36.1, 38.62));
    const view = blend(dialShot(ring, scale * 0.42 * 0.45), detail, inspect);
    return [...view, x, y];
  }
  const shutter = motionBlur(scene, pose);

  function ticks(t, v) {
    const q = ramp(t, 32.85, 33.92) * (1 - ramp(t, 36.3, 37.32));
    if (!q) return;
    const x = v.cx + v.scale * m.e,
      y = v.cy + v.scale * m.f,
      r = v.scale * m.a * 459;
    const d = half * 0.97,
      a = angle - d + 2 * d * ramp(t, 33.32, 36.02);
    c.save();
    c.globalAlpha *= q;
    arc(x, y, r, star, 18, 0.115, angle - d, a);
    const u = x + r * Math.cos(a),
      w = y + r * Math.sin(a);
    glow(u, w, 56, star, 0.37);
    glow(u, w, 21, pearl, 0.55);
    twinkle(u, w, 12, pearl);
    c.restore();
  }
  // Both poster proofs use the same page edges. Change the entire sheet
  // on a beat, so even a paused frame shows one complete palette.
  const inkBeat = 39 + 2 / 3;
  function hang(t, v) {
    // Pixels per metre, matching the A2 frame in room.py.
    const [x, y, scale] = lens(t);
    const w = 0.42 * scale,
      h = 0.594 * scale;
    const roomLight = ramp(t, 40.34, 41.68);
    c.save();
    c.imageSmoothingQuality = 'high';
    if (roomLight) {
      c.globalAlpha = roomLight;
      const width = 2.2 * scale;
      c.drawImage(wall, x - 0.65 * width, y - 0.5 * width, width, 0.8 * width);
    }
    // Keep the stars and the title gradient behind both versions of the page.
    c.globalAlpha = 1 - 0.65 * ramp(t, 40.34, 41.85);
    night(t, v);
    c.translate(x, y);
    c.globalAlpha = ramp(t, 38.61, 39.02);
    const printed = t >= inkBeat;
    if (t >= 39.02) {
      c.save();
      const shadow = 0.76 * ramp(t, 39.02, 39.29) * (1 - roomLight);
      if (shadow) {
        c.shadowColor = 'rgba(4,4,13,' + shadow + ')';
        c.shadowBlur = 33 * scene.px;
        c.shadowOffsetY = 8 * scene.px;
      }
      c.fillStyle = printed ? '#f3f0e9' : '#1e1e2e';
      c.fillRect(-w / 2, -h / 2, w, h);
      c.restore();
    }
    c.drawImage(printed ? ink : colour, -w / 2, -h / 2, w, h);
    const glint = Math.max(0, 1 - Math.abs(t - inkBeat) * 2.5);
    if (glint) {
      for (const dx of [-w / 2, w / 2]) {
        for (const dy of [-h / 2, h / 2]) {
          glow(dx, dy, 42, star, glint * 0.55);
          twinkle(dx, dy, 13 * glint, pearl);
        }
      }
    }
    c.restore();
  }

  return (t) => {
    const view = pose(t);
    const v = t < 39.02 ? mapAt(...view) : { scale: view[2] };
    if (t < 39.02) {
      shutter(t, v);
      ticks(t, v);
    } else {
      c.setTransform(scene.px, 0, 0, scene.px, 0, 0);
      c.fillStyle = '#1e1e2e';
      c.fillRect(0, 0, W, H);
    }
    if (t > 38.61) hang(t, v);
    else night(t, v);
    card(t, 32, 37.83, () => {
      emblem(t, sigil, lavender, -144, 38);
      label('A public method', -49, 54, star);
      label(parts[1], 18, 26, mint, { code: true });
      label(parts[2], 56, 26, moon, { code: true });
      label(parts[3], 94, 26, mint, { code: true });
      separator(139);
      label('Look for ticks on the rim', 182, 33, star);
    });
    card(t, 37.73, 43.37, () => {
      if (!vertical) {
        const drift = move(t, 40.2, 42.08);
        c.translate(-20 * drift, -118 * drift);
      }
      c.save();
      c.translate(0, -136);
      const u = 0.15 * Math.sin(t * 2.4);
      arc(0, 0, 41, star, 1, 0.64);
      c.rotate(u);
      streak('M-16 -25H10L18 -17V25H-16ZM10 -25V-17H18', moon, 1.7);
      arc(1, 1, 12, star, 1.4);
      twinkle(1, 1, 8, star);
      point(1, 19, 1.2, moon);
      c.restore();
      label('Print it for', -36, 56, moon);
      label('your wall', 36, 79, star);
      separator(98);
      label('Print & export → Poster', 141, 24, mint, { code: true });
    });
    card(t, 43.19, 49, () => {
      if (!vertical) c.translate(-28, -128);
      emblem(t, glyph, star, -90, 42);
      label('Arcanum', 20, 95, star);
      label('A spell scroll for your code', 96, 36, moon);
      separator(138);
      label('cargo arcanum', 182, 30, mint, { code: true });
    });
  };
}
