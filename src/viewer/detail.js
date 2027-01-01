// The SVG supplies both the artwork and its hit areas. Keep it detached,
// so motion and pointer queries never trigger a browser layout of the map.
function transform(element) {
  if (element.localMatrix === undefined) {
    const t = element.transform?.baseVal.consolidate();
    element.localMatrix = t ? DOMMatrix.fromMatrix(t.matrix) : null;
  }
  return element.localMatrix;
}

function world(element) {
  if (element === art) return new DOMMatrix();
  if (!element.placement) {
    const parent = world(element.parentElement);
    const t = transform(element);
    element.placement = t ? parent.multiply(t) : parent;
  }
  return element.placement;
}

function midpoint(wave) {
  return wave.mid ??= DOMPoint.fromPoint(wave.getPointAtLength(wave.getTotalLength() / 2));
}

function pen(path) {
  return path.pen ??= new Path2D(path.getAttribute('d'));
}

function visibleSpoke(ring, wave, width = innerWidth, height = innerHeight) {
  const {a, e, f} = ring.screen;
  const mid = midpoint(wave);
  const r = Math.hypot(mid.x, mid.y);
  const dx = mid.x / r, dy = mid.y / r;
  // Module spokes lie between the innermost port and the title band.
  const x = e + 265 * dx * a, y = f + 265 * dy * a;
  const px = (120 * Math.abs(dx) + ring.halfWidth) * a + ring.padding;
  const py = (120 * Math.abs(dy) + ring.halfWidth) * a + ring.padding;
  return x > -px && x < width + px && y > -py && y < height + py;
}

// The same scale always yields the same ink, even when reversing a zoom.
function zoomFade(t) {
  t = Math.max(0, Math.min(1, t));
  return t * t * (3 - 2 * t);
}

function revealDetail(element, size, threshold, range = 2) {
  element.fade = zoomFade(.5 + (size - threshold) / (2 * range));
  element.omit = element.fade === 0;
}

// Enlarge the pair along the arc. Scaling the whole group would also
// move the baseline away from the rim. Keep the sigil upright.
function fitName(text, size) {
  const word = text.parentElement, mark = word.nextElementSibling;
  mark.omit = text.omit;
  if (text.omit) return;
  mark.fade = text.fade;
  const {a, e, f} = transform(mark);
  const angle = Math.atan2(e, -f);
  // Stop the centre at 72° to clear the small stars at 82°.
  const limit = (72 * Math.PI / 180) / -angle * text.em;
  text.preferred = size && Math.min(limit, size);
  const k = (text.preferred || text.em) / text.em;
  if (mark.factor === k) return;
  mark.factor = k;
  if (k === 1) {
    word.fitted = mark.fitted = null;
    return;
  }
  const radius = Math.hypot(e, f), tilt = transform(word);
  word.fitted = new DOMMatrix().rotate(Math.atan2(tilt.b, tilt.a) * k * 180 / Math.PI);
  mark.fitted = new DOMMatrix([a * k, 0, 0, a * k,
    radius * Math.sin(angle * k), -radius * Math.cos(angle * k)]);
}

function reveal(view, padding = 0) {
  const {width = innerWidth, height = innerHeight} = view;
  // Include the extra border of the cached view, so the next drag
  // reveals finished artwork before the sheet needs another repaint.
  const visible = (index, x, y, scale) => index(
    (-padding - x) / scale, (-padding - y) / scale,
    (width + padding - x) / scale, (height + padding - y) / scale
  );
  if (outer) {
    outer.visible = view.scale > 2 * view.fitScale ? visible(outer.index, view.cx, view.cy, view.scale) : null;
  }
  const matrix = new DOMMatrix([view.scale, 0, 0, view.scale, view.cx, view.cy]);
  for (const ring of rings.values()) {
    ring.active = !ring.mini || (ring.mini.host.active && ring.mini.open);
    if (!ring.active || ring.mini?.host.hidden) {
      ring.hidden = true;
      continue;
    }
    const {a, e, f} = ring.screen = matrix.multiply(ring.position);
    ring.padding = padding;
    const radius = (ring.radius + 10) * a + padding;
    ring.hidden = e < -radius || e > width + radius ||
                  f < -radius || f > height + radius;
    if (ring.hidden) continue;
    // Graduations and counts come into focus together as the 40-unit
    // inscription grows through 8 px.
    revealDetail(ring.bezel, 40 * a, 8, 3);
    // Keep the same circular baseline throughout the zoom.
    const name = ring.name;
    let size = Math.max(name.em, Math.min(name.em * 1.7, 14 / a));
    const mini = ring.mini;
    if (mini && mini.blend < 1) {
      // One inscription spans both layers. Interpolate its size and
      // baseline from the 100-unit miniature to the 500-unit chart.
      const title = mini.labels[0], em = title.preferred || title.em;
      fitName(title, em + (size / 5 - em) * mini.blend);
      size = 5 * title.preferred;
      title.curve = baseline(title) + (baseline(name) / 5 - baseline(title)) * mini.blend;
    }
    fitName(name, size);
    for (const el of ring.labels) revealDetail(el, el.em * a, 9);
    if (ring.children) {
      revealInset(ring, view);
      const m = matrix.multiply(ring.map);
      ring.visible = 500 * a > Math.min(width, height) ?
        visible(ring.allTraces ??= traceIndex(ring.traces.concat(ring.leads)), m.e, m.f, m.a) : null;
      continue;
    }
    ring.compact = ring.waves[0]?.diameter * a < 4;
    ring.visible = !ring.compact && a > 1 ? visible(ring.index ??= traceIndex(ring.traces), e, f, a) : null;
    for (const run of ring.expansions) {
      const expand = run.firstElementChild.em * a >= 10;
      run.omit = !expand;
      run.previousElementSibling.omit = expand;
    }
  }
}

