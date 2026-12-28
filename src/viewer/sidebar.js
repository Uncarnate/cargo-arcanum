// Select modules, functions and calls without displacing the map.

function add(parent, tag, text, className = '') {
  const element = document.createElement(tag);
  element.textContent = text;
  element.className = className;
  parent.append(element);
  return element;
}

function writePath(label, name) {
  label.replaceChildren();
  for (const [i, part] of name.split(/(?<=::|_)/).entries()) {
    if (i) label.append(document.createElement('wbr'));
    label.append(part);
  }
}

function button(parent, name, action, note = '') {
  const row = add(parent, 'button', '');
  writePath(add(row, 'span', ''), name);
  if (note) add(row, 'small', note);
  row.onclick = action;
  return row;
}

function route(icon, name, action) {
  const row = button(list, name, action);
  row.className = 'route ' + icon;
  row.prepend($('#' + icon + '-icon').content.cloneNode(true));
}

function zoomButton(parent, name, action, node) {
  const row = button(parent, name, action);
  const icon = $('#map-icon').content.firstElementChild.cloneNode(true);
  row.prepend(icon);
  // Until the two leaves are available the compass fills the same space.
  // A single function and both ends of a call share the map's own artwork.
  if (node != null) functionWave(node).then(wave => {
    if (!row.isConnected) return;
    const sigil = wave && spokeLabel(wave).querySelector('.sigil');
    if (!sigil) return;
    icon.setAttribute('viewBox', '-10 -10 20 20');
    icon.replaceChildren(sigil.cloneNode(true));
  });
  return row;
}

// Keep one identity per call, function or named region. The visible mark
// for a function can change as the map grows, but its node ID never does.
const pins = new Map();
let currentPin, pendingDetails;
const pinList = $('#pin-list'), pile = $('#pile');
zoomButton($('#compare'), 'Show all selected', () => showSelections([...pins.values()].map(p => p.item)));

function describe(item) {
  if (item.ends || item.nodeId != null) {
    const {ends} = item;
    const label = visibleMember(ends ? ends[0] : item.nodeId).ring.label;
    const title = ends ? ends.map(i => atlas.nodes[i][0]).join(' → ') : item.dataset.child;
    return {item, label, title, local: item, build: () => mapDetails(item, label)};
  }
  if (item.dataset?.from) {
    const {from, to} = item.dataset;
    return {item, label: from, title: from + ' → ' + to, group: relationships('', item),
      build: () => linkDetails(item)};
  }
  const title = atlas ? regions[rings.get(item).id].heading : item;
  const group = relationships(item);
  return {item, label: item, title, group, build: () => pinDetails(item, group)};
}

function writeSummary(summary, title) {
  // Leave the function name room first. Long paths shed their ancestors
  // from the left, and each endpoint gets its own line.
  for (const [i, path] of title.split(' → ').entries()) {
    const row = add(summary, 'bdi', i ? ' →\u00a0' : '');
    const name = path.split('::').pop();
    if (path !== name) add(add(row, 'small', ''), 'bdi', path.slice(0, -name.length));
    add(row, 'b', name);
  }
}

function addPin(item) {
  const key = item.nodeId ?? item;
  const pin = describe(item);
  pins.set(key, pin);
  const row = pin.row = $('#pin-row').content.firstElementChild.cloneNode(true);
  const toggle = pin.toggle = row.querySelector('.toggle');
  writeSummary(row.querySelector('.selection'), pin.title);
  toggle.setAttribute('aria-label', 'Selection details for ' + pin.title);
  toggle.title = pin.title;
  toggle.onclick = () => {
    if (currentPin === pin) expandDetails(relations.hidden);
    else activate(pin, true);
  };
  const remove = row.querySelector('.remove');
  remove.setAttribute('aria-label', 'Remove ' + pin.title);
  remove.onclick = () => removePin(key);
  pinList.append(row);
  return pin;
}

function removePin(key) {
  const old = pins.get(key);
  old.row.remove();
  pins.delete(key);
  const keep = currentPin !== old;
  activate(keep ? currentPin : [...pins.values()].at(-1), keep && !relations.hidden);
}

