// A large translation at the root of an SVG can shift or even clip
// the whole crop. Start inside the smallest ring covering all four
// corners, retaining its incoming and outgoing calls.
function enclosingRing(width, height) {
  let result;
  for (const ring of rings.values()) {
    if (ring.hidden || !ring.mini) continue;
    const {a, e, f} = ring.screen;
    const farthest = Math.hypot(Math.max(e, width - e), Math.max(f, height - f));
    if (farthest < 500 * a && (!result || a < result.screen.a)) result = ring;
  }
  return result;
}

// Copy just the visible levels of the same world for print and SVG.
// Definitions in separately compressed modules have local IDs, so import
// each referenced arc or sigil exactly once and give it a fresh name.
function windowCopy({view, width, height, isolate, gutter}, ink) {
  const {scale, cx, cy} = view;
  const make = (name, attrs = {}) => {
    const el = art.ownerDocument.createElementNS(art.namespaceURI, name);
    for (const [key, value] of Object.entries(attrs)) el.setAttribute(key, value);
    return el;
  };
  const svg = art.cloneNode(false);
  const defs = make('defs'), imported = new Map();
  defs.append(art.querySelector('#lettering').cloneNode(true));
  const title = make('title');
  title.textContent = captions().join(' · ');
  svg.append(title, defs);
  svg.setAttribute('viewBox', [0, 0, width, height].join(' '));
  svg.setAttribute('width', Math.round(width));
  svg.setAttribute('height', Math.round(height));
  const cut = make('clipPath', {id: 'viewport'});
  cut.append(make('rect', {width, height}));
  defs.append(cut);
  const clip = make('g', {'clip-path': 'url(#viewport)'});
  const work = make('g', {transform: 'translate(' + cx + ' ' + cy + ') scale(' + scale + ')'});
  svg.append(clip);
  clip.append(work);
  // A poster of one circle has no neighbouring map. Drop the external
  // wires all the way down, including any continuations inside children.
  const outside = new Set(isolate?.leads?.map(lead => lead.line));
  const focused = currentPin && (!isolate || currentPin.local);
  const selected = focused ? printParts() : new Map();
  if (focused) svg.classList.add('focused');
  function copy(source, parent, unit, text = true) {
    if (source.omit || source.module?.hidden || source.classList.contains('region')) return;
    // A static proof uses the legibility threshold and full-strength ink.
    if (source.fade < .5) return;
    if (source.line && outside.has(source.line)) return;
    if (isolate && source.guide) {
      // A child can share the same port between a sibling and a caller
      // outside the poster. Keep it while any crossing still uses it.
      const [direction, id] = source.dataset.port.split(' ');
      const side = direction === 'out' ? 0 : 1;
      if (source.ring === isolate || !members.get(+id).calls.some(line =>
        line.inner?.children && line.ends[side] === +id && !outside.has(line))) return;
    }
    if (source.wave?.ring && unit > 1 && !visibleSpoke(source.wave.ring, source.wave, width, height)) return;
    if (source.detail !== undefined) {
      const readable = nameOpacity(source.em * unit) >= .5;
      if (!readable || source.ring?.compact) {
        const bar = source.cloneNode(false);
        bar.removeAttribute('display');
        parent.append(bar);
      }
      if (!source.ring?.compact && (readable || source.diameter * unit >= 4)) {
        copy(spokeLabel(source), parent, unit, readable);
      }
      return;
    }
    if (source.open && source.full) {
      const box = make('g', {transform:'scale(' + source.gain + ')'});
      parent.append(box);
      copy(source.full.element, box, unit * source.gain);
      return;
    }
    if (source.ends || source.strength) {
      const visible = source.ends ? (source.inner || outer).visible : source.ring?.visible;
      if (visible && !visible.has(source) && !selected.has(source)) return;
    }
    if (!text && source.localName === 'text') return;
    // Reading a transform can consolidate rotations and scales into a
    // matrix. Do it before cloning so even the first proof uses the same
    // coordinates as a later one made after zooming.
    const t = source.fitted || transform(source);
    const node = source.cloneNode(false);
    if (source.fitted) node.setAttribute('transform', source.fitted);
    if (selected.has(source)) {
      node.classList.add(selected.get(source));
      node.removeAttribute('stroke-opacity');
      node.removeAttribute('fill-opacity');
    }
    if (source.localName === 'use' || source.localName === 'textPath') {
      const ref = reference(source);
      if (!imported.has(ref)) {
        const id = 'definition' + imported.size;
        imported.set(ref, id);
        const def = copy(ref, defs, unit);
        def.id = id;
      }
      node.setAttributeNS('http://www.w3.org/1999/xlink','xlink:href','#' + imported.get(ref));
    }
    if (source.preferred) node.setAttribute('font-size', source.preferred);
    node.removeAttribute('display');
    if (source.localName === 'path' && source.hasAttribute('stroke') && (source.parentElement?.ends || source.parentElement?.strength || source.parentElement?.dataset.from)) {
      const width = unit * +source.getAttribute('stroke-width');
      const role = selected.get(source.parentElement);
      const ring = source.parentElement.inner || source.parentElement.ring;
      let weight = Math.min(ink ? .96 : 1.8, Math.max(.36, width, ring?.minStroke || 0));
      if (role === 'selected') weight = 2.2;
      if (role === 'neighbour') weight = Math.max(.5, Math.min(1.1, width));
      node.setAttribute('stroke-width', weight / unit);
    }
    if (t) unit *= Math.hypot(t.a, t.b);
    if (source.children.length) {
      for (const child of source.children) copy(child, node, unit, text);
      if (!node.children.length) return;
    } else if (source.textContent) node.textContent = source.textContent;
    parent.append(node);
    return node;
  }
  const origin = isolate || (deepZoom(scale) && enclosingRing(width, height));
  if (origin) {
    const unit = scale * world(origin.element).a;
    const x = isolate ? width / 2 : origin.screen.e, y = isolate ? height / 2 : origin.screen.f;
    work.setAttribute('transform', 'translate(' + x + ' ' + y + ') scale(' + unit + ')');
    copy(origin.element, work, unit);
  } else if (gutter) {
    // The old title, key and ornaments belong to the original sheet.
    // A focused chart may have an extra transform around the plot.
    const plot = art.querySelector('.plot');
    const placement = world(plot.parentElement);
    if (!placement.isIdentity) work.setAttribute('transform', work.getAttribute('transform') + ' ' + placement);
    copy(plot, work, scale * placement.a);
  } else {
    for (const child of art.children) {
      if (!child.matches('defs, title, rect, .sheet-frame')) copy(child, work, scale);
    }
  }
  return svg;
}

