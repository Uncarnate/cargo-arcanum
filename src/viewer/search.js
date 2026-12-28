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
let typesOnly = false;

function showType(path) {
  const type = types.get(path);
  if (!type) return;
  if (!lookup.open) {
    typesOnly = true;
    input.value = '';
  }
  input.hidden = filters.hidden = true;
  $('#lookup-title').textContent = 'Types and impls';
  results.replaceChildren();
  const back = button(results, '‹ Back to results', () => { search(); input.focus() });
  writePath(add(results, 'h3', ''), type.kind + ' ' + path);
  if (types.has(type.declaration)) {
    button(results, type.declaration, () => showType(type.declaration), 'declaration');
  }
  if (!type.methods.length && !type.elsewhere) add(results, 'p', 'No functions declared here.');
  function methods(block) {
    for (const [name, index] of type.methods) {
      if (index !== block) continue;
      const short = signature(name) || name.slice(path.length + 2);
      if (ids.has(name) || (graph && marks.has(name))) {
        button(results, short, e => { lookup.close(); follow(name, e.shiftKey) }, '›').className = 'method';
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
  if (type.elsewhere) {
    add(results, 'h4', 'Impls in other modules');
    for (const other of type.elsewhere) {
      button(results, other, () => showType(other), types.get(other).methods.length + ' fn ›');
    }
  }
  if (!lookup.open) lookup.showModal();
  results.scrollTop = 0;
  back.focus();
}

function search() {
  const query = input.value.toLowerCase().trim();
  results.replaceChildren();
  filters.hidden = !types.size || !graph;
  input.hidden = false;
  input.placeholder = typesOnly ? 'Type, module or trait' :
    types.size ? 'Module, function or type' : 'Module or function';
  $('#lookup-title').textContent = graph ? 'Find' : 'Types and impls';
  $('#all-results').setAttribute('aria-pressed', !typesOnly);
  $('#type-results').setAttribute('aria-pressed', typesOnly);
  const entries = [];
  function match(title, kind, action, type) {
    // Region headings already include the project name.
    const path = atlas && (type || kind === 'function') ? atlas.prefix + title : title;
    const lower = path.toLowerCase();
    const at = lower.indexOf(query);
    if (at < 0 && !type?.impls.some(header => header.toLowerCase().includes(query))) return;
    const rank = at < 0 ? 5 : lower === query || title.toLowerCase() === query ? 0 :
      lower.endsWith('::' + query) ? (type?.declaration ? 2 : 1) :
      at === 0 || lower.slice(0, at).endsWith('::') ? 3 : 4;
    entries.push({title, kind, action, rank, type});
  }
  if (!typesOnly) {
    if (atlas) {
      regions.forEach(({heading, kind}, id) => match(heading, kind, extend => followCircle(id, extend)));
      if (query) atlas.nodes.forEach(([path, id], node) => {
        if (emptyModules.has(node)) {
          if (regions[id].path !== path) match(atlas.prefix + path, 'module', extend => follow(path, extend));
        } else match(path, 'function', extend => follow(path, extend));
      });
    } else {
      for (const name of marks.keys()) {
        if (!types.has(name)) match(name, scopes.has(name) ? 'module' : 'function', extend => follow(name, extend));
      }
    }
  }
  if (query || typesOnly) {
    for (const [path, type] of types) match(path, type.kind, () => showType(path), type);
  }
  entries.sort((a, b) => a.rank - b.rank);
  if (!entries.length) add(results, 'p', 'No matching paths.');
  function more(start) {
    for (const {title, kind, action, type} of entries.slice(start, start + 50)) {
      button(results, title, e => { if (!type) lookup.close(); action(e.shiftKey) }, kind);
    }
    if (entries.length > start + 50) {
      const next = button(results, 'Show more · ' + (start + 50) + ' of ' + entries.length, () => {
        const previous = next.previousElementSibling;
        next.remove();
        more(start + 50);
        previous.nextElementSibling.focus();
      });
      next.className = 'more';
    }
  }
  more(0);
  results.scrollTop = 0;
}
function openSearch(only, query = '') {
  typesOnly = only;
  input.value = query;
  search();
  if (!lookup.open) lookup.showModal();
  input.focus();
}
$('#find').onclick = () => openSearch(!graph);
$('#all-results').onclick = () => openSearch(false, input.value);
$('#type-results').onclick = () => openSearch(true, input.value);
input.oninput = search;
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
    // A keyboard-generated click can lose Shift on its way to the button.
    event.preventDefault();
    const match = row === input ? results.querySelector('button') : row;
    match?.dispatchEvent(new MouseEvent('click', {shiftKey: event.shiftKey}));
  }
};
