// Stream scanlines from the vector proof in strips. An A0 print at 300
// ppi would need a 558 MB canvas, beyond some browsers' canvas limits.
// Writing the PNG chunks also lets us record the actual print density.
async function pngFile(image, {width, height, density}, cancelled, progress) {
  await image.decode();
  if (cancelled()) return;
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = Math.min(height, Math.floor(2000000 / width));
  const ctx = canvas.getContext('2d', {willReadFrequently: true});
  const transparent = image.classList.contains('transparent');
  ctx.fillStyle = image.style.backgroundColor;
  const zip = new CompressionStream('deflate');
  const writer = zip.writable.getWriter();
  const data = new Response(zip.readable).arrayBuffer();
  const stride = 4 * width;
  for (let y = 0; y < height; y += canvas.height) {
    if (cancelled()) break;
    const rows = Math.min(canvas.height, height - y);
    // Antialiasing at a fractional SVG edge can otherwise leave a
    // hairline of translucent pixels on an opaque print.
    if (transparent) ctx.clearRect(0, 0, width, rows);
    else ctx.fillRect(0, 0, width, rows);
    ctx.drawImage(image, 0, -y, width, height);
    const pixels = ctx.getImageData(0, 0, width, rows).data;
    // Each RGBA row begins with filter type 0.
    const strip = new Uint8Array(rows * (stride + 1));
    for (let row = 0; row < rows; row++) {
      strip.set(pixels.subarray(row * stride, (row + 1) * stride), row * (stride + 1) + 1);
    }
    await writer.write(strip);
    if (y + rows < height && !cancelled()) {
      progress((y + rows) / height);
      await new Promise(resolve => setTimeout(resolve, 0));
    }
  }
  await writer.close();
  if (cancelled()) return;

  const parts = [Uint8Array.of(137, 80, 78, 71, 13, 10, 26, 10)];
  const word = n => Uint8Array.of(n >>> 24, n >>> 16, n >>> 8, n);
  const table = Uint32Array.from({length: 256}, (_, n) => {
    for (let i = 0; i < 8; i++) n = (n >>> 1) ^ (n & 1 ? 0xedb88320 : 0);
    return n;
  });
  function chunk(name, bytes) {
    const type = new TextEncoder().encode(name);
    let crc = -1;
    for (const part of [type, bytes]) {
      for (const byte of part) crc = table[(crc ^ byte) & 255] ^ (crc >>> 8);
    }
    parts.push(word(bytes.length), type, bytes, word(~crc));
  }
  chunk('IHDR', Uint8Array.of(...word(width), ...word(height), 8, 6, 0, 0, 0));
  if (density) {
    const ppm = word(Math.round(density / .0254));
    chunk('pHYs', Uint8Array.of(...ppm, ...ppm, 1));
  }
  chunk('IDAT', new Uint8Array(await data));
  chunk('IEND', new Uint8Array());
  return new Blob(parts, {type: 'image/png'});
}
