// One index for drawing and following relationships in both directions.
// Only the signature retains repeated occurrences. Reverse links
// count a function once, even when it accepts and returns the same type.
const signatureTypes = new Map();
for (const [node, region, start, end, output] of atlas?.mentions || []) {
  const path = regions[region].path, type = types.get(path);
  if (!type) continue;
  let info = signatureTypes.get(node);
  if (!info) signatureTypes.set(node, info = {peers: new Map(), spans: []});
  const role = (info.peers.get(path) || 0) | (output ? 2 : 1);
  info.peers.set(path, role);
  info.spans.push({start, end, path});
  (type.usedBy ??= new Map()).set(node, role);
}

// Retain only paths in browser history. Geometry belongs to this drawing.
let signaturePaths = [], signatureRoutes;
const typeLabels = $('#type-labels');
const typeRoles = ['', 'Parameter', 'Return type', 'Parameter & return'];

function writeSignature(parent, name, declaration) {
  const line = add(parent, 'code', '', 'signature');
  const node = ids.get(name);
  const info = signatureTypes.get(node);
  if (!info) {
    line.textContent = declaration;
    return;
  }
  let cursor = 0;
  for (const {start, end, path} of info.spans) {
    line.append(declaration.slice(cursor, start));
    const word = add(line, 'a', declaration.slice(start, end), 'mention');
    word.dataset.path = path;
    word.dataset.role = info.peers.get(path);
    word.href = moduleUrl(byPath.get(path).id);
    word.title = 'Trace to ' + typeTitle(path);
    word.onclick = event => {
      if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
      event.preventDefault();
      followSignature([path]);
    };
    cursor = end;
  }
  line.append(declaration.slice(cursor));
}

function followSignature(paths) {
  return showSelections([currentPin.item, ...paths], {signature: paths});
}

function signatureButton(actions, node) {
  const {peers} = signatureTypes.get(node);
  const toggle = button(actions, 'Show signature', () => {
    if (signaturePaths.length !== peers.size) return followSignature([...peers.keys()]);
    ++request;
    const previous = bookmark();
    setSignaturePaths([]);
    emphasize();
    remember(previous);
  });
  toggle.className = 'show-signature';
  toggle.title = 'Trace the types named in the parameters and return value';
  toggle.prepend($('#signature-icon').content.cloneNode(true));
  updateSignatureControls();
}

function updateSignatureControls() {
  const toggle = list.querySelector('.show-signature');
  if (!toggle) return;
  const {peers} = signatureTypes.get(currentPin.item.nodeId);
  toggle.setAttribute('aria-pressed', signaturePaths.length === peers.size);
  for (const link of list.querySelectorAll('.mention')) {
    link.setAttribute('aria-current', signaturePaths.includes(link.dataset.path));
  }
}

function setSignaturePaths(paths) {
  if (!signaturePaths.length && !paths.length) return;
  signaturePaths = paths;
  signatureRoutes = null;
  typeLabels.hidden = !paths.length;
  typeLabels.replaceChildren();
  const old = $('.type-trace');
  if (old) {
    old.closest('button').removeAttribute('aria-description');
    old.remove();
  }
  if (paths.length) {
    const [path] = paths;
    const role = signatureTypes.get(currentPin.item.nodeId).peers.get(path);
    const label = paths.length === 1 ? typeRoles[role] + ' · ' + path.split('::').pop()
      : 'Signature · ' + paths.length + ' types';
    const row = currentPin.row.querySelector('.pin-title');
    const note = add(row, 'span', label, 'impl-summary type-trace');
    if (paths.length === 1) note.dataset.role = role;
    note.title = paths.map(typeTitle).join(', ');
    currentPin.toggle.ariaDescription = label;
  }
  updateSignatureControls();
  refreshHighlights();
}

// Only calls have arrows. Links from a signature meet the rim of each
// type, even when several of its names refer to the same declaration.
function signatureLine(name, scale, cx, cy, area) {
  let member = members.get(currentPin.item.nodeId);
  while (member?.inside) member = member.inside;
  const wave = member?.wave;
  const target = rings.get(name)?.mini;
  if (!wave || !target?.frame) return;
  const badge = spokeLabel(wave).querySelector('.sigil')?.parentElement;
  if (!badge) return;
  const matrix = world(wave), fn = matrix.multiply(transform(badge));
  const rim = world(target), outline = pen(target.frame);
  const dx = fn.e - rim.e, dy = fn.f - rim.f, length = Math.hypot(dx, dy);
  if (!length) return;

  // Meet the diamond (or the scalloped trait frame) along this ray.
  // Self may be the frame around the selected method itself.
  const x = dx / length, y = dy / length;
  let low = 0, high = 125;
  for (let i = 0; i < 10; i++) {
    const r = (low + high) / 2;
    if (probe.isPointInPath(outline, x * r, y * r)) low = r;
    else high = r;
  }
  const radius = low * rim.a;
  const side = length < radius ? -1 : 1;
  const gap = wave.diameter * matrix.a * .54;
  const distance = Math.abs(length - radius) - gap;
  if (distance <= 0) return;

  // Try both sides of the direct route. A bend through an unrelated
  // name or circle could make it look like a second destination.
  const avoid = [];
  for (const host of new Set([target.host, wave.ring, wave.ring.mini?.host])) {
    for (const other of host?.children || []) {
      if (other === target || other === wave.ring.mini) continue;
      const {a, e, f} = world(other);
      avoid.push([e, f, a * other.radius]);
    }
    for (const mark of host?.free || []) {
      if (mark.wave === wave) continue;
      const symbol = mark.wave.label?.querySelector('.sigil');
      if (!symbol) continue;
      const pos = world(mark.wave), centre = pos.multiply(transform(symbol.parentElement));
      avoid.push([centre.e, centre.f, mark.wave.diameter * pos.a * .57]);
    }
  }
  const start = length - side * gap, mid = (start + radius) / 2;
  // The extremum of a quadratic falls at (a-b)/(a-2b+c).
  // Keep the bend in the same view that framed its two ends.
  function fits(a, b, c, centre, min, max) {
    const t = (a - b) / (a - 2*b + c);
    if (!(t > 0 && t < 1)) return true;
    const pixel = centre + (a + t * (b - a)) * scale;
    return pixel >= min + 8 && pixel <= max - 8;
  }
  let path, fewest = Infinity;
  probe.save();
  const x0 = rim.e + x * start, x1 = rim.e + x * radius;
  const y0 = rim.f + y * start, y1 = rim.f + y * radius;
  for (const amount of [.22, -.22, .5, -.5, .94, -.94, 0]) {
    const bend = distance * amount;
    const u = rim.e + x * mid - y * bend, v = rim.f + y * mid + x * bend;
    if (amount && (!fits(x0, u, x1, cx, 0, area.right) || !fits(y0, v, y1, cy, area.top, area.bottom))) continue;
    const trial = new Path2D();
    trial.moveTo(x0, y0);
    trial.quadraticCurveTo(u, v, x1, y1);
    let hits = 0;
    for (const [e, f, r] of avoid) {
      probe.lineWidth = 2 * r;
      if (probe.isPointInStroke(trial, e, f)) hits++;
    }
    if (hits < fewest) { path = trial; fewest = hits }
    if (!hits) break;
  }

  probe.restore();
  const role = signatureTypes.get(currentPin.item.nodeId).peers.get(name);
  return {name, role, path, target, outline, radius, distance, gap, fn, rim, dy};
}

