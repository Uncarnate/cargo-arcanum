// Write only the primitives emitted by src/svg.rs. PDF uses cubic
// Béziers for both the circular arcs and the quadratic pen strokes.
const pdfNumber = n => +n.toFixed(6);
const pdfNumbers = (...values) => values.map(pdfNumber).join(' ');

function pdfArc(cx, cy, r, start, angle) {
  const pieces = Math.ceil(Math.abs(angle) / (Math.PI / 2));
  const span = angle / pieces, k = 4 / 3 * Math.tan(span / 4);
  let path = '';
  let x = r * Math.cos(start), y = r * Math.sin(start);
  for (let i = 1; i <= pieces; i++) {
    const next = start + i * span, u = r * Math.cos(next), v = r * Math.sin(next);
    path += pdfNumbers(cx + x - k*y, cy + y + k*x, cx + u + k*v, cy + v - k*u, cx + u, cy + v) + ' c ';
    x = u;
    y = v;
  }
  return path;
}

function pdfPath(el) {
  if (el.localName === 'rect') {
    return pdfNumbers(...['x','y','width','height'].map(name => +el.getAttribute(name))) + ' re ';
  }
  if (el.localName === 'circle') {
    const cx = +el.getAttribute('cx'), cy = +el.getAttribute('cy'), r = +el.getAttribute('r');
    return pdfNumbers(cx + r, cy) + ' m ' + pdfArc(cx, cy, r, 0, Math.PI * 2) + 'h ';
  }
  const tokens = el.getAttribute('d').match(/[+-]?(?:\d*\.)?\d+(?:[Ee][+-]?\d+)?|[A-Za-z]/g);
  let i = 0, x = 0, y = 0, px, py, op, path = '';
  const number = () => +tokens[i++];
  while (i < tokens.length) {
    if (/[A-Za-z]/.test(tokens[i][0])) op = tokens[i++];
    if (op === 'M' || op === 'L' || op === 'H' || op === 'V') {
      if (op !== 'V') x = number();
      if (op !== 'H') y = number();
      path += pdfNumbers(x, y) + (op === 'M' ? ' m ' : ' l ');
      if (op === 'M') op = 'L';
    } else if (op === 'C' || op === 'S') {
      const a = op === 'C' ? number() : 2*x - px, b = op === 'C' ? number() : 2*y - py;
      px = number();
      py = number();
      x = number();
      y = number();
      path += pdfNumbers(a, b, px, py, x, y) + ' c ';
      continue;
    } else if (op === 'Q') {
      const u = 2 * number(), v = 2 * number(), a = number(), b = number();
      path += pdfNumbers((x+u)/3, (y+v)/3, (a+u)/3, (b+v)/3, a, b) + ' c ';
      x = a;
      y = b;
    } else if (op === 'A') {
      const r = number();
      if (number() !== r || number() !== 0) throw Error('Expected a circular arc');
      const large = number(), sweep = number(), a = number(), b = number();
      const dx = a - x, dy = b - y, d = dx*dx + dy*dy;
      if (!d) continue;
      const k = (large === sweep ? -1 : 1) * Math.sqrt(Math.max(0, r*r/d - .25));
      const cx = (a+x)/2 - dy*k, cy = (b+y)/2 + dx*k;
      const start = Math.atan2(y-cy, x-cx);
      let span = Math.atan2(b-cy, a-cx) - start;
      if (sweep && span < 0) span += 2*Math.PI;
      if (!sweep && span > 0) span -= 2*Math.PI;
      path += pdfArc(cx, cy, Math.hypot(x-cx, y-cy), start, span);
      x = a;
      y = b;
    } else if (op === 'Z') {
      path += 'h ';
      op = null;
    } else throw Error('Unknown path command ' + op);
    px = x;
    py = y;
  }
  return path;
}

// Each page uses the same embedded Almendra as its proof. Keeping the
// Unicode mapping also lets a PDF reader search and copy the lettering.
const pdfHex = n => n.toString(16).padStart(4, '0');

