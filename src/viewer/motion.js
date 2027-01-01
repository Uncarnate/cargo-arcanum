// Keep the last complete view in place throughout a wheel or drag gesture.
let paper, snapshot;
const surround = $('#surround');

// Pull back around the screen centre without allocating a larger canvas.
function widerView({scale, cx, cy, fitScale}) {
  return {scale: scale / 2, cx: cx / 2 + innerWidth / 4, cy: cy / 2 + innerHeight / 4, fitScale};
}

function render(canvas, view, width, height, cx, cy) {
  const margin = Math.max(0, cx - view.cx);
  reveal(view, margin);
  // A deep link skips the wider views. While the next layer loads, use
  // the provisional frame for context without requesting extra layers.
  let scene = view;
  if (canvas === detail && !surround.image && zoom >= 4 && queue.size) {
    scene = widerView(view);
    scene.layers = new Set();
    cx = scene.cx + margin;
    cy = scene.cy + margin;
    reveal(scene, margin);
  }
  const density = Math.min(devicePixelRatio, 4096 / Math.max(width, height));
  const w = Math.ceil(width * density), h = Math.ceil(height * density);
  if (canvas.width !== w) canvas.width = w;
  if (canvas.height !== h) canvas.height = h;
  const ctx = context(canvas);
  ctx.resetTransform();
  ctx.fillStyle = paper;
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  const scale = scene.scale * density;
  canvas.image = {scale, cx: cx * density, cy: cy * density, level: scene.scale};
  setProjection(ctx, canvas.image);
  for (const ring of rings.values()) {
    if (ring.hidden) continue;
    // Give the first wheel gesture some headroom before resampling.
    if (ring.compact) texture(ctx, ring, Math.max(scale, view.fitScale * 3.5));
  }
  paintGroup(ctx, art, scene.scale);
  if (scene !== view) reveal(view, margin);
}

function project(canvas, view) {
  const image = canvas.image;
  const factor = view.scale / image.scale;
  const left = view.cx - image.cx * factor, top = view.cy - image.cy * factor;
  canvas.style.transform = 'translate3d(' + left + 'px,' + top + 'px,0) scale(' + factor + ')';
  return {left, top, factor};
}

function moveBackdrop(view) {
  project(sheet, view);
  surround.hidden = !moving || !surround.image || detail.hidden;
  if (!surround.hidden) project(surround, view);
  if (!detail.hidden) project(detail, view);
}

// When zooming back out, the fitted sheet can be hundreds of times too
// small. Keep one reduced copy of a wider view from the way in.
function saveSurround(view) {
  if (surround.image && view.scale <= surround.image.level) surround.image = null;
  if (detail.hidden || view.scale <= detail.image.level || detail.image.level < view.fitScale * 2) return;
  if (surround.image && view.scale < surround.image.level * 2) return;
  const ratio = Math.min(1, 768 / Math.max(detail.width, detail.height));
  surround.width = Math.ceil(detail.width * ratio);
  surround.height = Math.ceil(detail.height * ratio);
  surround.getContext('2d').drawImage(detail, 0, 0, detail.width * ratio, detail.height * ratio);
  const {scale, cx, cy, level} = detail.image;
  surround.image = {scale: scale * ratio, cx: cx * ratio, cy: cy * ratio, level};
}

function draw() {
  if (!art || printing) return;
  const view = camera();
  const key = [view.cx, view.cy, view.scale, innerWidth, innerHeight, devicePixelRatio, palette.value]
    .map(n => typeof n === 'number' ? n.toFixed(6) : n).join();
  if (snapshot?.key !== key) {
    paper = getComputedStyle(root).getPropertyValue('--page');
    const scene = {cx: innerWidth / 2, cy: innerHeight / 2, scale: view.fitScale, fitScale: view.fitScale};
    if (!snapshot || snapshot.theme !== palette.value ||
        snapshot.initial !== scene.scale) {
      const w = frame.width * scene.scale, h = frame.height * scene.scale;
      render(sheet, scene, w, h, w / 2, h / 2);
      surround.image = null;
    } else saveSurround(view);
    // A newly loaded child may already be readable at fit. Decide which
    // canvas to show from this view, before using its hit areas.
    if (zoom === 1) reveal(view);
    detail.hidden = zoom === 1 && ![...rings.values()].some(r => r.mini && !r.hidden);
    // A fractional device pixel here would resample the entire settled canvas.
    const margin = detail.hidden ? 0 :
      Math.round(Math.min(innerWidth, innerHeight) * .125 * devicePixelRatio) / devicePixelRatio;
    if (!detail.hidden) {
      render(detail, view, innerWidth + margin * 2, innerHeight + margin * 2, view.cx + margin, view.cy + margin);
    }
    snapshot = {theme: palette.value, key, initial: scene.scale, view, margin,
      width: innerWidth, height: innerHeight};
    if (activeTrace || currentPin) refreshHighlights();
    updateLocation();
  }
  moveBackdrop(view);
  emphasize();
}
