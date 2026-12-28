// A short stroke is the function's only mark on a child map. Use its
// project-wide id for tracing, navigation and the Functions list.
function mountInset(ring) {
  ring.children = [...ring.chart.querySelectorAll('[data-mini]')];
  ring.map = world(ring.children[0].parentElement.parentElement);
  for (const child of ring.children) {
    child.address = byPath.get(child.firstElementChild.textContent);
    child.host = ring;
    child.byId = new Map();
    child.inverse = world(child).inverse();
    child.frame = child.querySelector(':scope > .crate-frame > path');
    child.radius = child.frame ? 119 : 103;
    if (child.frame) child.address.kind = 'crate';
    child.labels = [...child.querySelectorAll('text')];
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
  for (const child of ring.children) {
    const {a, e, f} = world(child);
    const unit = view.scale * a, radius = child.radius * unit + ring.padding;
    // The detailed and miniature charts share a centre and rim. Blend
    // their interiors while keeping a single target for tracing and hits.
    const threshold = child.full?.children ? 22 : 40;
    child.open = !!child.full && 100 * unit >= threshold;
    child.blend = child.open ? zoomFade((100 * unit / threshold - 1) * 2) : 0;
    const x = view.cx + view.scale * e, y = view.cy + view.scale * f;
    child.omit = x < -radius || x > width + radius || y < -radius || y > height + radius;
    if (child.omit) continue;
    if (!child.full && 100 * unit >= 15) {
      if (view.layers) view.layers.add(ring);
      else scheduleDetail(ring);
    }
    child.labels[0].preferred = null;
    for (const text of child.labels) revealDetail(text, unit * +text.getAttribute('font-size'), 7);
  }
}

function pickInset(ring, point, scale) {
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

// A selected call follows the actual child port on each end. The parent
// rim is just a crossing point. The dot and arrow stay at the functions.
function traceInset(ctx, line, scale, single) {
  const colour = tint(line.lastElementChild.getAttribute('stroke'));
  function follow(path, map, start, end) {
    ctx.save();
    place(ctx, map);
    const unit = 1 / (scale * map.a);
    ctx.strokeStyle = ctx.fillStyle = colour;
    ctx.lineWidth = (single ? 1.7 : 1.1) * unit;
    ctx.stroke(pen(path));
    if (single && start) {
      const p = path.getPointAtLength(0);
      ctx.beginPath();
      ctx.arc(p.x, p.y, 2.7 * unit, 0, Math.PI * 2);
      ctx.fill();
    }
    if (single && end) {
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
