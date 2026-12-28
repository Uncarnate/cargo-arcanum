let printing = false;
const cropped = () => zoom !== 1 || x !== 0 || y !== 0;

// Whole drawings include the original key and all the lettering, even
// when some names are too small to read at this zoom.
function vectorCopy() {
  return new DOMParser().parseFromString(cover, 'image/svg+xml').documentElement;
}

// A reader may be pointing at a different call when printing from the
// keyboard. Use the pin, never the transient contents of the canvas.
function printParts() {
  const {lit, related: selected, curves} = highlights();
  for (const piece of curves) selected.set(piece, atlas ? 'neighbour' : 'selected');
  for (const part of lit) {
    if (part.ends) {
      selected.set(part, 'selected');
      for (const lead of part.leads || []) if (lead.ring.active) selected.set(lead, 'selected');
    } else {
      selected.set(part.mini || part.closest('[data-kind], [data-port]'), 'selected');
    }
  }
  return selected;
}

function printFocus(svg) {
  const selected = printParts();
  // Badges and labels are lazy on screen. Only the enclosing subjects
  // and ports have the same order in the two trees.
  const selector = '[data-kind], [data-port], [data-mini]';
  const copies = svg.querySelectorAll(selector);
  for (const [i, el] of art.querySelectorAll(selector).entries()) {
    if (selected.has(el)) copies[i].classList.add(selected.get(el));
  }
  // Lay the chosen threads over the pale ink so even the finest one
  // survives dense crossings. Keep their exact vector geometry.
  const lines = [...selected.keys()].filter(el => el.ends || el.dataset.from || el.dataset.lead);
  const weight = Math.min(1.6, 2.4 / Math.sqrt(lines.length || 1));
  for (const line of lines) {
    const path = line.lastElementChild;
    const ink = path.cloneNode(false);
    const m = world(path);
    ink.setAttribute('transform', m.toString());
    ink.setAttribute('stroke-width', Math.max(+path.getAttribute('stroke-width'), weight / m.a));
    ink.classList.add(selected.get(line));
    svg.append(ink);
  }
  svg.classList.add('focused');
}

function captions() {
  const names = [...pins.values()].map(pin => pin.title);
  if (!names.length) names.push(regions[locationId].heading);
  return names.length > 3 ? [regions[0].heading + ' · ' + names.length + ' selections'] : names;
}

function printLabels(svg, labels, step) {
  if (!labels.length) return;
  const box = svg.viewBox.baseVal;
  step ??= Math.max(24, Math.min(box.width, box.height) / 28);
  const pen = context(probe.canvas);
  for (const name of labels) {
    const label = svg.ownerDocument.createElementNS(svg.namespaceURI, 'text');
    label.textContent = name;
    label.setAttribute('x', box.x + box.width / 2);
    label.setAttribute('y', box.y + box.height + .75 * step);
    label.setAttribute('font-size', Math.min(.67 * step, box.width * 94 / pen.measureText(name).width));
    label.setAttribute('fill', '#cdd6f4');
    label.classList.add('selected');
    svg.append(label);
    box.height += step;
  }
  box.height += .25 * step;
  svg.setAttribute('height', Math.round(box.height * svg.width.baseVal.value / box.width));
}

function printSheet(svg) {
  const code = document.createElement('style');
  const box = svg.viewBox.baseVal;
  code.textContent = '@page { size: ' + (box.width > box.height ? 'landscape' : 'portrait') + ' }';
  plate.replaceChildren(code, svg);
  // Firefox can snapshot the page before a newly inserted <use> has
  // painted its sector. The print shortcut cannot wait for another frame.
  // Expand the rotated groups on the print plate only.
  for (const use of svg.querySelectorAll('use')) {
    const sector = reference(use).cloneNode(true);
    sector.removeAttribute('id');
    sector.setAttribute('transform', use.getAttribute('transform'));
    use.replaceWith(sector);
  }
}

// The browser's own print command runs synchronously. Keep the current
// framing and pins, even while hovering over a different call.
window.addEventListener('beforeprint', () => {
  if (!art || printing) return;
  if (moving) settle();
  printing = true;
  if (plate.children.length) return;
  if (output.open && proof && !saving()) return printSheet(proof.svg);
  // A selected inner circle can already be open at fit. Its strokes
  // live in a separate layer, outside the original sheet.
  const inside = [...pins.values()].some(p => p.local?.inner?.mini || rings.get(p.label)?.mini ||
    (p.local?.nodeId != null && visibleMember(p.local.nodeId).ring.mini));
  const crop = cropped() || inside;
  const svg = crop ? windowCopy(snapshot, true) : vectorCopy();
  if (!crop && currentPin) printFocus(svg);
  if (crop || currentPin) printLabels(svg, captions());
  printSheet(inPalette(svg, 'ink'));
});
window.addEventListener('afterprint', () => {
  printing = false;
  plate.replaceChildren();
  if (snapshot && !snapshot.key && !moving) draw();
});

