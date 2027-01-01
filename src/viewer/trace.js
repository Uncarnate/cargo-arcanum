// Read the path immediately, but only change the drawing when the pointer
// rests on it. A quick sweep over a crowded ring should cost one caption.
let hovering, hoverTimer, hint, band;
function focusBand(next) {
  if (band === next) return;
  band = next;
  emphasize();
}

function cancelPreview() {
  clearTimeout(hoverTimer);
  focusBand(null);
  hovering = null;
  caption.hidden = true;
  if (hint) {
    hint = null;
    emphasize();
  }
}

function preview(target) {
  const item = target?.closest('[data-trace], [data-from], [data-mini], [data-ray], [data-kind]');
  if (item === hovering) return;
  clearTimeout(hoverTimer);
  hovering = item;
  const title = item?.title || item?.module?.label || item?.firstElementChild?.textContent;
  caption.hidden = !title;
  if (title) {
    const note = implSummary(title);
    writePath(caption, typeTitle(title) + (note ? ' · ' + note : ''));
  }
  const line = item?.ends || item?.dataset.from ? item : null;
  if (currentPin && !line && !hint) return;
  hoverTimer = setTimeout(() => {
    if (moving || pointers.size) return;
    // A preview never replaces a pin, even if a different call passes
    // directly underneath it. A function can still reveal its neighbours.
    if (!currentPin) {
      const member = item?.dataset.kind === 'member' ? item.querySelector('.region') : null;
      highlight(item?.mini ? item : member);
    }
    if (hint !== line) {
      hint = line;
      emphasize();
    }
  }, line ? 55 : item ? (large ? 150 : 90) : 50);
}

function leavePreview() {
  if (!currentPin) {
    highlight(null);
  }
  cancelPreview();
}

// Keep selection state separate from the drawing. A single function
// needs only its own lines and their endpoints, even on a large map.
const connection = {minWidth: 1.1, maxWidth: 1.6, opacity: .78};
let activeTrace, lit = new Set(), related = new Map(), curves = new Set(), direct = new Set();
function pinnedCall() {
  return direct.size > 0;
}

function traceParts(selection) {
  if (selection.nodeId != null) selection = visibleMember(selection.nodeId);
  const parts = new Set([selection]);
  for (const line of selection.calls || [selection]) {
    if (line.inner?.active === false) {
      parts.delete(line);
      if (!selection.ends) continue;
    } else {
      parts.add(line);
      const local = line.inner && !line.inner.children;
      const [a, b] = line.ends;
      const from = ports.get((local ? 'from ' : 'out ') + a);
      const to = ports.get((local ? 'to ' : 'in ') + b);
      if (from?.ring.active) parts.add(from);
      if (to?.ring.active) parts.add(to);
    }
    for (const id of line.ends) {
      const member = visibleMember(id);
      if (member) parts.add(member);
    }
  }
  return parts;
}

// A pinned module can shrink inside another miniature. Keep its nearest
// visible circle in focus until the module itself is readable again.
function visibleRegion(el) {
  if (!el.module?.mini || el.module.active) return el;
  let child = el.module.mini;
  while (!child.host.active && child.host.mini) child = child.host.mini;
  return child;
}

// A row preview temporarily replaces only the active pin. Other pins
// stay lit. Shared neighbours and overlapping calls are painted once.
// Zoom to traces can show the calls alongside the signature.
// Print and export keep the ordinary calls for the selected function.
function highlights(preview, isolated) {
  const lit = new Set(), related = new Map(), curves = new Set(), direct = new Set();
  function include(trace) {
    if (trace === isolated) {
      lit.add(visibleMember(trace.nodeId));
      return;
    }
    if (trace.ends) direct.add(trace);
    for (const part of traceParts(trace)) lit.add(part);
  }
  for (const pin of pins.values()) {
    if (preview && pin === currentPin) continue;
    if (pin.local) include(pin.local);
    else {
      if (!atlas && pin.group.single) direct.add(pin.item);
      for (const el of pin.group.related) {
        const region = visibleRegion(el);
        const selected = !el.module || pin.group.single || el.module.label === pin.label;
        if (selected || !related.has(region)) related.set(region, selected ? 'selected' : 'neighbour');
      }
      for (const id of pin.group.free) lit.add(visibleMember(id));
      for (const link of pin.group.curves) {
        if ((link.inner || link.ring)?.active === false) continue;
        if (!link.pairs) curves.add(link);
        else for (const line of link.pairs) curves.add(line);
      }
    }
  }
  if (preview) include(preview);
  return {lit, related, curves, direct};
}

