// Search the index without decoding the hidden parts of the map.

const lookup = $('#lookup'), input = $('#lookup input'), guide = $('#guide');
$('#legend').onclick = () => {
  guide.showModal();
  guide.scrollTop = 0;
};
for (const dialog of document.querySelectorAll('dialog')) {
  dialog.onclick = event => {
    if (event.target !== dialog) return;
    const box = dialog.getBoundingClientRect();
    if (event.clientX < box.left || event.clientX > box.right ||
        event.clientY < box.top || event.clientY > box.bottom) dialog.close();
  };
}

const results = $('#lookup section'), filters = $('#lookup .filters');
let searchKinds = ['all'];
const typeKind = type => type.kind === 'trait' ? 'trait' : 'type';
const regionKind = kind => kind === 'package' ? 'crate' : kind;

function showType(path, backToResults) {
  const type = types.get(path);
  if (!type) return;
  input.hidden = filters.hidden = true;
  $('#lookup-title').textContent = 'Types, traits and impls';
  results.replaceChildren();
  const back = backToResults
    ? button(results, '‹ Back to results', backToResults)
    : button(results, relations.hidden ? '‹ Back to chart' : '‹ Back to selection', () => lookup.close());
  writePath(add(results, 'h3', ''), typeTitle(path));
  if (!type.visibility && type.kind !== 'impl') add(results, 'p', 'Private to this module.');
  const local = byPath.get(path);
  const region = local || (path.includes('::') && byPath.get(path.slice(0, path.lastIndexOf('::'))));
  if (region) button(results, local ? 'Show on map' : 'View module ' + region.name, () => {
    lookup.close();
    visit(region.id, {keep: pins.has(path)});
  }, '›');
  if (types.has(type.declaration)) {
    button(results, typeTitle(type.declaration), () => showType(type.declaration, backToResults), 'declaration');
  } else if (type.kind === 'impl') {
    add(results, 'p', 'Type declaration unknown. Visibility is unavailable.');
  }
  if (!type.methods.length) add(results, 'p', 'No methods declared here.');
  implLinks(results, type, backToResults);
  signatureLinks(results, path);
  // Keep the way to the other files above potentially long method lists.
  if (type.elsewhere) {
    add(results, 'h4', 'Impls in other modules');
    for (const other of type.elsewhere) {
      const n = types.get(other).methods.length;
      button(results, other, () => showType(other, backToResults), n ? n + ' fn ›' : 'impl ›');
    }
  }
  function methods(block) {
    for (const [name, index] of type.methods) {
      if (index !== block) continue;
      const short = signature(name) || name.slice(path.length + 2);
      if (ids.has(name) || marks.has(name)) {
        const row = button(results, short, e => { lookup.close(); follow(name, e.shiftKey) }, '›');
        row.className = 'method';
        markPinned(row, atlas ? ids.get(name) : name);
      } else {
        add(results, 'p', short, 'method');
      }
    }
  }
  methods(null);
  for (const [i, header] of type.impls.entries()) {
    writePath(add(results, 'h4', ''), header);
    methods(i);
  }
  if (!lookup.open) lookup.showModal();
  results.scrollTop = 0;
  back.focus();
}

function searchHeader() {
  const available = new Set();
  if (atlas) {
    for (const {kind} of regions) if (kind !== 'type') available.add(regionKind(kind));
    if (atlas.nodes.length > emptyModules.size) available.add('function');
    if (emptyModules.size) available.add('module');
  } else {
    for (const name of marks.keys()) {
      if (!types.has(name)) available.add(scopes.has(name) ? 'module' : 'function');
    }
  }
  for (const type of types.values()) available.add(typeKind(type));
  filters.hidden = false;
  for (const button of filters.children) {
    button.hidden = button.value !== 'all' && !available.has(button.value);
    button.setAttribute('aria-pressed', searchKinds.includes(button.value));
  }
  input.hidden = false;
  input.placeholder = 'Name or path';
  $('#lookup-title').textContent = 'Find';
}

// Keep the pages already opened with Show more, even when following a
// declaration to an impl in another module before returning to the list.
function browseType(path, row) {
  const rows = [...results.children], scroll = results.scrollTop;
  showType(path, () => {
    searchHeader();
    results.replaceChildren(...rows);
    results.scrollTop = scroll;
    row.focus({preventScroll: true});
  });
}