function pin(item, extend = false) {
  if (extend && !item) return;
  if (!extend || !graph) {
    pins.clear();
    pinList.replaceChildren();
  }
  if (!item) return activate(null, false);
  const key = item.nodeId ?? item;
  if (pins.has(key)) return removePin(key);
  const next = addPin(item);
  // Shift-clicking several neighbours in a long list should keep the list
  // open at the same place. On the map each new pin gets its own row.
  activate(extend && !relations.hidden ? currentPin : next, !relations.hidden);
  if (pins.size > 3) foldPile(true);
}

function revealPin() {
  if (!currentPin || pinList.scrollHeight <= pinList.clientHeight) return;
  const area = pinList.getBoundingClientRect();
  const row = currentPin.row.getBoundingClientRect();
  if (row.top < area.top) pinList.scrollTop += row.top - area.top;
  else if (row.bottom > area.bottom) pinList.scrollTop += row.bottom - area.bottom;
}

function foldPile(fold) {
  pinList.hidden = fold;
  $('#show-pins').setAttribute('aria-expanded', !fold);
  if (fold) expandDetails(false);
  else revealPin();
}

$('#show-pins').onclick = () => foldPile(!pinList.hidden);
$('#clear-all').onclick = () => pin('');

// Only build the rows (sometimes thousands of calls) for the open pin.
function activate(next, open, restore) {
  ++request;
  cancelPreview();
  panel.hidden = !graph || !next;
  pile.hidden = pins.size <= 3;
  if (pile.hidden) pinList.hidden = false;
  $('#pin-count').textContent = pins.size + ' selected';
  $('#compare').hidden = pins.size < 2;
  if (currentPin !== next) {
    currentPin?.toggle.setAttribute('aria-expanded', false);
    currentPin = next;
    list.replaceChildren();
    const heading = $('aside h2');
    heading.hidden = false;
    writePath(heading, next?.title || '');
    setTrace(next && !next.local && !next.group?.single ? next.label : '');
    pendingDetails = next?.build;
  }
  expandDetails(!panel.hidden && open, restore);
  activeTrace = next?.local;
  refreshHighlights();
  emphasize();
}

async function expandDetails(open, restore) {
  relations.hidden = !open;
  currentPin?.toggle.setAttribute('aria-expanded', open);
  if (open) revealPin();
  if (open && pendingDetails) {
    const pin = currentPin;
    const ready = pendingDetails();
    pendingDetails = null;
    // A hidden scroller ignores scrollTop. Reset a new list once visible,
    // and preserve the reader's place when reopening that same list.
    relations.scrollTop = 0;
    if (!restore) return;
    // Back can reopen a long list on a miniature. Wait for its inner
    // calls and populate open sections before restoring the offset.
    await ready;
    if (pin !== currentPin) return;
    list.querySelectorAll('details').forEach((details, i) => {
      details.open = restore.sections[i];
      details.ontoggle?.();
    });
    relations.scrollTop = restore.scroll;
  }
}

function foldDetails() {
  if (pile.hidden) expandDetails(false);
  else foldPile(true);
}

// After a jump, Enter opens the details of the item we just visited.
function focusSelection() {
  const target = pinList.hidden ? $('#show-pins') : currentPin?.toggle;
  target?.focus({preventScroll: true});
}

function followSelection(item, extend) {
  if (extend) return pin(item, true);
  const previous = bookmark();
  foldDetails();
  pin(item);
  showSelections([item], null, previous);
}

function follow(name, extend) {
  if (!atlas) return followSelection(name, extend);
  const node = ids.get(name);
  if (extend) pin(visibleMember(node), true);
  else visit(atlas.nodes[node][1], node);
}

async function followCircle(id, extend) {
  if (!extend) return visit(id);
  const token = ++request;
  const ring = id && await circleAt(id);
  if (token !== request) return;
  if (ring && ring.id === id) pin(ring.label, true);
  // A band on a shared dial has no independent circle to pin.
  else visit(id, null, true);
}

function linkDetails(link) {
  if (!atlas) return callDetails(link);
  const {from, to, count} = link.dataset;
  button(list, 'From ' + from, e => pin(from, e.shiftKey), '›');
  button(list, 'To ' + to, e => pin(to, e.shiftKey), '›');
  pairs([...link.pairs], count);
}

function callDetails(line) {
  // The two clickable names already spell out the full print heading.
  $('aside h2').hidden = true;
  const [a, b] = line.ends || [line.dataset.from, line.dataset.to];
  const actions = add(list, 'div', '', 'actions');
  const frame = button(actions, 'Show trace', () => showSelections([line]));
  frame.className = 'show-trace';
  frame.prepend($('#trace-icon').content.cloneNode(true));
  zoomButton(actions, 'Zoom to caller', () => showSelections([line], 0), a).className = 'caller';
  zoomButton(actions, 'Zoom to callee', () => showSelections([line], 1), b).className = 'callee';
  pairs([line], line.dataset.count);
}

