// Arcanum emits a small vocabulary of SVG primitives. Interpret those same
// paths on canvas, including the repeated sectors and the embedded typeface.
function tint(colour) {
  return palette.value === 'latte' ? latte[colour] : palette.value === 'ink' ? 'black' : colour;
}

function place(ctx, m) {
  ctx.transform(m.a, m.b, m.c, m.d, m.e, m.f);
}

// At 2^20 pixels a float step is 1/8 px. Beyond that, combine the
// camera and each local origin before canvas rounds the translation.
function deepZoom(scale) {
  return scale * Math.max(frame.width, frame.height) >= 2 ** 20;
}

function setProjection(ctx, {scale, cx, cy}, density = 1) {
  const s = scale * density, x = cx * density, y = cy * density;
  ctx.setTransform(s, 0, 0, s, x, y);
  ctx.projection = deepZoom(s) ? new DOMMatrix([s, 0, 0, s, x, y]) : null;
}

// A pin can trace thousands of calls. Avoid a new DOMMatrix per line.
function placeOnMap(ctx, m) {
  if (!ctx.projection) return place(ctx, m);
  const {a: s, e, f} = ctx.projection;
  ctx.setTransform(s * m.a, s * m.b, s * m.c, s * m.d, e + s * m.e, f + s * m.f);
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

// All textPaths are centred circular baselines. A lower arc has the opposite sweep.
function baseline(el) {
  if (el.baseline === undefined) {
    const start = reference(el.firstElementChild).getPointAtLength(0);
    el.baseline = Math.sign(start.y) * Math.hypot(start.x, start.y);
  }
  return el.baseline;
}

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
      el.letters = [];
      let width = 0;
      for (const ch of el.textContent) {
        const advance = ctx.measureText(ch).width;
        el.letters.push([ch, width + advance / 2]);
        width += advance;
      }
      el.half = width / 2;
    }
    const radius = (el.curve ?? baseline(el)) / font;
    for (const [ch, offset] of el.letters) {
      ctx.save();
      ctx.rotate((offset - el.half) / radius);
      ctx.fillText(ch, 0, -radius);
      ctx.restore();
    }
  }
  ctx.restore();
}

// The panel reuses the same sigil even while the spoke is too
// small for the map to draw it. Parse a spoke only on first use.
function spokeLabel(wave) {
  if (!wave.label) {
    wave.label = wave.ownerDocument.createElementNS(art.namespaceURI, 'g');
    wave.label.innerHTML = wave.detail;
  }
  return wave.label;
}

function nameOpacity(size) {
  return zoomFade((size - 6) / 4);
}

function spoke(ctx, wave, scale) {
  // The stroke and the name occupy the same space. Use the same
  // handoff as the print preview so the stroke never crosses the text.
  const name = nameOpacity(wave.em * scale), alpha = ctx.globalAlpha;
  if (name < .5) {
    ctx.globalAlpha = alpha * .82 * (1 - name);
    stroke(ctx, wave);
    ctx.globalAlpha = alpha;
  }
  const badge = zoomFade((wave.diameter * scale - 4) / 3);
  if (!badge) return;
  ctx.globalAlpha = alpha * badge;
  paintGroup(ctx, spokeLabel(wave), scale, name < .5 ? 0 : name);
  ctx.globalAlpha = alpha;
}

function paintGroup(ctx, group, scale, text = 1, skip) {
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
        if (el === skip || el.omit || el.module?.hidden) break;
        if (el.open && el.full) {
          ctx.save();
          ctx.globalAlpha *= el.blend;
          if (ctx.projection) placeOnMap(ctx, el.full.element.placement);
          else ctx.scale(el.gain, el.gain);
          paintGroup(ctx, el.full.element, scale * el.gain, text, el.blend < 1 ? el.full.heading : null);
          ctx.restore();
          if (el.blend < 1) {
            ctx.save();
            ctx.globalAlpha *= 1 - el.blend;
            paintGroup(ctx, el, scale, text, el.heading);
            ctx.restore();
            // Only the interiors crossfade. Draw the shared name and sigil once.
            paintGroup(ctx, el.heading, scale, text);
          }
          break;
        }
        if (el.wave && scale > 1 && !visibleSpoke(el.wave.ring, el.wave)) break;
        if (el.ends || el.strength) {
          const owner = el.ends ? el.inner || outer : el.ring;
          const visible = owner?.visible;
          if (!visible || visible.has(el)) {
            const alpha = el.strength && ctx.globalAlpha;
            if (el.strength) ctx.globalAlpha = alpha * el.strength;
            stroke(ctx, el.lastElementChild, (owner?.minStroke || 0) / scale, 1.8 / scale);
            if (el.inner?.children || el.strength) paintTerminals(ctx, el.lastElementChild);
            if (el.strength) ctx.globalAlpha = alpha;
          }
          break;
        }
        const node = el.localName === 'use' ? reference(el) : el;
        const t = el.fitted || transform(el);
        if (!t && el.fade == null) paintGroup(ctx, node, scale, text, skip);
        else {
          ctx.save();
          if (t) place(ctx, t);
          if (el.fade != null) ctx.globalAlpha *= el.fade;
          paintGroup(ctx, node, t ? scale * Math.hypot(t.a, t.b) : scale, text, skip);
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
