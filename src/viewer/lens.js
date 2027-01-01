// A miniature and its full-size circle share the same origin and rim.
// Expand just the artwork inside it. The surrounding calls, their hit
// areas and the camera stay in the original map's coordinate system.
const queue = new Set();
function scheduleDetail(ring) {
  if (ring.interior) return;
  if (!queue.size) requestAnimationFrame(loadNext);
  queue.add(ring);
}

// Keep the current circle in the queue while decoding. At most one
// layer starts per frame. A fast zoom can cross several levels. Check
// what's visible again before repainting so they appear together.
async function loadNext() {
  for (const ring of queue) {
    if (moving || printing) break;
    if (!ring.hidden) {
      await openInside(ring);
      if (queue.size === 1 && !moving && !printing) reveal(snapshot.view, snapshot.margin);
      if (queue.size > 1) await new Promise(requestAnimationFrame);
    }
    queue.delete(ring);
  }
  // A gesture or print may interrupt the queue. Recheck visibility
  // when the camera settles rather than finishing the old viewport.
  queue.clear();
  snapshot.key = '';
  if (!moving && !printing) draw();
}

function openInside(ring) {
  if (!ring.children.length) return;
  return ring.interior ??= readLayer(ring.id).then(({svg}) => {
    const disks = new Map();
    for (const group of svg.querySelectorAll('[data-functions] > [data-kind]')) {
      disks.set(group.querySelector('title').textContent, group);
    }
    for (const mini of ring.children) {
      const group = disks.get(mini.address.name);
      if (!group) continue;
      mountRing(group, mini.address, mini);
      indexCalls(group, mini.full);
    }
  }).catch(error => {
    console.warn('Could not load ' + ring.label, error);
  });
}

async function readLayer(id) {
  const data = $('#layer-' + id).textContent;
  const bytes = Uint8Array.from(atob(data), c => c.charCodeAt(0));
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate'));
  return drawing(await new Response(stream).text());
}

function visibleMember(id) {
  let member = members.get(id);
  while (member?.inside?.ring.active) member = member.inside;
  return member;
}

function traceOption(label, element) {
  const kind = types.get(label)?.kind ?? element.dataset.kind;
  return new Option(label + ' · ' + kind, label);
}

function setTrace(label) {
  trace.querySelector('[data-current]')?.remove();
  const ring = rings.get(label);
  if (ring?.mini || (atlas && label && !ring)) {
    const option = traceOption(label, marks.get(label)[0]);
    option.dataset.current = '';
    trace.add(option);
  }
  trace.value = label;
}

// The map stays in place. The breadcrumb follows the innermost circle
// large enough to be the reader's current subject.
let locationId = 0, framedId = 0;
function centredModule() {
  // A module and its only type share a centre. Honour the circle the
  // reader chose until they move, including while its detail loads.
  if (framedId) return framedId;
  // A large circle can cover the centre even in the fitted overview.
  if (zoom === 1 && !x && !y) return 0;
  const size = Math.min(innerWidth, innerHeight) * .24;
  let next = 0;
  for (const ring of rings.values()) {
    if (ring.hidden) continue;
    const {a, e, f} = ring.screen;
    if (a * 500 >= size && Math.hypot(e - innerWidth / 2, f - innerHeight / 2) <= 500 * a) {
      // A long call can bend around a third module under the centre
      // of the viewport. It isn't a parent of either endpoint.
      const ends = currentPin?.local?.ends;
      if (ends && !ends.some(id =>
        ring.mini ? ring.mini.byId.has(id) : members.get(id)?.ring === ring)) continue;
      next = ring.id;
    }
  }
  return next;
}

function updateLocation() {
  if (!atlas) return;
  const next = centredModule();
  if (next === locationId) return;
  locationId = next;
  const region = regions[next];
  $('#home').hidden = !next;
  $('#up').hidden = $('#up-key').hidden = !next || region.heading === regions[0].heading;
  if (next) $('#up').title = 'Up to ' + regions[region.parent].heading;
  mountHeading(region);
}

function regionPath(id) {
  const path = [];
  for (let i = id; i; i = regions[i].parent) path.push(regions[i]);
  return path.reverse();
}

// Follow the containment path, decoding each missing interior once.
// A skipped ancestor or a band shares its nearest enclosing circle.
async function circleAt(id) {
  let ring;
  for (const region of regionPath(id)) {
    if (!region.ring && ring?.children) await openInside(ring);
    if (region.ring) ring = region.ring;
  }
  return ring;
}

