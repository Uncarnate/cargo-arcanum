function blend(a, b, u) {
  // Interpolate magnification in stops. A fixed point on the chart
  // follows the line between its two screen positions.
  const s = a[2] * (b[2] / a[2]) ** u;
  const k = a[2] === b[2] ? u : (s - a[2]) / (b[2] - a[2]);
  return [
    (a[2] * a[0] * (1 - k) + b[2] * b[0] * k) / s,
    (a[2] * a[1] * (1 - k) + b[2] * b[1] * k) / s,
    s,
  ];
}
function move(t, start, end) {
  const u = Math.min(1, Math.max(0, (t - start) / (end - start)));
  return u - Math.sin(2 * Math.PI * u) / (2 * Math.PI);
}

function cameraMoves({ vertical, ramp, len, ends, lib, bin, firstLen, lastLen }) {
  const pi = Math.PI;
  const home = dialShot(lib, 620);
  const top = lib.position.f - lib.position.a * lib.radius;
  const bottom = bin.position.f + bin.position.a * bin.radius;
  const both = [lib.position.e * 0.8, (top + bottom) / 2, (vertical ? 642 : 666) / (bottom - top)];
  const main = ends[0].closeup(vertical ? 47 : 49, 1.3);
  const query = dialShot(ends[1].wave.ring, vertical ? 245 : 263);
  const all = ends[1].closeup(vertical ? 49 : 54, 0.77);
  function pose(t) {
    let state = home;
    for (const [start, end, to] of [
      [1.37, 4, both],
      [3.97, 7.2, main],
      [7.25, 10.85, both],
      [11.02, 14.73, query],
      [14.85, 17.26, all],
      [17.96, 21.7, home],
    ]) {
      const u = move(t, start, end);
      if (!u) break;
      if (u >= 1) state = to;
      else state = blend(state, to, u);
    }
    let [cx, cy, s] = state;
    const p = (t * 2 * pi) / 24;
    s *= 1 + 0.046 * Math.sin(p * 3 + 0.8);
    const shoot = (a, b, d, e) => ramp(t, a, b) * (1 - ramp(t, d, e));
    const tx =
      (vertical ? 358 : 871) +
      12 * Math.cos(3 * p + 0.4) -
      (vertical ? 34 : 16) * shoot(12, 13.9, 15.33, 16.74);
    const ty =
      (vertical ? 788 : 360) +
      11 * Math.sin(3 * p - 0.7) -
      (vertical ? 50 : 41) * shoot(5.95, 7.48, 8.71, 9.64) -
      (vertical ? 35 : 24) * shoot(12, 13.96, 14.5, 16.03);
    const focus =
      (0.78 - 0.25 * shoot(9.2, 10.38, 11.91, 13.35)) *
      ramp(t, 6.93, 7.03) *
      (1 - ramp(t, 18.63, 19.01));
    return [cx, cy, s, tx, ty, focus];
  }
  // Aim a flash at each rim. Match the velocity on both sides of
  // the crossing, even when the map has moved the two crates apart.
  const speed = (lastLen - firstLen) / (11.14 - 10.28);
  const positions = [
    [7.5, 0, 0],
    [10.28, firstLen, Math.min(speed, (2.6 * firstLen) / (10.28 - 7.5))],
    [11.14, lastLen, Math.min(speed, (2.6 * (len - lastLen)) / (14.98 - 11.14))],
    [14.98, len, 0],
  ];
  function distance(t) {
    if (t <= positions[0][0]) return 0;
    for (let i = 1; i < positions.length; i++) {
      const [a, b, m] = positions[i - 1],
        [c, d, n] = positions[i];
      if (t > c) continue;
      const u = (t - a) / (c - a);
      return b + (d - b) * u * u * (3 - 2 * u) + (c - a) * u * (1 - u) * (m * (1 - u) - n * u);
    }
    return len;
  }
  const project = (v, [a, b]) => [v.cx + a * v.scale, v.cy + b * v.scale];
  return { pose, distance, project };
}

function motionBlur({ px, canvas, ctx: c, clamp, ramp }, pose) {
  // Use a short shutter on fast portions of the move only. The map is
  // planar, so projecting the same chart at neighbouring instants traces
  // the in-frame motion of each line exactly. Type and glints stay sharp.
  const aux = document.createElement('canvas');
  aux.width = canvas.width;
  aux.height = canvas.height;
  const a = aux.getContext('2d', { alpha: false, willReadFrequently: true });
  function shutter(t, v) {
    const exposure = 0.265 / 60;
    const left = pose(t - exposure / 2),
      right = pose(t + exposure / 2);
    let speed = Math.abs((right[2] - left[2]) / v.scale) * 430;
    speed += Math.hypot((right[0] - left[0]) * v.scale, (right[1] - left[1]) * v.scale);
    if (speed < 0.48) return;
    const n = 2 * Math.ceil(clamp((speed * px) / 4.4, 1, 3)) + 1;
    a.save();
    a.resetTransform();
    a.drawImage(canvas, 0, 0);
    let k = 1;
    for (let i = 1; i < n; i++) {
      const time = t + (exposure * (i % 2 ? -1 : 1) * Math.ceil(i / 2)) / n;
      const [x, y, s, tx, ty] = pose(time),
        gain = s / v.scale;
      const dx = (tx - x * s - v.cx * gain) * px,
        dy = (ty - y * s - v.cy * gain) * px;
      a.globalAlpha = 1 / ++k;
      a.drawImage(canvas, dx, dy, canvas.width * gain, canvas.height * gain);
    }
    a.restore();
    c.save();
    c.resetTransform();
    c.globalAlpha = ramp(speed, 0.48, 1.72);
    c.drawImage(aux, 0, 0);
    c.restore();
  }
  return shutter;
}
