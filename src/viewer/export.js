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
    if (use.hasAttribute('transform')) sector.setAttribute('transform', use.getAttribute('transform'));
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
    neighbours.setAttribute('opacity', '0.6');
    back.after(neighbours);
    lift(back, neighbours, 'neighbour');
  }
}

function inPalette(copy, theme = palette.value) {
  const focused = copy.classList.contains('focused');
  if (focused) {
    for (const guide of copy.querySelectorAll('[data-port].selected > [stroke-opacity]')) {
      guide.setAttribute('stroke-opacity', .55);
    }
  }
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
const outputFormat = () => $('#output [name=format]:checked').value;
const saving = () => outputFormat() !== 'paper';
const imageFormat = () => ['svg', 'png'].includes(outputFormat());
const save = $('#save'), help = $('#output-help');
let proof, frameChosen, themeChosen, revision = 0;
for (const option of palette.options) outputTheme.append(option.cloneNode(true));

// A fixed sheet gets extra space on one axis. The other frames use
// that room to reveal more of the map around the subject.
function fitSheet(svg, ratio) {
  const box = svg.viewBox.baseVal;
  const w = Math.max(box.width, box.height * ratio), h = w / ratio;
  box.x -= (w - box.width) / 2;
  box.y -= (h - box.height) / 2;
  box.width = w;
  box.height = h;
}

function setSheetShape(svg, ratio) {
  if (!svg.querySelector('#viewport')) fitSheet(svg, ratio);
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

async function compose(area, ratio, theme, download, cancelled, posterSize) {
  const poster = ratio === Math.SQRT1_2;
  if (area === 'whole') return poster ? wholePoster() : vectorCopy();
  const selected = area === 'selection';
  const titled = poster && !currentPin && !locationId;
  const labels = titled || (download && !selected && !ratio) ? [] : captions();
  const ink = theme === 'ink';
  let svg, bounds, single, frame;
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
    frame = outputFrame(bounds, ratio, labels.length, single, posterSize);
    svg = await framedCopy(frame, ink, cancelled);
    if (cancelled()) return;
  }
  printLabels(svg, labels, frame?.step);
  if (frame?.gutter) frameCrop(svg, frame);
  return svg;
}

function clearProof() {
  if (proof) URL.revokeObjectURL(proof.url);
  proof = null;
  proofImage.hidden = true;
  proofImage.removeAttribute('src');
  save.disabled = $('#print-now').disabled = true;
}

async function refreshProof(event) {
  const ticket = ++revision;
  const cancelled = () => ticket !== revision || !output.open;
  const area = $('#output [name=area]:checked').value;
  const ratio = {square: 1, poster: Math.SQRT1_2, wallpaper: 16 / 9}[shape.value];
  const format = outputFormat(), theme = outputTheme.value;
  const image = imageFormat(), fill = image ? background.checked : theme !== 'ink';
  clearProof();
  sizeControls(format, ratio);
  const sized = format === 'pdf' || format === 'png';
  const onPaper = sized && paperSize.value !== 'drawing';
  shape.options[0].textContent = {whole: 'Original sheet', view: 'As shown', selection: 'Fit selection'}[area];
  shape.querySelector('[value=poster]').textContent = onPaper ? 'Poster' : 'Poster · A series';
  save.hidden = !saving();
  $('#save span').textContent = 'Download ' + format.toUpperCase();
  $('#print-now').hidden = saving();
  $('#fill-option').hidden = !image;
  $('#crop-note').textContent = ['svg', 'pdf'].includes(format) && area !== 'whole' ?
    'Cropped ' + format.toUpperCase() + 's may include names outside the frame.' : '';
  help.textContent = saving() ? '' : 'Turn off headers and footers in the print dialog to keep the page clear.';
  const title = area === 'whole' ? regions[0].heading : captions().join(' · ');
  $('#proof-note').textContent = title;
  statusLine.textContent = 'Preparing preview…';
  // Let the pane paint before decoding a large sheet. When typing
  // dimensions, give the reader time to enter the next digit.
  await new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, event ? 150 : 0)));
  if (cancelled()) return;
  try {
    // A framed view can make use of the full page. A fixed sheet fits
    // inside that same page without stretching the engraving.
    const posterSize = onPaper && shape.value === 'poster' ? sheetSize(format) : null;
    const svg = await compose(area, ratio, theme, image, cancelled, posterSize);
    if (cancelled()) return;
    if (ratio) setSheetShape(svg, ratio);
    let size;
    if (format === 'svg') {
      help.textContent = svg.width.baseVal.value + ' × ' + svg.height.baseVal.value +
        ' · Embedded lettering';
    } else if (sized) {
      size = posterSize || sheetSize(format, svg);
      fitSheet(svg, size.width / size.height);
      const trim = posterSize && svg.querySelector('.sheet-frame');
      if (trim) fitBorder(trim, svg.viewBox.baseVal);
      const scale = 1600 / Math.max(size.width, size.height);
      svg.setAttribute('width', size.width * scale);
      svg.setAttribute('height', size.height * scale);
      help.textContent = size.label;
    }
    setBackground(svg, fill);
    const xml = new XMLSerializer().serializeToString(inPalette(svg, theme));
    const url = URL.createObjectURL(new Blob([xml], {type: 'image/svg+xml'}));
    // Keep the preview isolated from the document's CSS and SVG IDs.
    proof = {svg, url, title, format, size};
    proofImage.src = url;
    proofImage.classList.toggle('transparent', image && !fill);
    proofImage.style.backgroundColor = {mocha:'#1e1e2e', latte:'#eff1f5', ink:'white'}[theme];
    proofImage.hidden = false;
    statusLine.textContent = '';
    save.disabled = $('#print-now').disabled = false;
  } catch (error) {
    if (cancelled()) return;
    if (error instanceof RangeError) {
      statusLine.textContent = error.message;
      return;
    }
    statusLine.textContent = 'Could not prepare this view. Try the whole drawing.';
    console.error(error);
  }
}