// A function and several of its types may occupy the same few pixels
// on a workspace map. Zoom to that group from one label instead of
// stacking buttons on top of one another.
function endpointLabel(item, role) {
  const source = item === currentPin.item;
  const title = source ? currentPin.title : item;
  const label = add(typeLabels, 'button', '', 'type-end');
  add(label, 'span', title.split('::').pop() + (source ? '()' : ''));
  if (role) label.dataset.role = role;
  label.title = 'Zoom to ' + title;
  label.onclick = () => followSelection(item);
  return label;
}

function placeNames(scale, cx, cy, {right, top: start, bottom}) {
  const placed = [];
  function position(label, point, above) {
    const x = cx + point.e * scale, y = cy + point.f * scale;
    if (x < 0 || x > right || y < start || y > bottom) {
      label.hidden = true;
      return;
    }
    label.hidden = false;
    const w = label.offsetWidth, h = label.offsetHeight;
    const left = Math.max(6, Math.min(right - w - 6, x - w / 2));
    for (const top of above ? [y - h, y] : [y, y - h]) {
      if (top < start || top + h > bottom) continue;
      if (placed.some(b => left < b.right + 3 && left + w > b.left - 3 &&
          top < b.bottom + 3 && top + h > b.top - 3)) continue;
      label.style.left = left + 'px';
      label.style.top = top + 'px';
      placed.push({left, top, right: left + w, bottom: top + h});
      return;
    }
    label.hidden = true;
  }
  const source = signatureRoutes.find(r => r.gap * scale < 6 && r.distance * scale > 48);
  let origin = typeLabels.querySelector('.origin');
  if (source) {
    if (!origin) {
      origin = endpointLabel(currentPin.item);
      origin.classList.add('origin');
      add(origin, 'small', '');
    }
    const near = signatureRoutes.filter(r => r.distance * scale <= 48 && r.radius * scale < 32).map(r => r.name);
    origin.lastChild.textContent = near.length ? '+' + near.length + (near.length === 1 ? ' type' : ' types') : '';
    origin.title = 'Zoom to ' + [currentPin.title, ...near].join(', ');
    origin.onclick = () => near.length ? followSignature(near) : followSelection(currentPin.item);
    position(origin, source.fn, source.dy < 0);
  } else if (origin) origin.hidden = true;

  for (const route of signatureRoutes) {
    if (route.radius * scale < 60 && route.distance * scale > 48) {
      route.label ??= endpointLabel(route.name, route.role);
      position(route.label, route.rim, route.dy >= 0);
    } else if (route.label) route.label.hidden = true;
  }
}

function traceSignature(ctx, scale, cx, cy) {
  const area = selectionArea();
  signatureRoutes ??= signaturePaths.map(name => signatureLine(name, scale, cx, cy, area)).filter(Boolean);
  const style = getComputedStyle(root);
  const colours = [null, style.getPropertyValue('--in'), style.getPropertyValue('--out'), style.getPropertyValue('--accent')];
  const frame = new Path2D();
  for (const {target, outline, rim} of signatureRoutes) {
    if (!target.omit && !target.host.hidden) frame.addPath(outline, rim);
  }
  ctx.save();
  ctx.globalCompositeOperation = 'destination-out';
  ctx.fill(frame);
  ctx.globalCompositeOperation = 'source-over';
  ctx.lineCap = 'round';
  ctx.lineWidth = 4 / scale;
  ctx.strokeStyle = paper;
  for (const line of signatureRoutes) ctx.stroke(line.path);
  ctx.lineWidth = 1.7 / scale;
  for (const {role, path, distance} of signatureRoutes) {
    ctx.strokeStyle = colours[role];
    const unit = Math.min(1 / scale, distance / 33);
    ctx.setLineDash([6 * unit, 5 * unit]);
    ctx.stroke(path);
  }
  ctx.restore();
  placeNames(scale, cx, cy, area);
}