function pdfFont(svg, metrics, add, stream) {
  const base64 = svg.querySelector('#lettering style').textContent.split('base64,')[1].split(')')[0];
  const bytes = Uint8Array.from(atob(base64), c => c.charCodeAt(0));
  const file = stream(bytes, '/Length1 ' + bytes.length);
  const descriptor = add('<< /Type /FontDescriptor /FontName /Almendra-Italic /Flags 68 /StemV 80 ' +
    '/ItalicAngle ' + metrics.angle + ' /CapHeight ' + metrics.cap + ' /Ascent ' + metrics.ascent +
    ' /Descent ' + metrics.descent + ' /FontBBox [' + metrics.bbox.join(' ') + '] /FontFile2 ' + file + ' >>');
  const glyphs = Object.entries(metrics.glyphs).sort((a, b) => a[1][0] - b[1][0]);
  const widths = glyphs.map(([, [id, w]]) => id + ' [' + w + ']').join(' ');
  const info = '/CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >>';
  const descendant = add('<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Almendra-Italic ' + info +
    ' /CIDToGIDMap /Identity /W [' + widths + '] /FontDescriptor ' + descriptor + ' >>');
  let map = '/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n' + info + ' def\n' +
    '/CMapName /Almendra def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <ffff>\nendcodespacerange\n';
  for (let i = 0; i < glyphs.length; i += 100) {
    const rows = glyphs.slice(i, i + 100);
    map += rows.length + ' beginbfchar\n';
    for (const [ch, [id]] of rows) map += '<' + pdfHex(id) + '> <' + pdfHex(ch.charCodeAt(0)) + '>\n';
    map += 'endbfchar\n';
  }
  map += 'endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend';
  return add('<< /Type /Font /Subtype /Type0 /BaseFont /Almendra-Italic /Encoding /Identity-H ' +
    '/DescendantFonts [' + descendant + '] /ToUnicode ' + stream(map) + ' >>');
}

