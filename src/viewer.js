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
  type.label = type.visibility ? type.visibility + ' ' + type.kind : type.kind;
  const owner = types.get(type.declaration);
  if (owner) (owner.elsewhere ??= []).push(path);
  // Keep these links separate from calls. An impl can live in another
  // module, or have no methods at all. Count each implementing type once.
  for (const name of type.traits || []) {
    const trait = types.get(name);
    if (!trait) continue;
    (type.peers ??= new Set()).add(name);
    if (owner) (owner.peers ??= new Set()).add(name);
    (trait.peers ??= new Set()).add(owner ? type.declaration : path);
  }
}

function implSummary(path) {
  const type = types.get(path);
  if (!type?.peers) return '';
  const trait = type.kind === 'trait', count = type.peers.size;
  const names = count <= 2 ? [...type.peers].map(p => p.split('::').pop()) : [];
  const labels = names.length && names[0] !== names[1] ? names.join(', ')
    : count + (trait ? ' types' : ' traits');
  return (trait ? 'Implemented by ' : 'Implements ') + labels;
}

function typeTitle(path) {
  const type = types.get(path);
  if (!type) return path;
  return type.label + ' ' + path;
}
// The root has no parent. Both the search results and the small maps
// use the same addresses, even when several modules share one circle.
const regions = [{heading: $('h1 em').textContent, kind: 'overview'}];
const byPath = new Map(), topLevel = new Map();
for (const [parent, path] of atlas?.regions || []) {
  const name = path.split('::').pop();
  const kind = types.has(path) ? 'type' : 'module';
  const region = {id: regions.length, path, name, parent, heading: atlas.prefix + path, kind};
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
const marks = new Map(), scopes = new Map(), rings = new Map();
const caption = $('#caption');
const linesByPair = new Map();
let art, links, large, frame, outer;
const targets = [];
let request = 0;
let x = 0, y = 0, zoom = 1;
// Zoom to traces frames more than the pin itself. Keep that choice for export and Back.
let showingTraces = false;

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
    // An --item sheet and its outer circle can have the same heading.
    // Link to the nearest ancestor and never make a name its own parent.
    const heading = regions[id].heading;
    if (heading !== name && !ancestors.has(heading)) ancestors.set(heading, id);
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
  revealHeading();
}

