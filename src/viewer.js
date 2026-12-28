'use strict';
const $ = selector => document.querySelector(selector);
const stage = $('main'), root = document.documentElement;
const trace = $('#trace'), panel = $('aside'), list = $('aside section');
const relations = $('#relations');
const cover = $('#drawing').textContent;
const plate = $('#print-plate');
const sheet = $('#sheet'), detail = $('#detail'), overlay = $('#focus');
const atlas = $('#index') && JSON.parse($('#index').textContent);
const types = new Map(Object.entries(JSON.parse($('#types')?.textContent || '{}')));
for (const [path, type] of types) {
  const owner = types.get(type.declaration);
  if (owner) (owner.elsewhere ??= []).push(path);
}
// The root has no parent. Both the search results and the small maps
// use the same addresses, even when several modules share one circle.
const regions = [{heading: $('h1 em').textContent, kind: 'overview'}];
const byPath = new Map(), topLevel = new Map();
for (const [parent, path] of atlas?.regions || []) {
  const name = path.split('::').pop();
  const region = {id: regions.length, path, name, parent, heading: atlas.prefix + path, kind: 'module'};
  regions.push(region);
  byPath.set(path, region);
  if (!parent) topLevel.set(name, region);
}
const ids = new Map(atlas?.nodes.map(([name], id) => [name, id]));
const chartSignatures = new Map(JSON.parse($('#signatures')?.textContent || '[]'));
function signature(name) {
  return atlas ? atlas.nodes[ids.get(name)]?.[2] : chartSignatures.get(name);
}
const emptyModules = new Set(atlas?.empty);
const members = new Map(), ports = new Map();
const marks = new Map(), scopes = new Set(), rings = new Map();
const caption = $('#caption');
const linesByPair = new Map();
let art, graph, links, large, frame, outer;
const targets = [];
let request = 0;
let x = 0, y = 0, zoom = 1, maxZoom = 24;

// Keep the full SVG for download. Parsing thousands of invisible labels
// and their sigils would cost more than everything else on the map.
function drawing(xml) {
  const details = [];
  const small = xml.replace(/<!--spoke-->([\s\S]*?)<!--\/spoke-->/g, (_, detail) => {
    details.push(detail);
    return '';
  }).replace(/>\n</g, '><');
  const svg = new DOMParser().parseFromString(small, 'image/svg+xml').documentElement;
  if (svg.localName !== 'svg') throw Error('Invalid drawing');
  const waves = svg.querySelectorAll('[data-wave]');
  for (const [i, wave] of waves.entries()) {
    wave.detail = details[i];
    wave.em = Number(wave.dataset.wave);
    wave.diameter = Number(wave.dataset.badge);
  }
  return {svg, waves};
}

// The root of the drawing can be a module inside a crate.
function mountHeading(region) {
  const title = $('h1 em'), name = region.heading;
  document.title = 'Arcanum · ' + name;
  title.replaceChildren();
  title.classList.toggle('long', name.length > 30);
  title.title = name;
  const ancestors = new Map();
  for (let id = region.parent; id != null; id = regions[id].parent) {
    ancestors.set(regions[id].heading, id);
  }

  let path = '';
  for (const part of name.split('::')) {
    if (path) {
      title.append('::', document.createElement('wbr'));
      path += '::';
    }
    path += part;
    const id = ancestors.get(path);
    if (id == null) {
      title.append(part);
      continue;
    }
    const button = add(title, 'button', part, 'crumb');
    button.title = 'Up to ' + path;
    button.setAttribute('aria-label', button.title);
    button.onclick = () => visit(id);
  }
}

// The key belongs to the paper in SVG and to the controls on screen.
// Reuse the same symbols and live lettering at a fixed size in the corner.
function mountKey() {
  const key = art.querySelector('.map-key');
  $('#key').replaceChildren();
  if (!key) return;
  key.parentElement.omit = true;
  $('#key').append(inPalette(key.cloneNode(true)));
}