function refreshHighlights() {
  const isolated = signaturePaths.length && !showingTraces && currentPin?.item;
  ({lit, related, curves, direct} = highlights(activeTrace, isolated));
}

function highlight(selection) {
  if (selection === activeTrace) return;
  activeTrace = selection;
  refreshHighlights();
  emphasize();
}

function includes(label, name) {
  if (label === name) return true;
  const prefix = scopes.get(label);
  if (prefix == null) return false;
  return prefix ? name.startsWith(prefix) : !name.includes('::');
}

function relationships(label, single) {
  const related = [], curves = [], free = new Set();
  const incoming = new Map(), outgoing = new Map();
  for (const link of links) {
    const {from, to, count} = link.dataset;
    const source = includes(label, from), target = includes(label, to);
    if (source || target || single === link) curves.push(link);
    if (target && !source) incoming.set(from, (incoming.get(from) || 0) + Number(count));
    if (source && (!target || from === to)) outgoing.set(to, (outgoing.get(to) || 0) + Number(count));
  }
  const nested = rings.get(label);
  // A type band shares its dial with unrelated names. Light only the
  // spokes belonging to this declaration.
  if (atlas && !nested && !single) {
    for (const [name] of types.get(label).methods) if (ids.has(name)) free.add(ids.get(name));
  }
  if (nested?.mini) {
    // Follow crossings through enclosing rings only. At either end of
    // a module connection the ordinary faint threads resume at the rim.
    const ancestors = new Set();
    for (let host = nested.mini.host; host; host = host.mini?.host) ancestors.add(host);
    for (const member of nested.members) {
      for (const line of member.calls) {
        const [a, b] = line.ends;
        const isIn = nested.mini.byId.has(b);
        if (isIn === nested.mini.byId.has(a)) continue;
        const neighbours = isIn ? incoming : outgoing;
        // Name the two branches where the call crosses between them.
        // A small sibling still owns its calls when shown as a miniature.
        const peer = isIn ? a : b;
        const sibling = line.inner?.children?.find(child => child.byId.has(peer));
        const member = !sibling && line.inner?.free?.find(m => m.nodeId === peer);
        if (member) free.add(peer);
        const name = sibling?.address.path ?? member?.dataset.child ?? members.get(peer).ring.label;
        neighbours.set(name, (neighbours.get(name) || 0) + Number(line.dataset.count));
        curves.push(line);
        for (const lead of line.leads || []) if (ancestors.has(lead.ring)) curves.push(lead);
      }
    }
  }
  for (const [name, disks] of marks) {
    if (includes(label, name) || incoming.has(name) || outgoing.has(name) ||
        name === single?.dataset.from || name === single?.dataset.to) related.push(...disks);
  }
  return {single, curves, related, free, incoming, outgoing};
}

function previewRow(row, selection) {
  // Replacing the panel can put a new row under a stationary pointer.
  // Only a deliberate move or keyboard focus should preview that row.
  let timer;
  const show = () => { if (row.isConnected) highlight(selection) };
  row.onpointermove = event => {
    if (!timer && event.pointerType !== 'touch') timer = setTimeout(show, 90);
  };
  const restore = () => {
    clearTimeout(timer);
    timer = null;
    if (row.isConnected && selection === activeTrace) highlight(currentPin?.local);
  };
  row.onpointerleave = restore;
  row.addEventListener('focusin', show);
  row.addEventListener('focusout', restore);
}