// Long paths can wrap beyond the two visible lines, including on rotation.
function revealHeading() {
  const title = $('h1 em');
  title.scrollTop = title.scrollHeight;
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
  mountKey();
  links = [...art.querySelectorAll('[data-from]')];
  mountHeading(regions[0]);
  $('#type-key').hidden = !regions.some(r => r.kind === 'type');
  // Dotted outlines need frames at both ends, even on a map that also
  // groups some methods into bands.
  $('#impl-key').hidden = !regions.some(({path}) => {
    const peers = types.get(path)?.peers;
    return peers && [...peers].some(peer => byPath.has(peer));
  });
  $('#signature-help').hidden = !signatureTypes.size;
  $('#type-shortcut').hidden = !types.size;
  $('#map-key').hidden = !atlas;
  // The legend also describes circles whose detail is still compressed.
  const expanded = atlas?.expanded;
  const hasMethods = expanded && atlas.nodes.some(([, id]) => regions[id].kind === 'type');
  $('#ticks-key').hidden = $('#weave-key').hidden = expanded && !hasMethods;
  $('#spokes-key').hidden = !hasMethods;
  $('#module-band-key').hidden = true;
  $('#inset-key').hidden = !expanded || !atlas.nodes.some(([, id], i) =>
    !emptyModules.has(i) && regions[id].kind !== 'type');
  const cargo = art.querySelector('.crate-frame');
  $('#crate-key').hidden = !cargo;
  $('#guide-title').textContent = atlas ? 'Reading a constellation' : 'Reading a call chart';
  $('#chart-key').hidden = !!atlas;
  $('#up-key').hidden = true;
  const prompt = cargo ? 'Select a crate' : atlas && regions[1]?.kind !== 'type' ? 'Select a module' : 'Select a name';
  trace.replaceChildren(new Option(prompt, ''));
  trace.setAttribute('aria-label', prompt);
  // The same name can appear in several bands.
  const subjects = atlas ? '[data-functions] > [data-kind]' : '[data-kind]';
  for (const element of art.querySelectorAll(subjects)) {
    const name = element.querySelector('title').textContent;
    const address = atlas && topLevel.get(name);
    const label = address?.path ?? name;
    if (!marks.has(label)) {
      marks.set(label, []);
      trace.add(traceOption(label, element));
    }
    if (element.dataset.kind === 'scope') {
      scopes.set(label, label + '::');
      // A focused chart can index types with no band of their own.
      if (types.has(label)) $('#type-band-key').hidden = false;
    }
    if (element.dataset.kind === 'file') scopes.set(label, '');

    marks.get(label).push(element);
    if (atlas) mountRing(element, address);
    else {
      element.region = element.querySelector(':scope > .region');
      element.inverse = world(element).inverse();
      targets.push(element);
    }
  }
  trace.disabled = !marks.size;
  if (trace.disabled) trace.options[0].textContent = 'No functions here';
  // Give hover previews a longer delay on busy maps.
  large = (atlas ? members.size : waves.length) >= 250;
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

function mountRing(element, address, mini) {
  const label = address.path;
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
  ring.frame = framePath(element);
  ring.unit = ring.position.a / world(element).a;
  ring.radius = element.dataset.radius / ring.unit;
  ring.bezel = ring.chart.querySelector(':scope > .bezel');
  ring.heading = ring.chart.querySelector(':scope > .inscription');
  ring.name = ring.heading.querySelector('text');
  ring.name.em = +ring.name.getAttribute('font-size');
  const inset = ring.chart.querySelector('.inset');
  if (inset) {
    ring.map = world(inset);
    ring.labels = [];
    return mountInset(ring);
  }
  ring.labels = [...ring.chart.querySelectorAll(':scope [data-kind] text')];
  for (const text of ring.labels) text.em = +text.getAttribute('font-size');
  for (const arc of ring.chart.querySelectorAll('[data-kind="owner"] .region')) {
    // In --view calls a type can be a band on its module's dial.
    const owner = arc.parentElement;
    const name = arc.dataset.owner = owner.firstElementChild.textContent;
    owner.region = arc;
    owner.ring = ring;
    if (!marks.has(name)) marks.set(name, []);
    marks.get(name).push(owner);
    ring.bands.push(arc);
  }
  if (ring.bands.length) $('#type-band-key').hidden = false;
  ring.expansions = [...ring.chart.querySelectorAll('[data-detail]')];
  ring.waves = [...element.querySelectorAll('[data-wave]')];
  ring.chart.disk = ring;
  ring.summary = [...ring.chart.children].filter(el =>
    !el.matches('use, [data-trace], [data-port], [data-kind="member"], [data-kind="empty"]'));
  // A child with no functions still has an angle in reading order.
  ring.slots = Array.from(ring.chart.querySelectorAll(':scope > :is([data-kind="member"], [data-kind="empty"])'),
    slot => slot.querySelector('.region'));
  // Type declarations without methods follow the spokes.
  ring.slots.length += ring.chart.querySelectorAll('.vacant').length;
  ring.halfWidth = 500 * Math.sin(Math.PI / Math.max(1, ring.slots.length)) + 2;
  for (const wave of ring.waves) {
    wave.ring = ring;
    wave.parentElement.wave = wave;
  }
  for (const port of element.querySelectorAll('[data-port]')) {
    port.ring = ring;
    const guide = port.guide = port.querySelector('[stroke-opacity]');
    if (guide) guide.strength = +guide.getAttribute('stroke-opacity');
    ports.set(port.dataset.port, port);
  }
  for (const arc of element.querySelectorAll('path.region')) {
    const name = arc.parentElement.firstElementChild.textContent;
    const kind = arc.parentElement.dataset.kind;
    if (kind === 'owner') continue;
    if (kind !== 'member' && kind !== 'empty') ring.bands.push(arc);
    arc.dataset.child = name;
    if (kind === 'member') {
      arc.wave = arc.parentElement.querySelector('[data-wave]');
      registerMember(ring, arc, ids.get(name));
    } else if (kind !== 'empty') {
      ring.arcs.push(arc);
      $('#module-band-key').hidden = false;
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
  const filter = list.querySelector('details[open] .refine');
  return {selections, active: [...pins.values()].indexOf(currentPin),
    view: {x, y, zoom, framedId, showingTraces, signaturePaths, fitScale: camera().fitScale, expanded: !relations.hidden,
      filter: filter?.snapshot(),
      sections: [...list.querySelectorAll('details')].map(d => d.open),
      focus: document.activeElement?.byKeyboard ? detailControls().indexOf(document.activeElement) : -1,
      scroll: relations.scrollTop, folded: pinList.hidden}};
}

window.onpopstate = ({state}) => {
  if (!art) return;
  // Following a fragment in an already open map has no saved bookmark.
  if (!state?.view) return visit(linkedModule(), {record: false});
  ++request;
  const {view, selections, active} = state;
  pin('');
  ({x, y, zoom, framedId = 0} = view);
  reframe(view.fitScale);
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
  activate(current || [...pins.values()].at(-1), view);
  if (pins.size > 3) foldPile(view.folded && !detailsOpen);
  updateLocation();
};
$('#up').onclick = () => visit(regions[locationId].parent || 0);
$('#home').onclick = () => visit(0);
