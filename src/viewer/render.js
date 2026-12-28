// Arcanum emits a small vocabulary of SVG primitives. Interpret those same
// paths on canvas, including the repeated sectors and the embedded typeface.
function tint(colour) {
  return palette.value === 'latte' ? latte[colour] : palette.value === 'ink' ? 'black' : colour;
}

function place(ctx, m) {
  ctx.transform(m.a, m.b, m.c, m.d, m.e, m.f);
}

function stroke(ctx, el, minimum = 0, maximum = Infinity) {
  ctx.strokeStyle = tint(el.colour ??= el.getAttribute('stroke'));
  ctx.lineWidth = Math.min(maximum, Math.max(minimum, el.weight ??= +el.getAttribute('stroke-width')));
  ctx.stroke(pen(el));
}

// When sigils merge, cache the inner calls and the short strokes for
// names together. Each is painted in the original colour and order.
function texture(ctx, ring, scale) {
  const {a, e, f} = ring.position;
  const width = 900 * a;
  const tile = ring.tile ??= document.createElement('canvas');
  const size = Math.min(2048, Math.max(256, 2 ** Math.ceil(Math.log2(width * scale))));
  if (tile.width < size || tile.width > 2 * size || tile.theme !== palette.value) {
    tile.width = tile.height = size;
    tile.theme = palette.value;
    const pen = tile.getContext('2d');
    pen.lineCap = pen.lineJoin = 'round';
    pen.setTransform(size / 900, 0, 0, size / 900, size/2, size/2);
    for (const line of ring.traces) stroke(pen, line.lastElementChild);
    pen.globalAlpha = .82;
    for (const wave of ring.waves) stroke(pen, wave);
  }
  ctx.globalAlpha = ring.mini?.blend ?? 1;
  ctx.drawImage(tile, e - width / 2, f - width / 2, width, width);
  ctx.globalAlpha = 1;
}

function ink(ctx, el) {
  const fill = el.getAttribute('fill');
  if (el.localName === 'circle' && !el.pen) {
    el.pen = new Path2D();
    el.pen.arc(+el.getAttribute('cx'), +el.getAttribute('cy'), +el.getAttribute('r'), 0, 2 * Math.PI);
  }
  if (!fill) return stroke(ctx, el);
  ctx.fillStyle = tint(fill);
  ctx.fill(pen(el));
}

function reference(el) {
  return el.ref ??= el.ownerDocument.getElementById(el.href.baseVal.slice(1));
}

// Straight runs keep shaping and kerning. All textPaths in the drawing
// are centred circular baselines. A lower arc has the opposite sweep.
function inscription(ctx, el, size, opacity) {
  ctx.save();
  ctx.globalAlpha *= opacity * (el.fade ?? 1);
  ctx.fillStyle = tint(el.getAttribute('fill'));
  const font = size / 100;
  ctx.scale(font, font);
  if (!el.firstElementChild) {
    ctx.fillText(el.textContent, 0, +el.getAttribute('y') / font);
  } else {
    if (!el.letters) {
      const start = reference(el.firstElementChild).getPointAtLength(0);
      el.baseline = Math.sign(start.y) * Math.hypot(start.x, start.y);
      el.letters = [];
      let width = 0;
      for (const ch of el.textContent) {
        const advance = ctx.measureText(ch).width;
        el.letters.push([ch, width + advance / 2]);
        width += advance;
      }
      el.half = width / 2;
    }
    const radius = el.baseline / font;
    for (const [ch, offset] of el.letters) {
      ctx.save();
      ctx.rotate((offset - el.half) / radius);
      ctx.fillText(ch, 0, -radius);
      ctx.restore();
    }
  }
  ctx.restore();
}

// The panel reuses the very same seal even while the spoke is too
// small for the map to draw it. Parse a spoke only on first use.
function spokeLabel(wave) {
  if (!wave.label) {
    wave.label = wave.ownerDocument.createElementNS(art.namespaceURI, 'g');
    wave.label.innerHTML = wave.detail;
  }
  return wave.label;
}

function spoke(ctx, wave, scale) {
  // A whole circle of names can become legible in the same frame. Fade
  // the strokes a little ahead of the letters so they don't obscure them.
  const size = wave.em * scale, alpha = ctx.globalAlpha;
  if (size < 11) {
    ctx.globalAlpha = alpha * .82 * zoomFade((11 - size) / 4);
    stroke(ctx, wave);
    ctx.globalAlpha = alpha;
  }
  const badge = zoomFade((wave.diameter * scale - 4) / 3);
  if (!badge) return;
  ctx.globalAlpha = alpha * badge;
  paintGroup(ctx, spokeLabel(wave), scale, zoomFade((size - 8) / 4));
  ctx.globalAlpha = alpha;
}

function paintGroup(ctx, group, scale, text = 1) {
  const children = group.disk?.compact ? group.disk.summary : (group.elements ??= [...group.children]);
  for (const el of children) {
    switch (el.localName) {
      case 'circle':
      case 'path':
        if (el.detail !== undefined) spoke(ctx, el, scale);
        else if (!el.classList.contains('region')) ink(ctx, el);
        break;
      case 'text':
        if (text && !el.omit) {
          inscription(ctx, el, el.preferred || +el.getAttribute('font-size'), text);
        }
        break;
      case 'g':
      case 'use': {
        if (el.omit || el.module?.hidden) break;
        if (el.open && el.full) {
          ctx.save();
          ctx.globalAlpha *= el.blend;
          ctx.scale(el.gain, el.gain);
          paintGroup(ctx, el.full.element, scale * el.gain, text);
          ctx.restore();
          if (el.blend < 1) {
            ctx.save();
            ctx.globalAlpha *= 1 - el.blend;
            paintGroup(ctx, el, scale, text);
            ctx.restore();
          }
          break;
        }
        if (el.wave && scale > 1 && !visibleSpoke(el.wave.ring, el.wave)) break;
        if (el.ends || el.strength) {
          const visible = el.ends ? (el.inner || outer).visible : el.ring?.visible;
          if (!visible || visible.has(el)) {
            const alpha = el.strength && ctx.globalAlpha;
            if (el.strength) ctx.globalAlpha = alpha * el.strength;
            stroke(ctx, el.lastElementChild, 0, 1.8 / scale);
            if (el.strength) ctx.globalAlpha = alpha;
          }
          break;
        }
        const node = el.localName === 'use' ? reference(el) : el;
        const t = transform(el);
        if (!t && el.fade == null) paintGroup(ctx, node, scale, text);
        else {
          ctx.save();
          if (t) place(ctx, t);
          if (el.fade != null) ctx.globalAlpha *= el.fade;
          paintGroup(ctx, node, t ? scale * Math.hypot(t.a, t.b) : scale, text);
          ctx.restore();
        }
        break;
      }
    }
  }
}

function context(canvas) {
  const ctx = canvas.getContext('2d');
  ctx.font = 'italic 100px Almendra, serif';
  ctx.textAlign = 'center';
  ctx.lineCap = ctx.lineJoin = 'round';
  return ctx;
}
