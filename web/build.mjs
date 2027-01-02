import { execFileSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { createHash } from 'node:crypto';
import { renderShare, writeShare } from './share.mjs';
import { page } from './page.mjs';
import { privacy } from './privacy.mjs';
import { localDownloads } from './downloads.mjs';
import { farmPieces } from './art.mjs';

// Check the file and the install copy before enabling either platform.
const release = {
  Mac: { released: true, tag: 'v0.1.0', file: 'Floxxy-ad-hoc.dmg', bytes: 2612088 },
  Windows: { released: true, tag: 'v0.1.0', file: 'Floxxy-Setup-x64.exe', bytes: 3206923 },
};
const coffee = process.env.FLOXXY_COFFEE_URL ?? 'https://buymeacoffee.com/rem_dev';
const out = 'target/web';
const wasm = readFileSync(process.argv[2]);
const local = localDownloads(process.env.FLOXXY_INSTALLERS, out);
const { instance: { exports: core } } = await WebAssembly.instantiate(wasm);
const compressed = gzipSync(wasm, { level: 9 });
const css = ['yard', 'walk', 'motion', 'bold', 'farm', 'coop', 'demo'].map(file => readFileSync('web/' + file + '.css', 'utf8')).join('\n');
// Lenis 1.3.32, exactly as published. Its licence is served next to it.
const lenis = readFileSync('web/vendor/lenis/lenis.min.js', 'utf8').replace(/\n?\/\/# sourceMappingURL=.*\s*$/, '\n');
const lenisLicence = readFileSync('web/vendor/lenis/LICENSE', 'utf8');
const js = farmPieces.toString() + '\n' + ['model', 'walk', 'motion', 'demo', 'calls', 'yard', 'scenes', 'bold'].map(file => readFileSync('web/' + file + '.js', 'utf8')).join('\n');
const font = 'font/schibsted-grotesk.woff2';
const ofl = readFileSync('web/font/OFL.txt', 'utf8');
const clips = ['cluck', 'peck', 'squawk', 'flap', 'crow', 'cheep', 'coo', 'egg-pop'];

function save(path, bytes) {
  if (bytes.includes('/Users/')) throw Error('Local path in ' + path);
  writeFileSync(path, bytes);
}
if (wasm.includes('/Users/')) throw Error('Local path in module');
mkdirSync(out, { recursive: true });
cpSync('web/font', out + '/font', { recursive: true });
save(out + '/chase.bin', compressed);
save(out + '/yard.js', js);
save(out + '/lenis.js', lenis);
save(out + '/lenis-licence.txt', lenisLicence);
save(out + '/yard.css', css);
const ffmpeg = (...args) => execFileSync('ffmpeg', ['-loglevel', 'error', '-y', ...args]);
// Use the app portrait's transparent source, with white paper on the site.
ffmpeg('-i', 'art/icon/source/Ruby.png', '-filter_complex',
  'color=white:s=96x96,format=rgba[paper];[0:v]scale=96:96:flags=lanczos[mark];[paper][mark]overlay=format=rgb',
  '-frames:v', '1', out + '/portrait.png');
for (const clip of clips) {
  ffmpeg('-i', 'sounds/' + clip + '.wav', '-map_metadata', '-1', '-codec:a', 'libmp3lame',
    '-b:a', '80k', out + '/' + clip + '.mp3');
}

function label(i, field) {
  const ptr = core.label_ptr(i, field);
  return new TextDecoder().decode(new Uint8Array(core.memory.buffer, ptr, core.label_len(i, field)));
}
const birds = Array.from({ length: core.catalog_count() }, (_, i) => ({
  id: i, name: label(i, 0), breed: label(i, 1), body: label(i, 2),
}));

// Give every core drawing the same foot line in its transparent square.
function still(id, size, time = -1) {
  const n = Math.round(size * 2.2);
  const pixels = Buffer.alloc(n * n * 4);
  const x = Math.round(n / 2), y = Math.round(n * 0.8);
  const ptr = core.portrait(id, time, size);
  const [left, top, w, h] = [0, 1, 2, 3].map(core.bounds);
  const src = new Uint8Array(core.memory.buffer, ptr, 4 * w * h);
  for (let j = 0; j < src.length; j += 4) {
    const alpha = src[j + 3];
    if (!alpha) continue;
    const px = x + left + (j / 4) % w;
    const py = y + top + Math.floor(j / 4 / w);
    if (px < 0 || px >= n || py < 0 || py >= n) throw Error('Clipped bird ' + id);
    const dest = (py * n + px) * 4;
    for (let c = 0; c < 3; c++) {
      pixels[dest + c] = Math.min(255, Math.round(src[j + c] * 255 / alpha));
    }
    pixels[dest + 3] = alpha;
  }
  return webp(pixels, n);
}
function webp(pixels, n) {
  const header = Buffer.from(`P7\nWIDTH ${n}\nHEIGHT ${n}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n`);
  return execFileSync('cwebp', ['-quiet', '-lossless', '-m', '6', '-o', '-', '--', '-'],
    { input: Buffer.concat([header, pixels]) });
}
// A sleeping pose, including the core's own letters, for the static page.
function sleeper(density) {
  const slot = core.launch(0);
  core.choose(slot, 0, true);
  for (let i = 0; i < 250; i++) {
    core.step(slot, .1, 198, 175, 0, 0, 0, 264, 218, i === 249 ? density : .05);
  }
  const n = core.side(slot, 0);
  const pixels = Buffer.from(core.memory.buffer, core.pixels(slot, 0), n * n * 4);
  const rgba = Buffer.from(pixels);
  for (let i = 0; i < pixels.length; i += 4) {
    const a = pixels[i + 3];
    if (a && a !== 255) {
      for (let c = 0; c < 3; c++) rgba[i + c] = Math.min(255, Math.round(pixels[i + c] * 255 / a));
    }
  }
  return webp(rgba, n);
}
save(out + '/asleep.webp', sleeper(3));
if (process.env.FLOXXY_SHARE_CHROME) renderShare(still, process.env.FLOXXY_SHARE_CHROME);
writeShare(out);
// GitHub Pages serves this at /privacy, the address the app and both stores use.
save(out + '/privacy.html', privacy());

function data(mime, bytes) {
  return 'data:' + mime + ';base64,' + bytes.toString('base64');
}
for (const file of ['demo.webp', 'demo.mp4', 'demo.vtt']) save(out + '/' + file, readFileSync('web/video/' + file));
const description = readFileSync('web/video/demo.txt', 'utf8').trim();
let words;
if (existsSync('web/video/demo.words.json')) {
  const source = readFileSync('web/video/demo.words.json', 'utf8');
  try {
    const parsed = JSON.parse(source);
    if (Array.isArray(parsed?.words)) words = parsed.words;
  } catch (error) {
    if (!(error instanceof SyntaxError)) throw error;
  }
  if (words) save(out + '/demo.words.json', source);
}
if (!words) {
  rmSync(out + '/demo.words.json', { force: true });
  console.warn('No word timing, using plain subtitles');
}
function hash(contents) {
  return "'sha256-" + createHash('sha256').update(contents).digest('base64') + "'";
}
const pack = text => gzipSync(text, { level: 9 }).toString('base64');
// The browser copy carries its scripts and sounds locally.
const unpack = `(async () => {
  if (!window.DecompressionStream) return;
  const bytes = Uint8Array.from(atob(document.querySelector('#scripts').textContent), c => c.charCodeAt(0));
  const script = document.createElement('script');
  script.textContent = await new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'))).text();
  document.body.append(script);
})()`;

for (const preview of [false, true]) {
  const asset = (path, mime) => preview ? data(mime, readFileSync(out + '/' + path)) : path;
  const icon = asset('portrait.png', 'image/png');
  const flock = birds.map(bird => {
    const image = bird.id + '.webp';
    const bytes = still(bird.id, preview ? 96 : 168);
    if (!preview) save(out + '/' + image, bytes);
    return { ...bird, image: preview ? data('image/webp', bytes) : image };
  });
  const face = `@font-face{font-family:Schibsted;src:url(${asset(font, 'font/woff2')}) format("woff2");font-weight:400 800;font-display:swap}`;
  const plain = js.replace(/^\s*\/\/.*\n/gm, '').replace(/^ +/gm, '');
  const tight = css.replace(/\/\*[^]*?\*\//g, '').replace(/\s+/g, ' ');
  const style = face + (preview ? tight : '');
  const policy = "default-src 'none'; base-uri 'none'; form-action 'none'; " + (preview
    ? "media-src data:; img-src data:; font-src data:; style-src 'unsafe-inline'; script-src 'unsafe-inline' 'wasm-unsafe-eval'"
    : `media-src 'self'; img-src 'self'; font-src 'self'; style-src ${hash(style)} 'self'; script-src 'self' ${hash(lenis)} 'wasm-unsafe-eval' https://static.cloudflareinsights.com; connect-src 'self' https://cloudflareinsights.com`);
  const html = page({
    preview, release, local, coffee, flock, icon, policy, site: process.env.FLOXXY_SITE_URL,
    demo: {
      poster: asset('demo.webp', 'image/webp'),
      video: asset('demo.mp4', 'video/mp4'),
      captions: asset('demo.vtt', 'text/vtt'),
      words: preview ? words : words && 'demo.words.json',
      description,
    },
    lenis: preview ? 'https://github.com/darkroomengineering/lenis/blob/main/LICENSE' : 'lenis-licence.txt',
    sleep: preview ? data('image/webp', sleeper(1.6)) : 'asleep.webp',
    styles: `<style>${style}</style>` + (preview ? '' : '<link rel="stylesheet" href="yard.css">'),
    script: preview
      ? `<!--${ofl}--><!--${lenisLicence}-->
<script type="application/octet-stream" id="wasm">${compressed.toString('base64')}</script>
<script type="application/json" id="sounds">${JSON.stringify(clips.map(clip => readFileSync(out + '/' + clip + '.mp3').toString('base64')))}</script>
<script type="application/octet-stream" id="scripts">${pack(lenis + plain)}</script><script>${unpack}</script>`
      : `<script src="lenis.js" integrity="${hash(lenis).slice(1, -1)}" defer></script><script src="yard.js" data-clips="${clips.join(' ')}" defer></script>
<script type="module" src="https://static.cloudflareinsights.com/beacon.min.js" data-cf-beacon='{"token": "e74b1127ec0e4d5caeda10f21dc69ad4"}'></script>`,
  });
  const dest = preview ? `target/web-bold.html` : out + '/index.html';
  const size = Buffer.byteLength(html);
  console.log(dest, size, 'bytes');
  save(dest, html);
}
console.log('Core', wasm.length, 'bytes, gzip', compressed.length);
