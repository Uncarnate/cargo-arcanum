let moving = false, idle, pendingFrame;
const smallest = Number(stage.dataset.smallest);

function camera() {
  const rect = stage.getBoundingClientRect();
  const fitScale = Math.min(Math.max(1, rect.width) / frame.width, Math.max(1, rect.height) / frame.height);
  return {
    cx: rect.left + rect.width / 2 + x,
    cy: rect.top + rect.height / 2 + y,
    fitScale, scale: fitScale * zoom,
    // At full zoom the smallest badge fits across the short side of the stage.
    maxZoom: Math.min(rect.width, rect.height) / (fitScale * smallest),
  };
}

function showZoom() {
  const value = zoom >= 100 ? Math.round(zoom) + '×' : Math.round(zoom * 100) + '%';
  if ($('#fit').textContent !== value) $('#fit').textContent = value;
}

function paintMotion() {
  pendingFrame = null;
  const view = camera();
  moveBackdrop(view);
  if (pinnedCall() || (currentPin && !overlay.image)) emphasize();
  else if (currentPin) {
    // Reuse a pin's highlight while it still covers the visible map.
    const {left, top, factor} = project(overlay, view);
    if (left > 0 || top > 0 || left + factor * innerWidth < innerWidth ||
        top + factor * innerHeight < innerHeight) emphasize();
  }
  showZoom();
}

function paint(gesture = false) {
  clearTimeout(idle);
  if (gesture && snapshot) {
    if (!moving) {
      moving = true;
      clearTimeout(hoverTimer);
      caption.hidden = true;
      if (hint) overlay.image = null;
      hint = null;
      if (!currentPin) overlay.hidden = true;
      typeLabels.hidden = true;
    }
    pendingFrame ??= requestAnimationFrame(paintMotion);
    idle = setTimeout(settle, 360);
    return;
  }
  if (moving) {
    cancelAnimationFrame(pendingFrame);
    pendingFrame = null;
    moving = false;
    typeLabels.hidden = !signaturePaths.length;
    leavePreview();
  }
  draw();
  showZoom();
}

// A gesture changes the address in place, so Back still skips panning.
function settle() {
  framedId = 0;
  paint();
  if (!atlas) return;
  const url = moduleUrl(locationId);
  if (url !== location.href) history.replaceState(bookmark(), '', url);
}

function magnify(factor, px = 0, py = 0, gesture = false) {
  if (!snapshot) return;
  // A resize or explicit framing can put the camera beyond this limit.
  const limit = Math.max(zoom, snapshot.view.maxZoom);
  const next = Math.max(0.5, Math.min(limit, zoom * factor));
  if (next === zoom) return;
  x = px + (x - px) * next / zoom;
  y = py + (y - py) * next / zoom;
  zoom = next;
  if (gesture) paint(true);
  else settle();
}
function fit(redraw = paint) {
  framedId = 0;
  setSignaturePaths([]);
  showingTraces = false;
  x = y = 0;
  zoom = 1;
  redraw();
}
$('#in').onclick = () => magnify(1.5);
$('#out').onclick = () => magnify(1 / 1.5);
$('#fit').onclick = () => fit(settle);