function mostSitesFirst(a, b) {
  return b.dataset.count - a.dataset.count;
}

function pairs(lines, count) {
  add(list, 'p', count + (count === '1' ? ' call site' : ' call sites') + ' · Select a function to follow it.');
  for (const line of lines.sort(mostSitesFirst)) {
    const {from, to, count} = line.dataset;
    const [a, b] = line.ends ? line.ends.map(i => atlas.nodes[i][0]) : [from, to];
    const pair = add(list, 'div', '', 'pair');
    button(pair, a, e => follow(a, e.shiftKey));
    button(pair, b, e => follow(b, e.shiftKey), lines.length > 1 && count > 1 ? '×' + count : '');
    if (line.ends) previewRow(pair, line);
  }
}

async function mapDetails(selection, label) {
  const {ends, link} = selection;
  const back = () => route('back', 'Back to ' + label, e => pin(label, e.shiftKey));
  if (ends) {
    callDetails(selection);
    back();
    if (link) {
      route('calls', 'All calls to ' + link.dataset.to, e => pin(link, e.shiftKey));
    }
    return;
  }

  const arc = selection;
  const name = arc.dataset.child;
  const actions = add(list, 'div', '', 'actions');
  zoomButton(actions, 'Zoom to function', () => showSelections([arc]), arc.nodeId);
  back();
  typeDetails(name);

  // Shift-selecting in Find can pin a ray before its inner calls exist.
  // Resolve the same layer as the zoom button without moving the map.
  if (!arc.wave) {
    await circleAt(atlas.nodes[arc.nodeId][1]);
    if (!actions.isConnected) return;
  }
  functionCalls(arc.nodeId, arc.calls, actions);
}

// A busy circle or function can have thousands of calls. Don't build
// those rows until the reader actually opens their section.
function disclosure(title, entries, render, {colour, folded} = {}) {
  if (!entries.length) return;
  const details = add(list, 'details', '');
  add(details, 'summary', title + ' (' + entries.length + ')', colour);
  const populate = () => {
    if (!details.open) return;
    details.ontoggle = null;
    for (const entry of entries) render(details, entry);
  };
  if (!folded && entries.length <= 8) {
    details.open = true;
    populate();
  } else details.ontoggle = populate;
}

function moduleDetails(label) {
  const ring = rings.get(label);
  const {id, element: group, arcs, traces} = ring;
  const {functions, internal} = group.parentElement.dataset;
  add(list, 'p', functions + (functions === '1' ? ' function' : ' functions') + ' · ' +
    internal + (internal === '1' ? ' internal call site' : ' internal call sites'));
  const actions = add(list, 'div', '', 'actions');
  zoomButton(actions, 'Zoom here', () => visit(id, null, true));
  const prefix = regions[id].path + '::';
  const count = [...types.keys()].filter(path => path.startsWith(prefix)).length;
  if (count) button(list, 'Types and impls (' + count + ')', () => openSearch(true, prefix), '›').className = 'type';
  const children = ring.children || arcs;
  disclosure('Child modules', children, (parent, arc) => {
    const short = arc.address ? arc.rays.length + ' fn' : arc.parentElement.querySelector('.prefix text')?.textContent;
    // Keep skipped parents in the path when a single child fills a circle.
    const path = arc.address?.path || arc.dataset.child;
    const name = path.startsWith(prefix) ? path.slice(prefix.length) : path.split('::').pop();
    const row = button(parent, name, e => followCircle(byPath.get(path)?.id ?? id, e.shiftKey), short);
    row.onpointermove = row.onfocus = () => focusBand(arc.address ? arc : arc.parentElement);
    row.onpointerleave = row.onblur = () => focusBand(null);
  });
  disclosure('Functions', ring.members, (parent, arc) => {
    const row = button(parent, arc.dataset.child, e => follow(arc.dataset.child, e.shiftKey), '›');
    previewRow(row, arc);
  }, {folded: children.length > 0});
  const internalTitle = ring.children ? 'Calls between children' : 'Internal calls';
  const lines = [...traces].sort(mostSitesFirst);
  disclosure(internalTitle, lines, (parent, line) => {
    const title = line.ends.map(i => atlas.nodes[i][0]).join(' → ');
    const row = button(parent, title, e => pin(line, e.shiftKey), '×' + line.dataset.count);
    previewRow(row, line);
  }, {folded: true});
}