// On a single chart the spokes already exist. On a project map follow
// only the ancestors of this function, even if the camera is far away.
async function functionWave(id) {
  if (!atlas) return marks.get(id)?.[0]?.querySelector('[data-wave]');
  const ring = await circleAt(atlas.nodes[id][1]);
  return ring?.members.find(m => m.nodeId === id)?.wave;
}

function centerView(e, f, scale, {dx = 0, dy = 0, region = 0} = {}) {
  framedId = region;
  zoom = scale / camera().fitScale;
  x = dx - e * scale;
  y = dy - f * scale;
  paint();
}

// Share the path on this map. Numeric layer IDs and camera coordinates
// are local to a particular drawing and screen.
function moduleUrl(id) {
  const base = location.href.split('#')[0];
  if (!id) return base;
  const path = encodeURIComponent(regions[id].path).replaceAll('%3A', ':');
  return base + (regions[id].kind === 'type' ? '#type=' : '#module=') + path;
}

function linkedModule() {
  const params = new URLSearchParams(location.hash.slice(1));
  return byPath.get(params.get('module') || params.get('type'))?.id || 0;
}

// Only explicit navigation gets a history entry.
function remember(previous, id = locationId) {
  history.replaceState(previous, '');
  history.pushState(bookmark(), '', atlas ? moduleUrl(id) : location.href);
}

// Include the bends between circles, every rim crossing, and the two
// function labels. The result is independent of the starting zoom.
function traceBounds(waves, lines, disks) {
  let left = Infinity, top = Infinity, right = -Infinity, bottom = -Infinity;
  function include(path, pad = 0, badge) {
    const {a, e, f} = world(path);
    function span(x1, y1, x2, y2) {
      left = Math.min(left, e + (x1 - pad) * a);
      top = Math.min(top, f + (y1 - pad) * a);
      right = Math.max(right, e + (x2 + pad) * a);
      bottom = Math.max(bottom, f + (y2 + pad) * a);
    }
    pathBounds(path, span);
    if (badge) span(badge.e, badge.f, badge.e, badge.f);
  }
  for (const ring of disks) {
    const {a, e, f} = ring.position, r = a * ring.radius;
    left = Math.min(left, e - r);
    top = Math.min(top, f - r);
    right = Math.max(right, e + r);
    bottom = Math.max(bottom, f + r);
  }
  for (const line of lines) {
    include(line.lastElementChild);
    for (const lead of line.leads || []) include(lead.lastElementChild);
  }
  for (const wave of waves) {
    if (!wave) continue;
    const badge = spokeLabel(wave).querySelector('.sigil');
    include(wave, Math.max(wave.diameter / 2, wave.em), badge && transform(badge.parentElement));
  }
  return {left, top, right, bottom};
}

// Frame the endpoints and bend their lines in the same clear space.
// Even on a phone, turning sideways can leave more room beside the
// details than above them.
function selectionArea() {
  const box = stage.getBoundingClientRect();
  const top = Math.max(box.top, $('header').getBoundingClientRect().bottom, $('h1 em').getBoundingClientRect().bottom);
  const bottom = Math.min(box.bottom, $('footer').getBoundingClientRect().top, $('#legend').getBoundingClientRect().top);
  const pins = $('#pins').getBoundingClientRect();
  if (relations.hidden) return {right: box.right, top, bottom: panel.hidden ? bottom : Math.min(bottom, pins.top)};
  const details = relations.getBoundingClientRect();
  const right = Math.min(details.left, pins.left) - 8;
  if (right > details.top - top) return {right, top, bottom};
  return {right: box.right, top, bottom: Math.min(bottom, details.top)};
}

function frameSelection(waves, lines = [], disks = []) {
  const {left, top, right, bottom} = traceBounds(waves, lines, disks);
  if (!Number.isFinite(left)) return fit();
  const {right: width, top: start, bottom: end} = selectionArea();
  const height = Math.max(1, end - start);
  const fill = .86;
  let scale = fill * Math.min(width / (right - left), height / (bottom - top));
  let cx = (left + right) / 2, cy = (top + bottom) / 2;
  let region = disks.length === 1 && !waves.length && !lines.length ? disks[0].id : 0;
  const [first] = waves;
  if (first && !disks.length && waves.every(w => w && w.ring === first.ring) &&
      lines.every(line => line.inner === first.ring)) {
    // A name, a band or a short call (even a recursive loop) can take
    // up very little of a dial. Keep the rim when the names are readable.
    const {a, e, f} = world(first);
    const radius = first.ring?.radius ?? 450;
    const whole = Math.min(width, height) / (2 * radius * a);
    const em = waves.reduce((size, w) => Math.max(size, w.em), 0) * a;
    // As the lettering fades at ring scale, ease towards the chosen
    // spoke and raise the target size from 12 to 18 screen pixels.
    const readable = nameOpacity(whole * em);
    scale = Math.min(scale, Math.max(fill * whole, (18 - 6 * readable) / em));
    if (waves.length === 1 && !lines.length) {
      // In a sparse module a sigil can already fill most of the circle.
      // Keep its name readable without losing the neighbouring modules.
      const limit = Math.max(camera().fitScale, 24 / em);
      scale = Math.min(limit, Math.max(scale, 12 / em));
      // A sibling circle can sit under the centre of the viewport.
      region = first.ring?.id ?? 0;
    }
    cx += fill * readable * (e - cx);
    cy += fill * readable * (f - cy);
  }
  centerView(cx, cy, scale, {
    dx: (width - innerWidth) / 2,
    dy: (start + end - innerHeight) / 2,
    region,
  });
}