// The browser already knows where each letter sits on its curved
// baseline. Measure just the labels and their arcs in a hidden SVG.
function pdfLabels(svg, glyphs, images, stream) {
  const complete = !svg.querySelector('#viewport') || !!svg.querySelector('.poster');
  const layer = svg.cloneNode(false);
  layer.style.cssText = 'position:fixed;visibility:hidden;top:0;left:0;font-variant-ligatures:none';
  const defs = document.createElementNS(svg.namespaceURI, 'defs');
  for (const path of svg.querySelectorAll('defs > path[id]')) defs.append(path.cloneNode(false));
  layer.append(defs);
  const labels = new Map(), fallback = new Map();
  for (const el of svg.querySelectorAll('text')) {
    const copy = el.cloneNode(true);
    layer.append(copy);
    labels.set(el, copy);
  }
  // A name can use characters outside Almendra. Preserve the local
  // fallback as a reusable stencil in the same ink as the rest of the name.
  function stencil(ch) {
    if (fallback.has(ch)) return fallback.get(ch);
    const canvas = document.createElement('canvas');
    canvas.width = canvas.height = 384;
    const ctx = canvas.getContext('2d');
    ctx.font = 'italic 256px Almendra, serif';
    ctx.fillText(ch, 64, 288);
    const rgba = ctx.getImageData(0, 0, 384, 384).data;
    const bits = new Uint8Array(384 * 384 / 8);
    for (let i = 0; i < bits.length * 8; i++) {
      if (rgba[4*i+3] > 127) bits[i >> 3] |= 128 >> (i & 7);
    }
    const name = '/G' + fallback.size;
    images.push(name + ' ' + stream(bits, '/Type /XObject /Subtype /Image /ImageMask true ' +
      '/Width 384 /Height 384 /BitsPerComponent 1 /Decode [1 0]'));
    fallback.set(ch, name);
    return name;
  }
  document.body.append(layer);
  try {
    for (const [el, text] of labels) {
      const size = +el.getAttribute('font-size');
      const count = text.getNumberOfChars();
      let line = '', i = 0, writing = false, textOnly = true;
      for (const ch of text.textContent) {
        if (i >= count) break;
        const {x, y} = text.getStartPositionOfChar(i);
        const angle = text.getRotationOfChar(i) * Math.PI / 180;
        const u = Math.cos(angle), v = Math.sin(angle);
        const matrix = pdfNumbers(u, v, v, -u, x, y);
        if (glyphs[ch]) {
          if (!writing) line += 'BT /F ' + pdfNumber(size) + ' Tf ';
          line += matrix + ' Tm <' + pdfHex(glyphs[ch][0]) + '> Tj ';
          writing = true;
        } else {
          if (writing) line += 'ET ';
          writing = false;
          textOnly = false;
          line += 'q ' + matrix + ' cm ' + pdfNumbers(size, 0, 0, size, 0, 0) + ' cm ';
          // The call separator is the only symbol Arcanum adds that
          // isn't in Almendra. Keep it sharp even on a large poster.
          line += ch === '→' ?
            '.2 .15 m .7 .15 l .6 .05 l .66 .05 l .8 .17 l .66 .29 l .6 .29 l .7 .19 l .2 .19 l h f Q ' :
            '1.5 0 0 1.5 -.25 -.375 cm ' + stencil(ch) + ' Do Q ';
        }
        i += ch.length;
      }
      if (writing) line += 'ET';
      // PDF readers can mistake individually rotated letters for
      // separate lines. Keep whole inscriptions in reading order, but
      // don't substitute a full name for the visible part of a crop.
      if (complete && textOnly && line) {
        const utf16 = text.textContent.split('').map(c => pdfHex(c.charCodeAt(0))).join('');
        line = '/Span << /ActualText <feff' + utf16 + '> >> BDC ' + line + ' EMC';
      }
      labels.set(el, line);
    }
  } finally {
    layer.remove();
  }
  return labels;
}

function pdfColour(colour) {
  if (colour === '#000' || colour === 'black') return '0 0 0';
  if (colour === 'white') return '1 1 1';
  return pdfNumbers(...colour.slice(1).match(/../g).map(byte => parseInt(byte, 16) / 255));
}

// Only the two layers lifted by dimSurroundings need isolated groups.
// Otherwise dense bundles would get darker with every overlapping line.
function pdfArtwork(svg, labels, size, states, groups) {
  const box = svg.viewBox.baseVal, scale = size.width / box.width;
  const clip = svg.querySelector('#viewport rect');
  function paint(el, colour) {
    if (el.getAttribute('display') === 'none') return '';
    colour = el.getAttribute('color') || colour;
    const m = transform(el);
    let body = '';
    const tag = el.localName;
    if (tag === 'svg' || tag === 'g') {
      for (const child of el.children) body += paint(child, colour);
      if (!body) return '';
      if (el.hasAttribute('opacity')) {
        const bounds = clip && el.parentElement.hasAttribute('clip-path') ?
          [0, 0, +clip.getAttribute('width'), +clip.getAttribute('height')] :
          [box.x, box.y, box.x + box.width, box.y + box.height];
        const name = '/Layer' + groups.length;
        groups.push({name, bounds, body});
        body = name + ' Do\n';
      }
      if (el.hasAttribute('clip-path')) body = pdfPath(clip) + 'W n\n' + body;
    } else if (tag === 'use') {
      body = paint(svg.getElementById(el.href.baseVal.slice(1)), colour);
    } else if (tag === 'path' || tag === 'circle' || tag === 'rect' || tag === 'text') {
      const stroke = el.getAttribute('stroke');
      const ink = stroke || el.getAttribute('fill');
      if (!ink) return '';
      body = pdfColour(ink === 'currentColor' ? colour : ink);
      if (stroke) {
        body += ' RG ' + pdfNumber(+el.getAttribute('stroke-width')) + ' w ' + pdfPath(el) + 'S\n';
      } else body += ' rg ' + (tag === 'text' ? labels.get(el) : pdfPath(el) + 'f') + '\n';
    } else return '';
    const opacity = el.getAttribute('opacity') || el.getAttribute('stroke-opacity');
    if (!m && !opacity && !el.hasAttribute('clip-path')) return body;
    let prefix = 'q ';
    if (m) prefix += pdfNumbers(m.a, m.b, m.c, m.d, m.e, m.f) + ' cm ';
    if (opacity) {
      const fill = el.getAttribute('opacity') || el.getAttribute('fill-opacity');
      const alpha = '/CA ' + opacity + (fill ? ' /ca ' + fill : '');
      if (!states.has(alpha)) states.set(alpha, '/A' + states.size);
      prefix += states.get(alpha) + ' gs ';
    }
    return prefix + body + 'Q\n';
  }
  return '1 J 1 j ' + pdfNumbers(scale, 0, 0, -scale, -box.x * scale, size.height + box.y * scale) +
    ' cm\n' + paint(svg, 'black');
}