function search() {
  results.replaceChildren();
  const text = input.value.trim().replace(/\s+/g, ' ');
  const all = searchKinds.includes('all');
  const exact = text.endsWith('()') && (all || searchKinds.includes('function'));
  const accepts = kind => exact ? kind === 'function' : all || searchKinds.includes(kind);
  const query = exact ? text.slice(0, -2).trimEnd() : text;
  // Prefer adjacent path components ("World new" → "World::new"),
  // but allow other components in between ("dial hour").
  const literal = query.toLowerCase();
  const parts = literal.split(' '), last = parts.at(-1);
  const loose = parts.length > 1 && parts[0] !== 'impl';
  const spelling = loose ? query.replaceAll(' ', '::') : query;
  const joined = spelling.toLowerCase();
  const entries = [];
  function rankPath(lower, title, kind, type) {
    // In clock(), "clock" names the function, not its enclosing project.
    if (exact && last && lower !== last && !lower.endsWith('::' + last)) {
      lower = lower.replace(/@\d+$/, '');
      if (lower !== last && !lower.endsWith('::' + last)) return;
    }
    const at = lower.indexOf(joined);
    if (at >= 0 && (lower === joined || title.toLowerCase() === joined)) {
      // The clock example shares its name with the project overview.
      return kind === 'overview' ? 1 : 0;
    }
    const named = kind === 'impl' ? 3 : 2;
    if (lower.endsWith('::' + joined)) return named;
    if (at >= 0) return at === 0 || lower.slice(0, at).endsWith('::') ? 4 : 5;
    // Prefer "impl World" to "impl WorldQuery for …".
    if (type?.impls.some(header => header.toLowerCase().includes(literal))) {
      return type.impls.some(header => header.toLowerCase() === literal) ? named : 6;
    }
    if (!loose || !parts.every(part => lower.includes(part))) return;
    const names = lower.split('::');
    if (names.at(-1) !== last) return 9;
    return parts.every(part => names.includes(part)) ? 7 : 8;
  }
  function match(title, kind, key, action) {
    // Region headings already include the project name.
    const type = action ? null : types.get(title);
    const path = atlas && (type || kind === 'function') ? atlas.prefix + title : title;
    const rank = rankPath(path.toLowerCase(), title, kind, type);
    if (rank != null) entries.push({title, kind, key, action, rank, sameCase: path.endsWith(spelling)});
  }
  if (atlas) {
    regions.forEach(({heading, kind, path}, id) => {
      if (text && !id && regions[1]?.heading === heading) return;
      if (kind !== 'type' && accepts(regionKind(kind))) {
        match(heading, kind, path, extend => followCircle(id, extend));
      }
    });
    // The initial overview stays short. A specific filter also works
    // with an empty query, including modules with no functions.
    if (text || !all) {
      if (accepts('module')) for (const node of emptyModules) {
        const [path, id] = atlas.nodes[node];
        if (regions[id].path !== path) match(atlas.prefix + path, 'module', node, extend => follow(path, extend));
      }
      if (accepts('function')) atlas.nodes.forEach(([path], node) => {
        if (!emptyModules.has(node)) match(path, 'function', node, extend => follow(path, extend));
      });
    }
  } else {
    for (const name of marks.keys()) {
      const kind = scopes.has(name) ? 'module' : 'function';
      if (!types.has(name) && accepts(kind)) match(name, kind, name, extend => follow(name, extend));
    }
  }
  if ((text || !all) && (accepts('type') || accepts('trait'))) {
    for (const [path, type] of types) if (accepts(typeKind(type))) match(path, type.label, path);
  }
  // Case breaks ties between a type (World) and a module (world).
  entries.sort((a, b) => a.rank - b.rank || b.sameCase - a.sameCase);
  if (!entries.length) add(results, 'p', exact
    ? 'No matching functions. Remove () to search for part of a name.'
    : 'No matching paths. Try part of a name or separate names with spaces.');
  resultPage(results, entries, (parent, {title, kind, key, action}) => {
    // A type has a circle on a map or a band on a call chart. Some
    // impls have neither, so keep their declaration available in Find.
    if (!action) {
      const region = byPath.get(title);
      if (region) action = extend => followCircle(region.id, extend);
      else if (marks.has(title)) action = extend => followSelection(title, extend);
    }
    const row = button(parent, title, e => {
      if (!action) return browseType(title, e.currentTarget);
      lookup.close();
      action(e.shiftKey);
    }, kind);
    markPinned(row, key);
  });
  results.scrollTop = 0;
}
function openSearch(kinds = ['all'], query = '') {
  searchKinds = kinds;
  input.value = query;
  searchHeader();
  search();
  if (!lookup.open) lookup.showModal();
  input.focus();
}
$('#find').onclick = () => openSearch();
for (const button of filters.children) button.onclick = () => openSearch([button.value], input.value);
input.oninput = search;
lookup.onclose = () => { if (!lookup.open) results.replaceChildren() };
// Keep keyboard focus in view without shifting a row under the pointer.
results.addEventListener('focusin', e => {
  if (e.target.matches(':focus-visible')) e.target.scrollIntoView({block: 'nearest'});
});
lookup.onkeydown = event => {
  const row = event.target;
  if (event.isComposing || event.ctrlKey || event.metaKey || event.altKey) return;
  if (row !== input && row.parentElement !== results) return;
  if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    if (input.hidden || event.shiftKey) return;
    const down = event.key === 'ArrowDown';
    if (!down && row === input) return;
    event.preventDefault();
    if (row === input) results.querySelector('button')?.focus();
    else if (down) row.nextElementSibling?.focus();
    else (row.previousElementSibling || input).focus();
  } else if (row === input && event.key === 'Escape') {
    event.preventDefault();
    event.stopPropagation();
    lookup.close();
  } else if (event.key === 'Enter' && (row === input || event.shiftKey)) {
    pressRow(event, row === input ? results.querySelector('button') : row);
  }
};