// Use the same world coordinates as Zoom to trace, with space on the page
// for the caption. A different frame includes more context on one axis.
function outputFrame(bounds, ratio, rows, single, size) {
  const {left, top, right, bottom} = bounds;
  const w = right - left, h = bottom - top;
  const side = 1200, step = side / 28;
  const caption = rows ? (rows + .25) * step : 0;
  // In landscape the caption takes space from the short side. Compare
  // the usable scales so a round selection never flips due to rounding.
  const landscape = (side - caption) / h > side / w;
  const aspect = size ? size.width / size.height : ratio || (landscape ? Math.SQRT2 : Math.SQRT1_2);
  const gutter = ratio ? side * .06 : 0;
  const heading = ratio === Math.SQRT1_2 ? side * .08 : 0;
  const width = side * Math.max(aspect, 1) - 2 * gutter;
  const height = side * Math.max(1 / aspect, 1) - 2 * gutter - heading - caption;
  let scale = (gutter ? .98 : .90) * Math.min(width / w, height / h);
  if (single) scale = Math.min(scale, 36 / (world(single).a * single.em));
  return {width, height, step, gutter, heading, view: {
    width, height, scale, fitScale: snapshot.initial,
    cx: width / 2 - (left + right) * scale / 2,
    cy: height / 2 - (top + bottom) * scale / 2,
  }};
}

// Visibility is cached on the drawing. Restore it before every await,
// so making a proof can't change the live camera, hit areas or history.
async function framedCopy(area, ink, cancelled) {
  const loaded = new Set();
  while (!cancelled()) {
    const needed = area.view.layers = new Set();
    try {
      reveal(area.view);
      if (![...needed].some(ring => !loaded.has(ring))) return windowCopy(area, ink);
    } finally {
      reveal(snapshot.view, snapshot.margin);
    }
    for (const ring of needed) loaded.add(ring);
    await Promise.all([...needed].map(openInside));
  }
}