function typeDetails(label) {
  const declaration = signature(label);
  if (declaration) add(list, 'code', declaration, 'signature');
  const owner = types.has(label) ? label : label.slice(0, Math.max(0, label.lastIndexOf('::')));
  const type = types.get(owner);
  if (type) {
    button(list, type.kind + ' ' + owner, () => showType(owner), '›').className = 'type';
    const block = type.methods.find(([path]) => label === path)?.[1];
    if (block != null) writePath(add(list, 'p', '', 'impl'), type.impls[block]);
  }
}

// The same drawn threads supply the names, counts and Trace actions.
// Maps identify functions by node ID, standalone charts by path.
function functionCalls(node, lines, actions) {
  if (!lines.length) return add(list, 'p', 'No resolved calls.');
  if (actions) {
    const frame = button(actions, 'Show traces', () => showSelections(lines));
    frame.prepend($('#calls-icon').content.cloneNode(true));
  }
  const incoming = [], outgoing = [];
  for (const line of [...lines].sort(mostSitesFirst)) {
    const [from, to] = line.ends || [line.dataset.from, line.dataset.to];
    if (to === node) incoming.push([from, line, 'from']);
    if (from === node) outgoing.push([to, line, 'to']);
  }
  disclosure('Called by', incoming, neighbour, {colour: 'incoming'});
  disclosure('Calls', outgoing, neighbour, {colour: 'outgoing'});
}

function neighbour(parent, [id, line, direction]) {
  const name = line.ends ? atlas.nodes[id][0] : id;
  const count = +line.dataset.count;
  const entry = add(parent, 'div', '', 'neighbour');
  const row = button(entry, '', e => follow(name, e.shiftKey));
  row.setAttribute('aria-label', name + (count > 1 ? ', ' + count + ' call sites' : ''));
  row.title = name;
  const label = row.firstElementChild;
  const path = name.split('::');
  writePath(add(label, 'strong', ''), path.pop());
  if (count > 1) add(label, 'small', ' ×' + count).title = count + ' call sites';
  if (path.length) writePath(add(label, 'bdi', ''), path.join('::'));

  const wire = button(entry, 'Trace', e => followSelection(line, e.shiftKey));
  wire.className = 'wire';
  wire.prepend($('#trace-icon').content.cloneNode(true));
  wire.title = 'Show trace ' + direction + ' ' + name;
  wire.setAttribute('aria-label', wire.title);
  if (line.ends) previewRow(entry, line);
}

function group(title, items, colour, label) {
  const incoming = colour === 'incoming';
  const entries = [...items].sort((a, b) => b[1] - a[1]);
  disclosure(title, entries, (parent, [name, count]) => {
    const [from, to] = incoming ? [name, label] : [label, name];
    const link = atlas && links.find(({dataset: l}) => l.from === from && l.to === to);
    const note = count > 1 ? '×' + count : '';
    const action = link ? e => pin(link, e.shiftKey) : rings.has(name) ?
      e => followCircle(rings.get(name).id, e.shiftKey) : e => follow(name, e.shiftKey);
    const row = button(parent, name, action, note);
    if (link) row.title = 'Show calls between these modules';
  }, {colour});
}

function pinDetails(label, {incoming, outgoing, curves}) {
  if (atlas) moduleDetails(label);
  else {
    const wave = marks.get(label)?.[0]?.querySelector('[data-wave]');
    const actions = wave && add(list, 'div', '', 'actions');
    if (actions) zoomButton(actions, 'Zoom to function', () => showSelections([label]), label);
    typeDetails(label);
    if (!scopes.has(label)) return functionCalls(label, curves, actions);
  }
  group('Called by', incoming, 'incoming', label);
  group('Calls', outgoing, 'outgoing', label);

  if (scopes.has(label)) {
    const members = new Map();
    for (const name of marks.keys()) if (!scopes.has(name) && includes(label, name)) members.set(name, 0);
    group('Members', members, '', label);
  }
  if (!list.childElementCount) list.textContent = 'No calls resolved in this view.';
}
trace.onchange = () => {
  expandDetails(false);
  pin(trace.value);
};