const palette = $('#palette');
const latte = JSON.parse($('#latte').textContent);
palette.value = root.className;
palette.onchange = () => {
  if (moving) settle();
  root.className = palette.value;
  if (art) {
    mountKey();
    draw();
  }
};
palette.onchange();

// Fading each stroke separately makes a bundle opaque again wherever
// many calls overlap. Dim the surroundings once, then lift the selected
// groups above them, preserving their original transforms and references.
function dimSurroundings(svg) {
  const group = () => svg.ownerDocument.createElementNS(svg.namespaceURI, 'g');
  const drawing = svg.querySelector(':scope > [clip-path]') || svg;
  const back = group();
  back.setAttribute('opacity', svg.querySelector('.poster') ? '.46' : '.22');
  const shapes = drawing.querySelectorAll(':scope > :not(defs, title, rect, .selected)');
  if (!shapes.length) return;
  shapes[0].before(back);
  back.append(...shapes);
  function lift(from, to, role) {
    for (const el of [...from.children]) {
      if (el.classList.contains(role)) to.append(el);
      else if (el.querySelector('.' + role)) {
        const layer = group();
        if (el.hasAttribute('transform')) layer.setAttribute('transform', el.getAttribute('transform'));
        to.append(layer);
        lift(el, layer, role);
      }
    }
  }
  lift(back, drawing, 'selected');
  if (back.querySelector('.neighbour')) {
    const neighbours = group();
    neighbours.setAttribute('opacity', connection.opacity);
    back.after(neighbours);
    lift(back, neighbours, 'neighbour');
  }
}

function inPalette(copy, theme = palette.value) {
  const focused = copy.classList.contains('focused');
  if (focused && theme === 'ink') {
    // Inherit through SVG use instances, including their shadow trees.
    copy.setAttribute('color', copy.querySelector('.poster') ? '#929292' : '#bcbcbc');
    for (const el of copy.querySelectorAll('.neighbour')) el.setAttribute('color', '#707070');
    for (const el of copy.querySelectorAll('.selected, .heading, .map-key')) el.setAttribute('color', 'black');
  } else if (focused) {
    dimSurroundings(copy);
  }
  if (theme === 'mocha') return copy;
  for (const attr of ['fill', 'stroke']) {
    for (const node of copy.querySelectorAll('[' + attr + ']')) {
      const color = node.getAttribute(attr);
      if (!latte[color]) continue;
      const ink = node.localName === 'rect' ? 'white' : focused ? 'currentColor' : '#000';
      node.setAttribute(attr, theme === 'latte' ? latte[color] : ink);
    }
  }
  return copy;
}

const output = $('#output'), shape = $('#shape'), outputTheme = $('#output-theme');
const background = $('#background'), proofImage = $('#proof img'), statusLine = $('#proof span');
const saving = () => $('#output [name=format]:checked').value === 'svg';
let proof, frameChosen, revision = 0;
for (const option of palette.options) outputTheme.append(option.cloneNode(true));

// A fixed sheet gets extra space on one axis. The other frames use
// that room to reveal more of the map around the subject.
function setSheetShape(svg, ratio) {
  if (!svg.querySelector('#viewport')) {
    const box = svg.viewBox.baseVal;
    const w = Math.max(box.width, box.height * ratio), h = w / ratio;
    box.x -= (w - box.width) / 2;
    box.y -= (h - box.height) / 2;
    box.width = w;
    box.height = h;
  }
  // Match the natural SVG sizes of --canvas.
  svg.setAttribute('width', Math.round(2160 * Math.max(1, ratio)));
  svg.setAttribute('height', Math.round(2160 * Math.max(1, 1 / ratio)));
}

function setBackground(svg, fill) {
  svg.querySelector(':scope > rect')?.remove();
  if (!fill) return;
  const rect = svg.ownerDocument.createElementNS(svg.namespaceURI, 'rect');
  const box = svg.viewBox.baseVal;
  for (const key of ['x', 'y', 'width', 'height']) rect.setAttribute(key, box[key]);
  rect.setAttribute('fill', '#1e1e2e');
  svg.querySelector('defs').after(rect);
}

