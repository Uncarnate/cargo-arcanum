// Reuse the engraved border from --canvas poster. Its definitions have
// their own names so the chart's text paths and sigils stay intact.
function mountPoster(svg) {
  const paper = new DOMParser().parseFromString($('#poster-border').textContent, 'image/svg+xml');
  const border = paper.documentElement;
  svg.setAttribute('viewBox', border.getAttribute('viewBox'));
  svg.querySelector('defs').append(...border.querySelector('defs').children);
  const trim = border.querySelector('.poster');
  if (svg.classList.contains('focused')) trim.classList.add('selected');
  svg.append(trim);
  return trim;
}

function wholePoster() {
  const svg = vectorCopy();
  const {width, height} = svg.viewBox.baseVal;
  if (height > width) return svg;
  const plot = svg.querySelector('.plot');
  const heading = svg.querySelector('.heading'), summary = svg.querySelector('.summary');
  const key = svg.querySelector('.map-key');
  if (atlas) plot.setAttribute('transform', 'scale(' + 1000 / width + ')');
  svg.replaceChildren(svg.querySelector('title'), svg.querySelector('defs'), plot);
  const trim = mountPoster(svg);
  // Keep the original title sigil and move the key below the moon.
  const top = 'translate(0 ' + (height - svg.viewBox.baseVal.height) / 2 + ')';
  heading.setAttribute('transform', top);
  trim.append(heading);
  if (summary) {
    summary.setAttribute('transform', top);
    key.setAttribute('transform', 'translate(-162 604)');
    trim.append(summary, key);
  }
  return svg;
}

async function circlePoster(ring, wave, ink, cancelled) {
  // Choose the detail level at print resolution, independent of the
  // browser window or the zoom the reader happened to start from.
  const {a, e, f} = ring.position;
  const width = 2160, scale = width * .45 / (a * ring.radius);
  const view = {width, height: width, scale, fitScale: snapshot.initial,
    cx: width / 2 - e * scale, cy: width / 2 - f * scale};
  const svg = await framedCopy({view, width, height: width, isolate: ring}, ink, cancelled);
  if (cancelled()) return;
  svg.querySelector('[clip-path]').setAttribute('transform', 'translate(-500 -500) scale(' + 1000 / width + ')');
  const trim = mountPoster(svg);
  // A busy dial can have hundreds of names and several highlighted
  // neighbours. Point to the chosen spoke from just outside the rim.
  if (wave) {
    const {x, y} = midpoint(wave);
    const mark = svg.ownerDocument.createElementNS(svg.namespaceURI, 'path');
    mark.setAttribute('d', 'M0 -453Q2 -465 10 -469Q2 -470 0 -481Q-2 -470 -10 -469Q-2 -465 0 -453Z');
    mark.setAttribute('fill', '#f9e2af');
    mark.setAttribute('transform', 'rotate(' + Math.atan2(x, -y) * 180 / Math.PI + ')');
    trim.append(mark);
  }
  function lettering(text, y, size, colour) {
    if (!text) return;
    const label = svg.ownerDocument.createElementNS(svg.namespaceURI, 'text');
    const width = context(probe.canvas).measureText(text).width;
    label.textContent = text;
    label.setAttribute('font-size', Math.min(size, 84000 / width));
    label.setAttribute('y', y);
    label.setAttribute('fill', colour);
    trim.append(label);
  }
  const {functions, internal} = ring.element.parentElement.dataset;
  const counts = functions + (functions === '1' ? ' function' : ' functions') + ' · ' +
    internal + (internal === '1' ? ' internal call site' : ' internal call sites');
  lettering(currentPin.title, -630, 48, '#f9e2af');
  lettering(wave ? signature(currentPin.title) : counts, 651, 26, '#cdd6f4');
  return svg;
}