// Load only the endpoints needed for framing. A whole module or a
// connection between two modules already has its complete outline.
async function selectionParts(items, end) {
  const nodes = new Set(), lines = [], disks = new Set();
  const waves = [];
  for (const item of items) {
    if (item.curves) {
      // Frame the same neighbours and crossings as the selected circle.
      // traceBounds already includes the leads through enclosing circles.
      for (const el of item.related) disks.add(el.module);
      for (const id of item.free) nodes.add(id);
      for (const curve of item.curves) {
        if (curve.pairs) for (const line of curve.pairs) lines.push(line);
        else if (curve.ends) lines.push(curve);
      }
    } else if (item.pairs) {
      disks.add(rings.get(item.dataset.from));
      disks.add(rings.get(item.dataset.to));
      for (const line of item.pairs) lines.push(line);
    } else if (item.ends || item.dataset?.from) {
      const ids = item.ends || [item.dataset.from, item.dataset.to];
      if (end == null) {
        lines.push(item);
        for (const id of ids) nodes.add(id);
      } else nodes.add(ids[end]);
    } else if (item.nodeId != null) nodes.add(item.nodeId);
    else if (atlas) {
      // A signature can mention a type in a region we have never visited.
      disks.add(rings.get(item) || marks.get(item)?.[0].ring || await circleAt(byPath.get(item).id));
    } else for (const [name, subjects] of marks) {
      if (!includes(item, name)) continue;
      for (const subject of subjects) {
        const wave = subject.querySelector('[data-wave]');
        if (wave) waves.push(wave);
      }
    }
  }
  // An entire miniature inside the bounds of the visible paths cannot
  // enlarge the frame. Avoid unpacking hundreds of callers just to check.
  if (atlas && lines.length > 1 && nodes.size) {
    const {left, top, right, bottom} = traceBounds([], lines, disks);
    for (const id of nodes) {
      const mini = members.get(id).mini;
      if (!mini) continue;
      const {a, e, f} = world(mini), r = mini.radius * a;
      if (e - r >= left && e + r <= right && f - r >= top && f + r <= bottom) nodes.delete(id);
    }
  }
  waves.push(...await Promise.all([...nodes].map(functionWave)));
  return {waves, lines, disks: [...disks]};
}

// Zoom changes the framing. Only a new selection or the signature controls
// change which types the reader is following.
async function showSelections(items, {end, previous = bookmark(), traces = false, signature = signaturePaths} = {}) {
  const token = ++request;
  const {waves, lines, disks} = await selectionParts(items, end);
  if (token !== request) return;
  showingTraces = traces;
  setSignaturePaths(signature);
  frameSelection(waves, lines, disks);
  if (!relations.contains(document.activeElement)) focusSelection();
  remember(previous);
}

async function visit(id, {node, keep = false, select = false, record = true} = {}) {
  if (id == null) return;
  const token = ++request;
  const previous = record && bookmark();
  const ring = id && await circleAt(id);
  if (token !== request) return;
  showingTraces = false;
  if (!ring) {
    if (!keep) pin('');
    fit();
  } else {
    const mark = node != null && ring.members.find(m => m.nodeId === node);
    // Small child modules share a dial. Their names in Find and in
    // the panel frame just their own spokes on that dial.
    const band = !mark && ring.id !== id && ring.members
      .filter(m => m.wave && regionPath(atlas.nodes[m.nodeId][1]).includes(regions[id]))
      .map(m => m.wave);
    if (mark?.wave) pin(mark);
    else if (!keep) pin(detailsOpen || select ? ring.label : '');
    if (mark?.wave) frameSelection([mark.wave]);
    else if (band?.length && band.length < ring.members.length) {
      frameSelection(band);
    } else frameSelection([], [], [ring]);
    if (!keep && currentPin) focusSelection();
  }
  if (record) remember(previous, id);
}