function mount({svg, waves}) {
  art = svg;
  const box = art.viewBox.baseVal;
  sheet.setAttribute('aria-label', art.firstElementChild.textContent);
  frame = {width: box.width, height: box.height};
  mountHeading(regions[0]);
  mountKey();
  graph = !art.querySelector('.syntax');
  links = [...art.querySelectorAll('[data-from]')];
  $('#find').hidden = !graph && !types.size;
  $('#type-key').hidden = !types.size;
  $('#map-key').hidden = !atlas;
  const cargo = art.querySelector('.crate-frame');
  $('#crate-key').hidden = !cargo;
  $('#inset-key').hidden = !art.querySelector('[data-mini]');
  $('#guide-title').textContent = atlas ? 'Reading a constellation' :
    graph ? 'Reading a call chart' : 'Reading an item';
  $('#chart-key').hidden = !graph || !!atlas;
  $('#call-key').hidden = !graph;
  $('#syntax-key').hidden = graph;
  $('#up-key').hidden = true;
  const prompt = cargo ? 'Select a crate' : atlas ? 'Select a module' : graph ? 'Select a name' : 'Highlight a name';
  trace.replaceChildren(new Option(prompt, ''));
  trace.setAttribute('aria-label', prompt);
  trace.title = graph ? 'Select without moving the map' : 'Highlight matching inscriptions';
  // The same name can appear in several bands.
  const subjects = atlas ? '[data-functions] > [data-kind]' : '[data-kind]';
  for (const element of art.querySelectorAll(subjects)) {
    const label = element.querySelector('title').textContent;
    if (!marks.has(label)) {
      marks.set(label, []);
      trace.add(new Option(label + ' · ' + element.dataset.kind, label));
    }
    if (element.dataset.kind === 'scope') scopes.add(label);

    marks.get(label).push(element);
    if (atlas) mountRing(element, label);
    else {
      element.region = element.querySelector(':scope > .region');
      if (!graph && element.region) {
        const count = element.querySelector('desc')?.textContent;
        element.title = [label, element.dataset.kind, count].filter(Boolean).join(' · ');
      }
      element.inverse = world(element).inverse();
      targets.push(element);
    }
  }
  trace.disabled = !marks.size;
  if (trace.disabled) trace.options[0].textContent = 'No functions here';
  // The gesture thresholds include the short strokes on a child map.
  const count = atlas ? members.size : waves.length;
  large = count >= 250;
  maxZoom = Math.max(24, count);
  if (atlas) {
    for (const link of links) {
      link.pairs = [...link.querySelectorAll('[data-trace]')];
    }
    indexCalls(art);
    const outside = links.flatMap(link => link.pairs);
    if (outside.length) outer = {index: traceIndex(outside)};
  }
  fit();
}

function mountRing(element, label, mini) {
  const address = mini ? mini.address : topLevel.get(label);
  const ring = {id: address.id, label, element, mini, arcs: [], members: [], traces: [], bands: [],
    hidden: true, active: false};
  address.ring = ring;
  address.kind = element.dataset.kind;
  rings.set(label, ring);
  ring.chart = element.querySelector(':scope > g[transform]');
  if (mini) {
    mini.full = ring;
    mini.gain = .2 / transform(ring.chart).a;
    element.placement = world(mini).scale(mini.gain);
    marks.set(label, [element]);
  }
  element.module = ring;
  ring.position = world(ring.chart);
  ring.frame = element.querySelector(':scope > .crate-frame > path');
  ring.unit = ring.position.a / world(element).a;
  ring.radius = element.dataset.radius / ring.unit;
  ring.bezel = ring.chart.querySelector(':scope > .bezel');
  ring.name = ring.chart.querySelector(':scope > text');
  ring.name.em = +ring.name.getAttribute('font-size');
  if (ring.chart.querySelector('[data-mini]')) return mountInset(ring);
  ring.labels = [...ring.chart.querySelectorAll(':scope [data-kind] text')];
  ring.expansions = [...ring.chart.querySelectorAll('[data-detail]')];
  for (const text of ring.labels) text.em = +text.getAttribute('font-size');
  ring.waves = [...element.querySelectorAll('[data-wave]')];
  ring.chart.disk = ring;
  ring.summary = [...ring.chart.children].filter(el =>
    !el.matches('use, [data-trace], [data-port], [data-kind="member"], [data-kind="empty"]'));
  ring.slots = ring.waves.map(wave => wave.parentElement.querySelector('.region'));
  ring.halfWidth = 500 * Math.sin(Math.PI / ring.slots.length) + 2;
  for (const wave of ring.waves) {
    wave.ring = ring;
    wave.parentElement.wave = wave;
  }
  for (const port of element.querySelectorAll('[data-port]')) {
    port.ring = ring;
    ports.set(port.dataset.port, port);
  }
  for (const arc of element.querySelectorAll('path.region')) {
    const name = arc.parentElement.firstElementChild.textContent;
    const kind = arc.parentElement.dataset.kind;
    if (kind !== 'member' && kind !== 'empty') ring.bands.push(arc);
    if (kind === 'owner') {
      arc.dataset.owner = name;
      continue;
    }
    arc.dataset.child = name;
    if (kind === 'member') {
      arc.wave = arc.parentElement.querySelector('[data-wave]');
      registerMember(ring, arc, ids.get(name));
    } else if (kind !== 'empty') {
      ring.arcs.push(arc);
    }
  }
}