async function compose(area, ratio, theme, download, cancelled) {
  const poster = ratio === Math.SQRT1_2;
  if (area === 'whole') return poster ? wholePoster() : vectorCopy();
  const selected = area === 'selection';
  const labels = selected || !download ? captions() : [];
  const ink = theme === 'ink';
  let svg, bounds, single, step;
  if (selected) {
    const items = [...pins.values()].map(pin => pin.item);
    const {waves, lines, disks} = await selectionParts(items);
    if (cancelled()) return;
    single = !lines.length && !disks.length && waves.length === 1 && waves[0];
    if (poster && atlas && items.length === 1 && !lines.length) {
      const ring = disks[0] || single?.ring;
      if (ring) return circlePoster(ring, single, ink, cancelled);
    }
    // Keep the surrounding dial when the name will still print at
    // roughly eight points or larger on A4 or Letter.
    if (single?.ring && single.em >= 18) disks.push(single.ring);
    bounds = traceBounds(waves, lines, disks);
    if (!Number.isFinite(bounds.left)) {
      // A declaration without a spoke still has a mark on the sheet.
      svg = vectorCopy();
      printFocus(svg);
    }
  } else if (ratio) {
    const {width, height, view} = snapshot;
    const {scale, cx, cy} = view;
    bounds = {left: -cx / scale, top: -cy / scale,
      right: (width - cx) / scale, bottom: (height - cy) / scale};
  } else {
    svg = windowCopy(snapshot, ink);
  }
  if (!svg) {
    const frame = outputFrame(bounds, ratio, labels.length, single);
    step = frame.step;
    svg = await framedCopy(frame, ink, cancelled);
    if (cancelled()) return;
  }
  printLabels(svg, labels, step);
  return svg;
}

function clearProof() {
  if (proof) URL.revokeObjectURL(proof.url);
  proof = null;
  proofImage.hidden = true;
  proofImage.removeAttribute('src');
  $('#save').disabled = $('#print-now').disabled = true;
}

async function refreshProof() {
  const ticket = ++revision;
  const cancelled = () => ticket !== revision || !output.open;
  const area = $('#output [name=area]:checked').value;
  const ratio = {square: 1, poster: Math.SQRT1_2, wallpaper: 16 / 9}[shape.value];
  const download = saving(), theme = outputTheme.value;
  const fill = download ? background.checked : theme !== 'ink';
  clearProof();
  shape.options[0].textContent = {whole: 'Original sheet', view: 'As shown', selection: 'Fit selection'}[area];
  $('#save').hidden = !download;
  $('#print-now').hidden = download;
  $('#fill-option').hidden = !download;
  $('#crop-note').textContent = download && area !== 'whole' ?
    'Cropped SVGs may include names outside the frame.' : '';
  $('#output-help').textContent = download ? '' :
    'Choose Save as PDF in the print dialog. Turn off headers and footers to keep the page clear.';
  const title = area === 'whole' ? regions[0].heading : captions().join(' · ');
  $('#proof-note').textContent = title;
  statusLine.textContent = 'Preparing preview…';
  // Let the pane paint before decoding a large sheet.
  await new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, 0)));
  if (cancelled()) return;
  try {
    const svg = await compose(area, ratio, theme, download, cancelled);
    if (cancelled()) return;
    if (ratio) setSheetShape(svg, ratio);
    if (download) {
      $('#output-help').textContent = svg.width.baseVal.value + ' × ' + svg.height.baseVal.value +
        ' · Embedded lettering';
    }
    setBackground(svg, fill);
    const xml = new XMLSerializer().serializeToString(inPalette(svg, theme));
    const url = URL.createObjectURL(new Blob([xml], {type: 'image/svg+xml'}));
    // Keep the preview isolated from the document's CSS and SVG IDs.
    proof = {svg, url, title};
    proofImage.src = url;
    proofImage.classList.toggle('transparent', download && !fill);
    proofImage.style.backgroundColor = {mocha:'#1e1e2e', latte:'#eff1f5', ink:'white'}[theme];
    proofImage.hidden = false;
    statusLine.textContent = '';
    $('#save').disabled = $('#print-now').disabled = false;
  } catch (error) {
    statusLine.textContent = 'Could not prepare this view. Try the whole drawing.';
    console.error(error);
  }
}

function defaultFrame(area) {
  const circle = area === 'selection' && pins.size === 1 && rings.has(currentPin.item);
  return circle && !saving() ? 'poster' : 'auto';
}

$('#print').onclick = () => {
  if (moving) settle();
  const selection = $('#output [value=selection]');
  selection.disabled = !currentPin;
  const area = currentPin ? 'selection' : cropped() ? 'view' : 'whole';
  $('#output [value=' + area + ']').checked = true;
  frameChosen = false;
  shape.value = defaultFrame(area);
  background.checked = !!art.querySelector(':scope > rect');
  outputTheme.value = saving() ? palette.value : 'ink';
  output.showModal();
  output.scrollTop = 0;
  refreshProof();
};
output.onchange = event => {
  if (event.target === shape) frameChosen = true;
  if (event.target.name === 'area' && !frameChosen) shape.value = defaultFrame(event.target.value);
  if (event.target.name === 'format') outputTheme.value = saving() ? palette.value : 'ink';
  refreshProof();
};
output.onclose = () => {
  if (output.open) return;
  ++revision;
  clearProof();
};
$('#print-now').onclick = () => {
  printSheet(proof.svg);
  output.close();
  window.print();
};
$('#save').onclick = () => {
  const link = document.createElement('a');
  link.href = proof.url;
  link.download = proof.title.replaceAll('::', '-').replaceAll('/', '-').slice(0, 140) + '.svg';
  link.click();
  output.close();
};
