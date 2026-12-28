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
// layer starts per frame. The next draw can reveal another level.
async function loadNext() {
  for (const ring of queue) {
    if (moving || printing) break;
    if (!ring.hidden) {
      await openInside(ring);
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
  return ring.interior ??= readLayer(ring.id).then(({svg}) => {
    const disks = new Map();
    for (const group of svg.querySelectorAll('[data-functions] > [data-kind]')) {
      disks.set(group.querySelector('title').textContent, group);
    }
    for (const mini of ring.children) {
      const group = disks.get(mini.address.name);
      if (!group) continue;
      mountRing(group, mini.address.path, mini);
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

function setTrace(label) {
  trace.querySelector('[data-current]')?.remove();
  const ring = rings.get(label);
  if (ring?.mini) {
    const option = new Option(label + ' · ' + ring.element.dataset.kind, label);
    option.dataset.current = '';
    trace.add(option);
  }
  trace.value = label;
}

// The map stays in place. The breadcrumb follows the innermost circle
// large enough to be the reader's current subject.
let locationId = 0;
function updateLocation() {
  if (!atlas) return;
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
  if (next === locationId) return;
  locationId = next;
  const region = regions[next];
  mountHeading(region);
  $('#home').hidden = $('#up').hidden = $('#up-key').hidden = !next;
  if (next) $('#up').title = 'Up to ' + regions[region.parent].heading;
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

function centerView(e, f, scale, dy = 0) {
  zoom = scale / camera().fitScale;
  maxZoom = Math.max(maxZoom, zoom * 2);
  x = -e * scale;
  y = -f * scale + dy;
  settle();
}

// Only explicit navigation gets a history entry.
function remember(previous) {
  history.replaceState(previous, '');
  history.pushState(bookmark(), '');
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

function frameSelection(waves, lines = [], disks = []) {
  const {left, top, right, bottom} = traceBounds(waves, lines, disks);
  if (!Number.isFinite(left)) return fit();
  const box = stage.getBoundingClientRect();
  const start = Math.max(box.top, $('header').getBoundingClientRect().bottom, $('h1 em').getBoundingClientRect().bottom);
  const end = Math.min(box.bottom, $('footer').getBoundingClientRect().top,
    $('#legend').getBoundingClientRect().top, panel.hidden ? Infinity : $('#pins').getBoundingClientRect().top);
  const height = Math.max(1, end - start);
  let scale = .86 * Math.min(box.width / (right - left), height / (bottom - top));
  if (!lines.length && !disks.length && waves.length === 1 && waves[0]) {
    // Read one name with its sigil and a few neighbouring spokes. On
    // very dense dials keep the lettering above the bar threshold.
    const [wave] = waves, unit = world(wave).a;
    const detail = Math.max(24 / wave.em, Math.min(box.width, height) / 240);
    scale = Math.max(12 / wave.em / unit, Math.min(scale, detail / unit));
  }
  centerView((left + right) / 2, (top + bottom) / 2, scale, (start + end - innerHeight) / 2);
}

// Load only the endpoints needed for framing. A whole module or a
// connection between two modules already has its complete outline.
async function selectionParts(items, end) {
  const nodes = new Set(), lines = [], disks = new Set();
  const waves = [];
  for (const item of items) {
    if (item.pairs) {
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
    else if (atlas) disks.add(rings.get(item));
    else for (const [name, subjects] of marks) {
      if (!includes(item, name)) continue;
      for (const subject of subjects) {
        const wave = subject.querySelector('[data-wave]');
        if (wave) waves.push(wave);
        else if (+subject.dataset.radius) {
          // The centre of a syntax seal has a sigil but no spoke.
          disks.add({position: world(subject), radius: +subject.dataset.radius});
        }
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

async function showSelections(items, end, previous = bookmark()) {
  const token = ++request;
  const {waves, lines, disks} = await selectionParts(items, end);
  if (token !== request) return;
  foldDetails();
  frameSelection(waves, lines, disks);
  focusSelection();
  remember(previous);
}

async function visit(id, node, keep = false) {
  if (id == null) return;
  const token = ++request;
  const previous = bookmark();
  const ring = id && await circleAt(id);
  if (token !== request) return;
  if (keep) foldDetails();
  else pin('');
  if (!ring) fit();
  else {
    const mark = node != null && ring.members.find(m => m.nodeId === node);
    // Small child modules share a dial. Their names in Find and in
    // the panel frame just their own spokes on that dial.
    const band = !mark && ring.id !== id && ring.members
      .filter(m => m.wave && regionPath(atlas.nodes[m.nodeId][1]).includes(regions[id]))
      .map(m => m.wave);
    if (mark?.wave) {
      frameSelection([mark.wave]);
      pin(mark);
      focusSelection();
    } else if (band?.length) {
      frameSelection(band);
    } else {
      const {width, height} = stage.getBoundingClientRect();
      const {e, f, a} = ring.position;
      centerView(e, f, .89 * Math.min(width, height) / (2 * ring.radius * a));
    }
  }
  remember(previous);
}
