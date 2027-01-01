function framePath(element) {
  return element.querySelector(':scope > :is(.crate-frame, .type-frame, .trait-frame) > path');
}

// Register both free functions and the short strokes on miniatures by
// project-wide id for tracing, navigation and the Functions list.
function mountInset(ring) {
  ring.children = [...ring.chart.querySelectorAll('[data-mini]')];
  ring.free = [...ring.chart.querySelectorAll('[data-kind="member"] .region')];
  if (ring.free.length) $('#inset-key').hidden = false;
  for (const mark of ring.free) {
    const fn = mark.parentElement;
    mark.dataset.child = fn.firstElementChild.textContent;
    mark.wave = fn.querySelector('[data-wave]');
    mark.wave.ring = ring;
    registerMember(ring, mark, ids.get(mark.dataset.child));
  }
  for (const child of ring.children) {
    child.address = byPath.get(child.firstElementChild.textContent);
    child.host = ring;
    child.byId = new Map();
    child.inverse = world(child).inverse();
    child.frame = framePath(child);
    child.radius = child.frame ? 119 : 103;
    if (child.frame?.parentElement.classList.contains('crate-frame')) child.address.kind = 'crate';
    child.heading = child.querySelector(':scope > .inscription');
    child.labels = [...child.querySelectorAll('text')];
    for (const text of child.labels) text.em = +text.getAttribute('font-size');
    child.rays = [...child.querySelectorAll('[data-ray]')];
    for (const ray of child.rays) {
      ray.mini = child;
      ray.dataset.child = ray.firstElementChild.textContent;
      registerMember(ring, ray, +ray.dataset.ray);
      child.byId.set(ray.nodeId, ray);
    }
  }
  ring.leads = [...ring.chart.querySelectorAll('[data-lead]')];
  for (const lead of ring.leads) {
    lead.ring = ring;
    lead.strength = +lead.getAttribute('stroke-opacity');
  }
}

function revealInset(ring, view) {
  const {width = innerWidth, height = innerHeight} = view;
  // Keep a sparse call visible through every nested boundary. Ease off
  // as circles shrink or lots of paths share the same space.
  const paths = ring.traces.length + ring.leads.length;
  ring.minStroke = Math.min(1, 2 / Math.sqrt(paths), 8 * ring.screen.a);
  for (const child of ring.children) {
    const {a, e, f} = world(child);
    const unit = view.scale * a, rim = 100 * unit;
    // The detailed and miniature charts share a centre and rim. Blend
    // their interiors while keeping a single target for tracing and hits.
    const threshold = child.full?.children ? 22 : 40;
    child.open = !!child.full && rim >= threshold;
    child.blend = child.open ? zoomFade((rim / threshold - 1) * 2) : 0;
    const x = view.cx + view.scale * e, y = view.cy + view.scale * f;
    const radius = child.radius * unit + ring.padding;
    child.omit = x < -radius || x > width + radius || y < -radius || y > height + radius;
    if (child.omit) continue;
    if (!child.full && rim >= 15) {
      if (view.layers) view.layers.add(ring);
      else scheduleDetail(ring);
    }
    // Show the title as the circle becomes selectable. The count can wait
    // until the lettering itself is large enough to read.
    const [title, count] = child.labels;
    title.curve = null;
    revealDetail(title, rim, 16, 6);
    fitName(title, title.em * unit < 8 ? Math.min(title.em * 1.2, 8 / unit) : null);
    revealDetail(count, unit * count.em, 7);
  }
}

function pickInset(ring, point, scale) {
  if (ring.free.length) {
    const {x, y} = point.matrixTransform(ring.position.inverse());
    for (const mark of ring.free) {
      if (probe.isPointInPath(pen(mark), x, y)) return mark;
    }
  }
  for (const child of ring.children) {
    const {x, y} = point.matrixTransform(child.inverse);
    const r = Math.hypot(x, y);
    if (r > 100 && !(child.frame && probe.isPointInPath(pen(child.frame), x, y))) continue;
    // Tiny circles belong to the parent until they make a useful target.
    // Give individual strokes a target only once they're far enough apart.
    const unit = scale * world(child).a;
    if (100 * unit < 10) return ring.element;
    if (r >= 39 && r <= 65 && unit * 2 * Math.PI * r > 4 * child.rays.length) {
      for (const ray of child.rays) {
        probe.lineWidth = Math.max(+ray.getAttribute('stroke-width'), 4 / unit);
        if (probe.isPointInStroke(pen(ray), x, y)) return ray;
      }
    }
    return child;
  }
  if (ring.traces.length || ring.leads.length) {
    const local = point.matrixTransform(ring.map.inverse());
    const pair = traceAt(ring.index ??= traceIndex(ring.traces), local, scale * ring.map.a);
    if (pair) return pair;
    // Leave the inscription and a distant map easy to select.
    if (ring.screen.a > .3 && Math.hypot(local.x, local.y) * ring.map.a < 375 * ring.position.a) {
      const lead = traceAt(ring.leadIndex ??= traceIndex(ring.leads), local, scale * ring.map.a);
      if (lead) return lead.line;
    }
  }
  return ring.element;
}

// A free function has its dot or arrow on the thread itself.
function paintTerminals(ctx, path) {
  for (let mark = path.previousElementSibling; mark?.hasAttribute('fill'); mark = mark.previousElementSibling) {
    ink(ctx, mark);
  }
}

// A selected call follows the actual child port on each end. The parent
// rim is just a crossing point. The dot and arrow stay at the functions.
function traceInset(ctx, line, scale, single, crowded) {
  const colour = tint(line.lastElementChild.getAttribute('stroke'));
  function follow(path, map, start, end) {
    ctx.save();
    placeOnMap(ctx, map);
    const unit = 1 / (scale * map.a);
    if (single) traceGap(ctx, path, unit);
    ctx.strokeStyle = ctx.fillStyle = colour;
    ctx.lineWidth = (single ? 2.5 : crowded ? 1.1 : 2) * unit;
    ctx.stroke(pen(path));
    paintTerminals(ctx, path);
    if (single && start && !path.parentElement.querySelector('circle')) {
      const p = path.getPointAtLength(0);
      ctx.beginPath();
      ctx.arc(p.x, p.y, 2.7 * unit, 0, Math.PI * 2);
      ctx.fill();
    }
    if (single && end && !path.parentElement.querySelector('path[fill]')) {
      const length = path.getTotalLength();
      const tip = path.getPointAtLength(length);
      const prev = path.getPointAtLength(Math.max(0, length - .2));
      ctx.translate(tip.x, tip.y);
      ctx.rotate(Math.atan2(tip.y - prev.y, tip.x - prev.x));
      ctx.scale(unit, unit);
      ctx.fill(new Path2D('M0 0L-8 -3.4 -6 0 -8 3.4Z'));
    }
    ctx.restore();
  }
  const [from, to] = line.ends.map(id => visibleMember(id)?.ring);
  if (line.inner?.children) follow(line.lastElementChild, line.inner.map, from === line.inner, to === line.inner);
  for (const lead of line.leads || []) {
    if (lead.ring.active) follow(lead.lastElementChild, lead.ring.map, lead.ring === from, lead.ring === to);
  }
}