function defaultFrame(area) {
  const circle = area === 'selection' && pins.size === 1 && rings.has(currentPin.item);
  return circle && !imageFormat() ? 'poster' : 'auto';
}

function formatDefaults() {
  if (!themeChosen) outputTheme.value = imageFormat() ? palette.value : 'ink';
  background.checked = outputFormat() === 'png' || !!art.querySelector(':scope > rect');
}

$('#print').onclick = () => {
  if (moving) settle();
  const selection = $('#output [value=selection]');
  selection.disabled = !currentPin;
  let area = cropped() ? 'view' : 'whole';
  if (currentPin) area = showingTraces ? 'view' : 'selection';
  $('#output [value=' + area + ']').checked = true;
  frameChosen = themeChosen = orientationChosen = false;
  shape.value = defaultFrame(area);
  formatDefaults();
  output.showModal();
  output.scrollTop = 0;
  refreshProof();
};
output.onchange = ({target}) => {
  if (target === pageWidth || target === pageHeight) return;
  if (target === shape) frameChosen = true;
  if (target === outputTheme) themeChosen = true;
  if (target.name === 'orientation') chooseOrientation(target.value === 'landscape');
  if (target.name === 'area' && !frameChosen) shape.value = defaultFrame(target.value);
  if (target.name === 'format') formatDefaults();
  if (target === paperSize && target.value === 'custom') {
    displayDimensions(outputFormat() === 'png' ? 'px' : dimensions.unit);
  }
  if (target === pageUnit) displayDimensions(target.value);
  if (target === ppi && paperSize.value === 'custom') dimensions = readDimensions();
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
save.onclick = async () => {
  const item = proof;
  const cancelled = () => item !== proof || !output.open;
  const {format, size, svg, title} = item;
  save.disabled = true;
  help.textContent = 'Preparing ' + format.toUpperCase() + '…';
  try {
    if (format !== 'svg') await new Promise(resolve => requestAnimationFrame(() => setTimeout(resolve, 0)));
    if (cancelled()) return;
    let file;
    if (format === 'png') file = await pngFile(proofImage, size, cancelled, fraction => {
      help.textContent = 'Preparing PNG… ' + Math.floor(fraction * 100) + '%';
    });
    if (format === 'pdf') file = await pdfFile(svg, size, cancelled);
    if (cancelled()) return;
    const link = document.createElement('a');
    link.href = file ? URL.createObjectURL(file) : item.url;
    link.download = title.replaceAll('::', '-').replaceAll('/', '-').slice(0, 140) + '.' + format;
    link.click();
    if (file) setTimeout(() => URL.revokeObjectURL(link.href), 60000);
    output.close();
  } catch (error) {
    if (cancelled()) return;
    help.textContent = format === 'png' ? 'Could not save this PNG. Try a smaller size.' :
      'Could not save this file. Try Print or SVG.';
    console.error(error);
    save.disabled = false;
  }
};
