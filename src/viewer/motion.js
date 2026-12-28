// Keep the last complete view in place throughout a wheel or drag gesture.
// At deep zoom the original sheet provides context beyond the cropped view.
let paper, snapshot;

function render(canvas, view, width, height, cx, cy) {
  const density = Math.min(devicePixelRatio, 4096 / Math.max(width, height));
  canvas.width = Math.ceil(width * density);
  canvas.height = Math.ceil(height * density);
  const ctx = context(canvas);
  ctx.fillStyle = paper;
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  const scale = view.scale * density;
  ctx.setTransform(scale, 0, 0, scale, cx * density, cy * density);
  reveal(view, Math.max(0, cx - view.cx));
  for (const ring of rings.values()) {
    if (ring.hidden) continue;
    // Give the first wheel gesture some headroom before resampling.
    if (ring.compact) texture(ctx, ring, Math.max(scale, view.fitScale * 3.5));
  }
  paintGroup(ctx, art, view.scale);
  canvas.image = {scale, cx: cx * density, cy: cy * density};
}

function project(canvas, view) {
  const image = canvas.image;
  const factor = view.scale / image.scale;
  const left = view.cx - image.cx * factor, top = view.cy - image.cy * factor;
  canvas.style.transform = 'translate3d(' + left + 'px,' + top + 'px,0) scale(' + factor + ')';
}

function moveBackdrop(view) {
  project(sheet, view);
  if (!detail.hidden) project(detail, view);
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
    }
    // A newly loaded child may already be readable at fit. Decide which
    // canvas to show from this view, before using its hit areas.
    if (zoom === 1) reveal(view);
    detail.hidden = zoom === 1 && ![...rings.values()].some(r => r.mini && !r.hidden);
    const margin = detail.hidden ? 0 : Math.round(Math.min(innerWidth, innerHeight) * .125);
    if (!detail.hidden) {
      render(detail, view, innerWidth + margin * 2, innerHeight + margin * 2, view.cx + margin, view.cy + margin);
    }
    snapshot = {theme: palette.value, key, initial: scene.scale, view, margin,
      width: innerWidth, height: innerHeight};
    moveBackdrop(view);
    if (activeTrace || currentPin) refreshHighlights();
    updateLocation();
  }
  emphasize();
}
