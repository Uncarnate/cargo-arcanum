function cameraMoves({ W, H, vertical, clamp, mix, ramp, ease, len, along }) {
  const pi = Math.PI;
  const home = [vertical ? 76 : 79, -72, vertical ? 3.25 : 3.27],
    both = [61, 57, vertical ? 0.991 : 1.034];
  const main = [11.68, 304.72, vertical ? 41 : 42];
  const query = [147.9, -130.82, vertical ? 12.2 : 13.2];
  const all = [157.5, -132.27, vertical ? 104 : 111];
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
    const u = clamp((t - start) / (end - start));
    return u - Math.sin(2 * pi * u) / (2 * pi);
  }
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
  const positions = [
    [7.5, 0, 0],
    [8, 2, 9],
    [8.6, 13, 28],
    [9.26, 44, 68],
    [10.5, 165, 136],
    [11.25, 260, 122],
    [12.25, 377, 100],
    [13.1, 445, 63],
    [14, 491, 46],
    [14.75, 525, 36],
    [15.08, len, 0],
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