function registerMember(ring, member, id) {
  member.nodeId = id;
  member.ring = ring;
  if (ring.mini) {
    const ray = ring.mini.byId.get(id);
    member.calls = ray.calls;
    ray.inside = member;
  } else {
    member.calls = [];
    members.set(id, member);
  }
  ring.members.push(member);
}

// Each pair belongs to exactly one circle or to the map itself. A wire
// entering that circle from above keeps its identity at every level.
function indexCalls(container, ring) {
  for (const line of container.querySelectorAll('[data-trace]')) {
    const key = line.dataset.trace;
    linesByPair.set(key, line);
    const [a, b] = line.ends = key.split(' ').map(Number);
    const source = members.get(a), target = members.get(b);
    source.calls.push(line);
    if (a !== b) target.calls.push(line);
    if (ring || source.ring === target.ring) {
      line.inner = ring || source.ring;
      line.inner.traces.push(line);
    } else line.link = line.parentElement;
  }
  for (const lead of container.querySelectorAll('[data-lead]')) {
    const line = lead.line = linesByPair.get(lead.dataset.lead);
    (line.leads ??= []).push(lead);
  }
}

// Browser history stores stable identities, never canvas positions or
// SVG nodes that would lose their identity on a different zoom level.
function bookmark() {
  const selections = [...pins.values()].map(({item}) => {
    if (item.ends) return item.ends;
    if (item.dataset?.from) return {from: item.dataset.from, to: item.dataset.to};
    return item.nodeId ?? item;
  });
  return {selections, active: [...pins.values()].indexOf(currentPin),
    view: {x, y, zoom, fitScale: camera().fitScale, expanded: !relations.hidden,
      sections: [...list.querySelectorAll('details')].map(d => d.open),
      scroll: relations.scrollTop, folded: pinList.hidden}};
}

window.onpopstate = ({state}) => {
  const {view, selections = [], active} = state || {};
  pin('');
  if (view) {
    ({x, y, zoom} = view);
    reframe(view.fitScale);
  } else fit();
  let current;
  for (const [i, key] of selections.entries()) {
    const item = key.from ? links.find(l => l.dataset.from === key.from && l.dataset.to === key.to)
      : Array.isArray(key) ? linesByPair.get(key.join(' '))
      : typeof key === 'number' ? visibleMember(key)
      : marks.has(key) && key;
    if (!item) continue;
    const entry = addPin(item);
    if (i === active) current = entry;
  }
  activate(current || [...pins.values()].at(-1), view?.expanded, view);
  if (view?.folded && pins.size > 3) foldPile(true);
  updateLocation();
};
$('#up').onclick = () => visit(regions[locationId].parent || 0);
$('#home').onclick = () => visit(0);