// Keep the same point under the centre. The pan offsets are in pixels,
// so they scale with the fitted drawing, including when going Back.
function reframe(previousFit) {
  const ratio = camera().fitScale / previousFit;
  x *= ratio;
  y *= ratio;
  paint();
  revealHeading();
}
window.addEventListener('resize', () => {
  if (!printing && snapshot) reframe(snapshot.view.fitScale);
});
window.addEventListener('keydown', event => {
  if (!art || event.isComposing || event.ctrlKey || event.metaKey || event.altKey || $('dialog[open]')) return;
  if (event.target instanceof HTMLInputElement) return;
  if (event.key === '?') { event.preventDefault(); $('#legend').click(); return }
  if (event.key === '/') { event.preventDefault(); $('#find').click(); return }
  if (event.key.toLowerCase() === 't' && types.size) { event.preventDefault(); openSearch(['type', 'trait']); return }
  if (event.key === 'Escape') return pin('');
  if (event.target instanceof HTMLSelectElement) return;
  if (relations.contains(event.target)) {
    if (event.key.startsWith('Arrow')) return;
    if (event.key === 'Enter' && event.shiftKey && event.target instanceof HTMLButtonElement) {
      return pressRow(event, event.target);
    }
  }
  switch (event.key) {
    case '0': return fit(settle);
    case '+': case '=': return magnify(1.5);
    case '-': return magnify(1 / 1.5);
    case 'ArrowLeft': x += 50; break;
    case 'ArrowRight': x -= 50; break;
    case 'ArrowUp': y += 50; break;
    case 'ArrowDown': y -= 50; break;
    default: return;
  }
  event.preventDefault();
  settle();
});
function zoomAt(factor, pointer) {
  ++request;
  const rect = stage.getBoundingClientRect();
  magnify(factor, pointer.clientX - rect.left - rect.width / 2, pointer.clientY - rect.top - rect.height / 2, true);
}
stage.addEventListener('wheel', e => {
  if (e.ctrlKey || e.metaKey || !e.deltaY) return;
  zoomAt(Math.exp(-e.deltaY * (e.deltaMode ? 0.05 : 0.002)), e);
}, {passive: true});
const pointers = new Map();
let tap;
stage.onpointerdown = e => {
  if (e.button !== 0) return;
  ++request;
  clearTimeout(hoverTimer);
  stage.setPointerCapture(e.pointerId);
  pointers.set(e.pointerId, e);
  tap = pointers.size === 1 ? e : null;
};
stage.onpointercancel = e => {
  pointers.delete(e.pointerId);
  tap = null;
};

// Pointer capture gives the stage the click. Use the original target,
// but wait for that click before putting a dialog under the user's finger.
stage.onclick = async () => {
  if (!tap) return;
  if (moving) settle();
  const pointer = tap;
  tap = null;
  const target = pick(pointer);
  const extend = pointer.shiftKey;
  if (!target) return extend ? undefined : pin('');
  const link = target.closest('[data-from]');
  const local = target.closest('[data-trace]');
  const subject = target.closest(atlas ? '[data-functions] > [data-kind]' : '[data-kind]');
  const label = subject?.module?.label || subject?.querySelector('title').textContent;
  if (target.dataset.owner) return showType(target.dataset.owner);
  const selection = target.nodeId != null ? target : local;
  // The artwork selects. Only explicit controls move the camera.
  if (target.address) {
    const token = ++request;
    await openInside(target.host);
    if (token !== request) return;
  }
  const item = selection || link || target.full?.label || label;
  if (!extend && pins.size === 1 && typeof item === 'string' && pins.has(item)) pin('');
  else pin(item, extend);
};
stage.onlostpointercapture = e => pointers.delete(e.pointerId);
stage.onpointerleave = () => { if (!moving) leavePreview() };
stage.onpointermove = e => {
  const prev = pointers.get(e.pointerId);
  if (!prev) {
    if (!moving && e.pointerType !== 'touch') {
      const hit = pick(e);
      stage.style.cursor = hit ? 'pointer' : '';
      preview(hit);
    }
    return;
  }
  if (tap && Math.hypot(e.clientX - tap.clientX, e.clientY - tap.clientY) <= 5) return;
  tap = null;
  pointers.set(e.pointerId, e);
  if (pointers.size === 1) {
    x += e.clientX - prev.clientX;
    y += e.clientY - prev.clientY;
    paint(true);
  } else if (pointers.size === 2) {
    const other = [...pointers.values()].find(p => p !== e);
    const distance = p => Math.hypot(other.clientX - p.clientX, other.clientY - p.clientY);
    zoomAt(distance(e) / Math.max(1, distance(prev)), other);
  }
};