// Bring the faint guide forward on a pin. Only enlarge the dot and
// arrow on a single call, so hundreds of callers stay distinct.
function endpoint(ctx, port, scale) {
  const mark = port.lastElementChild;
  const unit = direct.size ? 1 / scale : 0;
  if (port.guide) {
    ctx.globalAlpha = .55;
    stroke(ctx, port.guide.firstElementChild, unit, 2 / scale);
    ctx.globalAlpha = 1;
    stroke(ctx, port.firstElementChild, 1.4 * unit);
  }
  if (mark.localName === 'circle') {
    ctx.beginPath();
    ctx.arc(+mark.getAttribute('cx'), +mark.getAttribute('cy'),
      Math.max(+mark.getAttribute('r'), 2.5 * unit), 0, 2 * Math.PI);
    ctx.fillStyle = tint(mark.getAttribute('fill'));
    ctx.fill();
  } else {
    const m = transform(mark);
    place(ctx, m);
    // Rim arrows are twice as tall as those inside the function ring.
    const minimum = port.guide ? .5 : 1;
    const factor = Math.max(1, unit * minimum / Math.hypot(m.a, m.b));
    ctx.scale(factor, factor);
    ink(ctx, mark.firstElementChild);
  }
}

// Separate a single thread from the ink beneath it at crossings.
// Keep the gap in screen pixels, including inside nested circles.
function traceGap(ctx, path, unit) {
  ctx.strokeStyle = paper;
  ctx.lineWidth = 5 * unit;
  ctx.stroke(pen(path));
}

// Follow the same geometry through the rims, without extra dots or arrows.
function hintLine(ctx, line, scale) {
  for (const piece of [line, ...(line.leads || [])]) {
    if (piece.ring && !piece.ring.active) continue;
    const path = piece.lastElementChild;
    const m = world(path);
    ctx.save();
    placeOnMap(ctx, m);
    const unit = 1 / (scale * m.a);
    traceGap(ctx, path, unit);
    stroke(ctx, path, 2.5 * unit, 2.8 * unit);
    ctx.restore();
  }
}

function cutout(holes, el, matrix) {
  const frame = el.module?.frame || el.frame || el.region;
  if (frame) return holes.addPath(pen(frame), matrix);
  const disk = new Path2D();
  disk.arc(0, 0, el.address ? 101 : +el.dataset.radius + 1, 0, Math.PI * 2);
  holes.addPath(disk, matrix);
}

// Highlight the matching frames in place. A line or arrow between them
// would read as a call, and a trait implementation can have no methods.
function markImplementations(ctx, scale) {
  if (!atlas || !currentPin || activeTrace || showingTraces) return;
  const peers = types.get(currentPin.item)?.peers;
  if (!peers) return;
  const frames = new Path2D();
  for (const name of peers) {
    const mini = rings.get(name)?.mini;
    if (!mini?.frame || mini.host.hidden || mini.omit || pins.has(name)) continue;
    const matrix = world(mini), radius = matrix.a * 100 * scale;
    if (radius < 10) continue;
    frames.addPath(pen(mini.frame), matrix.scale(1 + 3 / radius));
  }
  ctx.save();
  ctx.globalCompositeOperation = 'destination-out';
  ctx.globalAlpha = .55;
  ctx.fill(frames);
  ctx.globalCompositeOperation = 'source-over';
  ctx.globalAlpha = 1;
  ctx.strokeStyle = getComputedStyle(root).getPropertyValue('--accent');
  ctx.lineCap = 'round';
  ctx.lineWidth = 2 / scale;
  ctx.setLineDash([.1 / scale, 6 / scale]);
  ctx.stroke(frames);
  ctx.restore();
}