// A single-page PDF. Count bytes, including the binary streams, when
// recording the object offsets for the cross-reference table.
async function pdfFile(svg, size, cancelled) {
  const objects = [null, '<< /Type /Catalog /Pages 2 0 R >>', '<< /Type /Pages /Kids [3 0 R] /Count 1 >>', null];
  const add = body => (objects.push(body) - 1) + ' 0 R';
  function stream(data, params = '') {
    const blob = new Blob([data]);
    return add(new Blob(['<< ' + params + ' /Length ' + blob.size + ' >>\nstream\n', blob, '\nendstream']));
  }
  async function compress(data, params = '') {
    const zip = new Blob([data]).stream().pipeThrough(new CompressionStream('deflate'));
    return stream(await new Response(zip).blob(), params + ' /Filter /FlateDecode');
  }
  const metrics = JSON.parse($('#pdf-font').textContent);
  const font = pdfFont(svg, metrics, add, stream);
  const images = [], groups = [], states = new Map();
  const labels = pdfLabels(svg, metrics.glyphs, images, stream);
  const artwork = pdfArtwork(svg, labels, size, states, groups);
  const resources = () => '/Resources << /Font << /F ' + font + ' >> /ExtGState << ' +
    [...states].map(([alpha, name]) => name + ' << ' + alpha + ' >>').join(' ') +
    ' >> /XObject << ' + images.join(' ') + ' >> >>';
  for (const {name, bounds, body} of groups) {
    if (cancelled()) return;
    const form = await compress(body, '/Type /XObject /Subtype /Form /BBox [' + pdfNumbers(...bounds) +
      '] /Group << /S /Transparency /I true /CS /DeviceRGB >> ' + resources());
    images.push(name + ' ' + form);
  }
  const content = await compress(artwork);
  objects[3] = '<< /Type /Page /Parent 2 0 R /MediaBox [0 0 ' + pdfNumbers(size.width, size.height) +
    '] /Contents ' + content + ' ' + resources() + ' >>';
  const parts = [new Blob(['%PDF-1.7\n%', Uint8Array.of(226, 227, 207, 211), '\n'])];
  let offset = parts[0].size, xref = 'xref\n0 ' + objects.length + '\n0000000000 65535 f \n';
  for (let i = 1; i < objects.length; i++) {
    const part = new Blob([i + ' 0 obj\n', objects[i], '\nendobj\n']);
    parts.push(part);
    xref += String(offset).padStart(10, '0') + ' 00000 n \n';
    offset += part.size;
  }
  parts.push(xref + 'trailer\n<< /Size ' + objects.length + ' /Root 1 0 R >>\nstartxref\n' + offset + '\n%%EOF\n');
  return new Blob(parts, {type: 'application/pdf'});
}