// Lines can overlap even at their actual stroke width. Progressively
// narrow the hit area so a nearby line never masks a much closer one.
const probe = document.createElement('canvas').getContext('2d');
function strokeAt(lines, point, scale) {
  let near = null, tolerance = 7 / scale;
  for (let i = lines.length - 1; i >= 0; i--) {
    const line = lines[i];
    const path = line.lastElementChild;
    const p = pen(path);
    // In Firefox a wide stroke can miss its own centreline at a tight
    // turn. Test a fine stroke before trying the wider pointer target.
    probe.lineWidth = Math.min(1, tolerance);
    if (probe.isPointInStroke(p, point.x, point.y)) tolerance = probe.lineWidth;
    else {
      if (tolerance <= 1) continue;
      probe.lineWidth = tolerance;
      if (!probe.isPointInStroke(p, point.x, point.y)) continue;
    }
    near = line;
    // Coordinates in the source paths have three decimal places.
    while (tolerance > .001) {
      probe.lineWidth = tolerance / 2;
      if (!probe.isPointInStroke(p, point.x, point.y)) break;
      tolerance /= 2;
    }
    if (tolerance <= .001) break;
  }
  return near;
}

function pick(cursor) {
  const view = camera();
  const point = new DOMPoint((cursor.clientX - view.cx) / view.scale, (cursor.clientY - view.cy) / view.scale);
  if (atlas) {
    let corner;
    for (const ring of [...rings.values()].reverse()) {
      if (ring.hidden) continue;
      const {a, e, f} = ring.screen;
      const x = (cursor.clientX - e) / a, y = (cursor.clientY - f) / a;
      const r = Math.hypot(x, y);
      if (r > ring.radius) continue;
      if (r > 500) {
        // Prefer a call crossing a corner to the surrounding frame.
        if (ring.frame && probe.isPointInPath(pen(ring.frame), x * ring.unit, y * ring.unit)) {
          corner = ring.element;
        }
        continue;
      }
      if (r > 275 && r < 380) {
        for (const band of ring.bands) if (probe.isPointInPath(pen(band), x, y)) return band;
        // The visible stroke straddles the sector edge. Firefox may also
        // round down the pointer position to the previous CSS pixel.
        probe.lineWidth = Math.max(3.6, 3 / a);
        for (const band of ring.bands) {
          const rim = band.parentElement.querySelector('path');
          if (probe.isPointInStroke(pen(rim), x, y)) return band;
        }
      }
      if (ring.children) return pickInset(ring, point, view.scale);
      if (ring.waves[0]?.diameter * a >= 1) {
        const turn = Math.atan2(x, -y) / (2 * Math.PI);
        const i = Math.floor(((turn + 1) % 1) * ring.slots.length);
        const arc = ring.slots[i];
        if (arc?.nodeId != null && probe.isPointInPath(pen(arc), x, y)) return arc;
      }
      if (r < 310 && ring.traces.length) {
        const line = traceAt(ring.index ??= traceIndex(ring.traces), {x, y}, a);
        if (line) return line;
      }
      return ring.element;
    }
    return (outer && traceAt(outer.index, point, view.scale)) || corner;
  }
  for (let i = targets.length - 1; i >= 0; i--) {
    const el = targets[i];
    const {x, y} = point.matrixTransform(el.inverse);
    if (el.region ? probe.isPointInPath(pen(el.region), x, y) : Math.hypot(x, y) < el.dataset.radius) return el;
  }
  if (links.length) {
    // All calls on a single chart share one coordinate system.
    const first = links[0];
    const m = first.inverse ??= world(first).inverse();
    return strokeAt(links, point.matrixTransform(m), view.scale / m.a);
  }
  return null;
}

// Each L, Q or C segment lies within the box spanned by its control
// points. Use the same bounds to frame, pick and cull calls.
function pathBounds(path, visit) {
  const [move, ...segments] = path.getAttribute('d').slice(1).split(/[LCQ]/);
  let [x, y] = move.split(' ').map(Number);
  for (const segment of segments) {
    const p = segment.split(' ').map(Number);
    let left = x, right = x, top = y, bottom = y;
    for (let j = 0; j < p.length; j += 2) {
      x = p[j];
      y = p[j + 1];
      left = Math.min(left, x);
      right = Math.max(right, x);
      top = Math.min(top, y);
      bottom = Math.max(bottom, y);
    }
    visit(left, top, right, bottom);
  }
}

function traceIndex(lines) {
  const cells = new Map();
  function visit(x1, y1, x2, y2, fn) {
    for (let x = Math.floor(x1 / 32); x <= Math.floor(x2 / 32); x++) {
      for (let y = Math.floor(y1 / 32); y <= Math.floor(y2 / 32); y++) fn(x + ',' + y);
    }
  }
  for (const line of lines) {
    const add = key => {
      const cell = cells.get(key);
      if (!cell) cells.set(key, [line]);
      else if (cell.at(-1) !== line) cell.push(line);
    };
    pathBounds(line.lastElementChild, (x1, y1, x2, y2) => visit(x1, y1, x2, y2, add));
  }
  return (x1, y1, x2, y2) => {
    const result = new Set();
    visit(x1, y1, x2, y2, key => {
      const cell = cells.get(key);
      if (cell) for (const line of cell) result.add(line);
    });
    return result;
  };
}

function traceAt(index, point, scale) {
  const r = Math.max(4 / scale, 1.5);
  return strokeAt([...index(point.x - r, point.y - r, point.x + r, point.y + r)], point, scale);
}