// The artwork underneath a trace never changes. Cut the selected regions
// out of a translucent sheet, then retrace just their calls in native ink.
function emphasize() {
  overlay.hidden = (moving && !currentPin) || !art || !(currentPin || activeTrace || band || hint);
  if (overlay.hidden) return;
  const density = Math.min(devicePixelRatio, 4096 / Math.max(innerWidth, innerHeight));
  const width = Math.ceil(innerWidth * density), height = Math.ceil(innerHeight * density);
  if (overlay.width !== width || overlay.height !== height) {
    overlay.width = width;
    overlay.height = height;
    overlay.style.width = innerWidth + 'px';
    overlay.style.height = innerHeight + 'px';
  }
  const view = camera();
  const {scale, cx, cy} = view;
  // When a gesture uncovers an edge, cover twice the area in each
  // direction with the same pixels. Keep individual calls at pen width.
  overlay.image = moving && !pinnedCall() ? widerView(view) : view;
  project(overlay, view);
  const ctx = context(overlay);
  ctx.save();
  ctx.clearRect(0, 0, width, height);
  function shade(opacity) {
    ctx.save();
    ctx.resetTransform();
    ctx.fillStyle = paper;
    ctx.globalAlpha = opacity;
    ctx.fillRect(0, 0, width, height);
    ctx.restore();
  }
  // Broad rims compete with fine threads. Dim them more while tracing,
  // accounting for the second pass over connections below.
  const connections = atlas && curves.size;
  const background = connections || lit.size || hint ? .16 : .24;
  if (currentPin) shade(1 - background / (connections ? connection.opacity : 1));
  setProjection(ctx, overlay.image, density);
  // At deep zoom put the cutouts in pixels before Path2D rounds them.
  const screen = m => ctx.projection ? ctx.projection.multiply(m) : m;
  if (ctx.projection) ctx.resetTransform();
  const holes = new Path2D(), neighbours = new Path2D();
  const miniatures = new Set();
  for (const el of lit) {
    if (el.nodeId == null) continue;
    if (el.mini) miniatures.add(el.mini);
    else holes.addPath(pen(el), screen(el.ring.position));
  }
  for (const [el, role] of related) {
    if (el.module?.children && band?.closest('[data-functions] > [data-kind]') === el) continue;
    cutout(role === 'neighbour' ? neighbours : holes, el, screen(world(el)));
  }
  if (band?.address) miniatures.add(band);
  else if (band) {
    const region = band.querySelector('.region');
    holes.addPath(pen(region), screen(world(region)));
  }
  for (const mini of miniatures) cutout(holes, mini, screen(world(mini)));
  if (connections) {
    // Bring back a little of the neighbouring circles. Their frames
    // should stay quieter than the threads connecting them.
    ctx.globalCompositeOperation = 'destination-out';
    ctx.globalAlpha = .25;
    ctx.fill(neighbours);
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
    for (const piece of curves) {
      const ring = piece.inner || piece.ring || outer;
      if (ring.hidden || (ring.visible && !ring.visible.has(piece))) continue;
      const path = piece.lastElementChild, m = world(path);
      ctx.save();
      placeOnMap(ctx, m);
      stroke(ctx, path, connection.minWidth / (scale * m.a), connection.maxWidth / (scale * m.a));
      ctx.restore();
    }
    // Soften the connections together. Thousands of translucent strokes
    // painted separately would still add up to a solid block of colour.
    shade(1 - connection.opacity);
  }
  ctx.globalCompositeOperation = 'destination-out';
  ctx.fill(holes);
  ctx.globalCompositeOperation = 'source-over';
  if (ctx.projection) ctx.setTransform(ctx.projection);
  if (signaturePaths.length) traceSignature(ctx, scale, cx, cy);
  else markImplementations(ctx, scale);
  if (!atlas) for (const link of curves) {
    ctx.save();
    placeOnMap(ctx, world(link));
    paintGroup(ctx, link, scale);
    ctx.restore();
  }
  // Keep large bundles fine enough to distinguish adjacent calls.
  const crowded = lit.size > 40;
  for (const el of lit) {
    if (el.mini) {
      const t = world(el.mini);
      ctx.save();
      placeOnMap(ctx, t);
      stroke(ctx, el, 2 / (scale * t.a));
      ctx.restore();
    }
    const single = direct.has(el);
    if (el.leads || el.inner?.children) traceInset(ctx, el, scale, single, crowded);
    if (el.inner?.children) continue;
    if (!el.ends && !el.dataset.port) continue;
    const t = world(el);
    ctx.save();
    placeOnMap(ctx, t);
    if (el.ends) {
      const unit = 1 / (scale * t.a);
      if (single) traceGap(ctx, el.lastElementChild, unit);
      stroke(ctx, el.lastElementChild, (single ? 2.5 : crowded ? 1.6 : 2) * unit, 2.5 * unit);
    } else endpoint(ctx, el, scale * t.a);
    ctx.restore();
  }
  if (hint && !direct.has(hint)) hintLine(ctx, hint, scale);
  ctx.restore();
}
