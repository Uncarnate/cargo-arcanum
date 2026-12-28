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
  const title = item?.title || item?.firstElementChild?.textContent;
  caption.hidden = !title;
  if (title) writePath(caption, title);
  const line = item?.ends || item?.dataset.from ? item : null;
  if (!graph || (currentPin && !line && !hint)) return;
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
const connection = {minWidth: .5, maxWidth: 1.1, opacity: .6};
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
function highlights(preview) {
  const lit = new Set(), related = new Map(), curves = new Set(), direct = new Set();
  function include(trace) {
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
        const selected = !atlas || pin.group.single || el.module.label === pin.label;
        if (selected || !related.has(region)) related.set(region, selected ? 'selected' : 'neighbour');
      }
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
  ({lit, related, curves, direct} = highlights(activeTrace));
}

function highlight(selection) {
  if (selection === activeTrace) return;
  activeTrace = selection;
  refreshHighlights();
  emphasize();
}

function includes(label, name) {
  if (label === name) return true;
  if (!scopes.has(label)) return false;
  return label === 'crate' ? !name.includes('::') : name.startsWith(label + '::');
}

function relationships(label, single) {
  const related = [], curves = [];
  const incoming = new Map(), outgoing = new Map();
  for (const link of links) {
    const {from, to, count} = link.dataset;
    const source = includes(label, from), target = includes(label, to);
    if (source || target || single === link) curves.push(link);
    if (target && !source) incoming.set(from, (incoming.get(from) || 0) + Number(count));
    if (source && (!target || from === to)) outgoing.set(to, (outgoing.get(to) || 0) + Number(count));
  }
  const nested = rings.get(label);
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
        const name = sibling?.address.path ?? members.get(peer).ring.label;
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
  return {single, curves, related, incoming, outgoing};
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

// On a single selected call, keep the original dot and arrow legible
// even when the unselected marks are smaller than one screen pixel.
function endpoint(ctx, port, scale) {
  const mark = port.lastElementChild;
  if (mark !== port.firstElementChild) stroke(ctx, port.firstElementChild, 1.4 / scale);
  if (mark.localName === 'circle') {
    ctx.beginPath();
    ctx.arc(+mark.getAttribute('cx'), +mark.getAttribute('cy'),
      Math.max(+mark.getAttribute('r'), 2.5 / scale), 0, 2 * Math.PI);
    ctx.fillStyle = tint(mark.getAttribute('fill'));
    ctx.fill();
  } else {
    const m = transform(mark);
    place(ctx, m);
    // Rim arrows are twice as tall as those inside the function ring.
    const minimum = port.childElementCount === 2 ? .5 : 1;
    const factor = Math.max(1, minimum / (scale * Math.hypot(m.a, m.b)));
    ctx.scale(factor, factor);
    ink(ctx, mark.firstElementChild);
  }
}

// Give a hovered thread one extra screen pixel at any magnification.
// Follow the same geometry through the rims, without extra dots or arrows.
function hintLine(ctx, line, scale) {
  for (const piece of [line, ...(line.leads || [])]) {
    if (piece.ring && !piece.ring.active) continue;
    const path = piece.lastElementChild;
    const m = world(path);
    ctx.save();
    place(ctx, m);
    stroke(ctx, path, +path.getAttribute('stroke-width') + 1 / (scale * m.a), 2.8 / (scale * m.a));
    ctx.restore();
  }
}

function cutout(holes, el) {
  const frame = el.module?.frame || el.frame || el.region;
  if (frame) return holes.addPath(pen(frame), world(el));
  const disk = new Path2D();
  disk.arc(0, 0, el.address ? 101 : +el.dataset.radius + 1, 0, Math.PI * 2);
  holes.addPath(disk, world(el));
}

// The artwork underneath a trace never changes. Cut the selected regions
// out of a translucent sheet, then retrace just their calls in native ink.
function emphasize() {
  overlay.hidden = (moving && !pinnedCall()) || !art || !(currentPin || activeTrace || band || hint);
  if (overlay.hidden) return;
  const density = Math.min(devicePixelRatio, 4096 / Math.max(innerWidth, innerHeight));
  const width = Math.ceil(innerWidth * density), height = Math.ceil(innerHeight * density);
  if (overlay.width !== width || overlay.height !== height) {
    overlay.width = width;
    overlay.height = height;
    overlay.style.width = innerWidth + 'px';
    overlay.style.height = innerHeight + 'px';
  }
  const {scale, cx, cy} = camera();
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
  // Keep 24% of the surrounding artwork visible, even when we shade
  // the connections and their neighbours together in a second pass.
  const connections = atlas && curves.size;
  if (currentPin) shade(1 - .24 / (connections ? connection.opacity : 1));
  ctx.setTransform(scale * density, 0, 0, scale * density, cx * density, cy * density);
  const holes = new Path2D(), neighbours = new Path2D();
  const miniatures = new Set();
  for (const el of lit) {
    if (el.nodeId == null) continue;
    if (el.mini) miniatures.add(el.mini);
    else holes.addPath(pen(el), el.ring.position);
  }
  for (const [el, role] of related) {
    if (el.module?.children && band?.closest('[data-functions] > [data-kind]') === el) continue;
    cutout(role === 'neighbour' ? neighbours : holes, el);
  }
  if (band?.address) miniatures.add(band);
  else if (band) {
    const region = band.querySelector('.region');
    holes.addPath(pen(region), world(region));
  }
  for (const mini of miniatures) cutout(holes, mini);
  if (connections) {
    ctx.globalCompositeOperation = 'destination-out';
    ctx.fill(neighbours);
    ctx.globalCompositeOperation = 'source-over';
    for (const piece of curves) {
      const ring = piece.inner || piece.ring || outer;
      if (ring.hidden || (ring.visible && !ring.visible.has(piece))) continue;
      const path = piece.lastElementChild, m = world(path);
      ctx.save();
      place(ctx, m);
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
  if (hint) {
    ctx.globalAlpha = currentPin ? .6 : 1;
    hintLine(ctx, hint, scale);
    ctx.globalAlpha = 1;
  }
  if (!atlas) for (const link of curves) {
    ctx.save();
    place(ctx, world(link));
    paintGroup(ctx, link, scale);
    ctx.restore();
  }
  for (const el of lit) {
    if (el.mini) {
      const t = world(el.mini);
      ctx.save();
      place(ctx, t);
      stroke(ctx, el, 2 / (scale * t.a));
      ctx.restore();
    }
    if (el.leads || el.inner?.children) traceInset(ctx, el, scale, direct.has(el));
    if (el.inner?.children) continue;
    if (!el.ends && !el.dataset.port) continue;
    const t = world(el);
    ctx.save();
    place(ctx, t);
    if (el.ends) stroke(ctx, el.lastElementChild, 1.6 / (scale * t.a), 2.4 / (scale * t.a));
    else if (direct.size) endpoint(ctx, el, scale * t.a);
    else paintGroup(ctx, el, scale);
    ctx.restore();
  }
  ctx.restore();
}
