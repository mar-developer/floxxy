import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync, readdirSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { localDownloads } from './downloads.mjs';
import test from 'node:test';
import { page } from './page.mjs';
import { privacy } from './privacy.mjs';
import { farmPieces } from './art.mjs';
import { writeShare } from './share.mjs';

function render(Mac, Windows) {
  return page({ release: { Mac, Windows }, flock: [{ id: 0, name: 'Ruby' }] });
}

const pending = { released: false };
const mac = { released: true, tag: 'mac-1', file: 'Floxxy Mac.dmg', bytes: 3125000 };
const windows = { released: true, tag: 'win-2', file: 'Floxxy Windows.exe', bytes: 821256 };

test('the canonical link and social preview share the site folder in both builds', () => {
  const settings = { release: { Mac: pending, Windows: pending }, flock: [{ id: 0, name: 'Ruby' }] };
  const pages = 'https://mar-developer.github.io/floxxy/';
  for (const preview of [true, false]) {
    for (const site of [undefined, pages, pages.slice(0, -1)]) {
      const html = page({ ...settings, site, preview });
      const base = site ? pages : 'https://floxxy.reymar.app/';
      assert.ok(html.includes(`<link rel="canonical" href="${base}">`));
      assert.ok(html.includes(`<meta property="og:url" content="${base}">`));
      assert.doesNotMatch(html, /flock\.png/);
      assert.ok(html.includes(`<meta property="og:image" content="${base}share.png">`));
      assert.ok(html.includes(`<meta name="twitter:image" content="${base}share.png">`));
      assert.match(html, /property="og:type" content="website"/);
      assert.match(html, /property="og:site_name" content="Floxxy"/);
      assert.match(html, /property="og:image:width" content="1200"/);
      assert.match(html, /property="og:image:height" content="630"/);
      assert.match(html, /property="og:image:type" content="image\/png"/);
      assert.match(html, /property="og:image:alt" content="[^"]*Ruby and three chicks[^"]*red barn/);
      assert.match(html, /name="twitter:card" content="summary_large_image"/);
      for (const field of ['title', 'description', 'image:alt']) {
        const [, value] = html.match(new RegExp(`property="og:${field}" content="([^"]+)"`));
        assert.ok(html.includes(`<meta name="twitter:${field}" content="${value}">`));
      }
    }
  }
  for (const site of ['javascript:void(0)', 'https://', 'https://me:secret@example.com', pages+'?test', pages+'#home']) {
    assert.throws(() => page({ ...settings, site }), /FLOXXY_SITE_URL/);
  }
});

test('the site build always copies the preview and only renders on request', () => {
  const build = readFileSync(new URL('build.mjs', import.meta.url), 'utf8');
  assert.match(build, /^writeShare\(out\);$/m);
  const renders = build.split('\n').filter(line => line.includes('renderShare('));
  assert.deepEqual(renders, [
    'if (process.env.FLOXXY_SHARE_CHROME) renderShare(still, process.env.FLOXXY_SHARE_CHROME);',
  ]);
});

test('the build replaces the old preview with a 1200 × 630 PNG', () => {
  const out = mkdtempSync(join(tmpdir(), 'floxxy-share-'));
  try {
    writeFileSync(join(out, 'flock.png'), 'old preview');
    writeShare(out);
    assert.deepEqual(readdirSync(out), ['share.png']);
    const png = readFileSync(join(out, 'share.png'));
    assert.deepEqual(png, readFileSync(new URL('share.png', import.meta.url)));
    assert.equal(png.subarray(0, 16).toString('hex'), '89504e470d0a1a0a0000000d49484452');
    assert.equal(png.readUInt32BE(16), 1200);
    assert.equal(png.readUInt32BE(20), 630);
    assert.ok(png.length < 600000);
  } finally {
    rmSync(out, { recursive: true, force: true });
  }
});

test('compact controls keep the same 44 px tap targets as the desktop', () => {
  const dir = new URL('.', import.meta.url);
  const css = readdirSync(dir).filter(file => file.endsWith('.css'))
    .map(file => readFileSync(new URL(file, dir), 'utf8')).join('\n');
  assert.match(css, /button, a, summary\s*\{[^}]*min-width: 44px;[^}]*min-height: 44px/);
  for (const [, selectors, rules] of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (!/\b(?:button|summary|a|block|next-stop)\b|#(?:pause|sound)\b/.test(selectors)) continue;
    for (const [, size] of rules.matchAll(/min-(?:height|width):\s*([\d.]+)(?:px)?\s*(?=;|$)/g)) {
      assert.ok(Number(size) >= 44, selectors.trim());
    }
  }
});

test('both signs stay in tab order and expose only the action available', () => {
  for (const enabled of [false, true]) {
    const html = enabled ? render(mac, windows) : render(pending, pending);
    const signs = html.match(/<(?:button|a) class="download"[^>]*>[\s\S]*?<\/(?:button|a)>/g);
    assert.equal(signs.length, 2);
    for (const [i, sign] of signs.entries()) {
      assert.doesNotMatch(sign, /tabindex| disabled/);
      if (enabled) assert.match(sign, /^<a class="download" href="/);
      else assert.match(sign, /^<button class="download" type="button" aria-disabled="true">/);
      const text = sign.replace(/<[^>]+>/g, ' ').trim().replace(/\s+/g, ' ');
      const action = enabled ? (i ? '↓ Download .exe · 822 KB · v0.1.0' : '↓ Download .dmg · 3.1 MB · v0.1.0') : 'Coming soon';
      assert.equal(text, i ? `Windows ${action} Windows 10 or 11` : `Mac ${action} macOS 14 or newer`);
    }
  }
});

for (const Mac of [pending, mac]) {
  for (const Windows of [pending, windows]) {
    test(`download links and instructions with Mac ${Mac.released}, Windows ${Windows.released}`, () => {
      const html = render(Mac, Windows);
      const occurrences = text => html.split(text).length - 1;
      assert.equal(occurrences('mac-1/Floxxy%20Mac.dmg'), Mac.released ? 1 : 0);
      assert.equal(occurrences('win-2/Floxxy%20Windows.exe'), Windows.released ? 1 : 0);
      assert.equal(occurrences('Coming soon'), 2 - Mac.released - Windows.released);
      assert.equal(html.includes('Open the .dmg'), Mac.released);
      assert.equal(/id="open-Mac"[^]*Done[^]*Move to Trash[^]*Open Anyway[^]*about an hour[^]*login password/.test(html), Mac.released);
      assert.equal(html.includes('.dmg · 3.1 MB'), Mac.released);
      assert.equal(html.includes('.exe · 822 KB'), Windows.released);
      assert.equal(html.includes('installer is unsigned'), Windows.released);
      assert.equal(html.includes('id="install"'), Mac.released || Windows.released);
      assert.ok(html.includes('macOS 14 or newer') && html.includes('Windows 10 or 11'));
      for (const text of ['No admin rights', 'More info', 'Run anyway', 'Smart App Control', 'Windows on ARM']) {
        assert.equal(html.includes(text), Windows.released);
      }
    });
  }
}

test('Lenis is credited only where it is included', () => {
  const html = lenis => page({ lenis, release: { Mac: pending, Windows: pending }, flock: [{ id: 0, name: 'Ruby' }] });
  assert.ok(html('lenis-licence.txt').includes('href="lenis-licence.txt"'));
  assert.ok(!html().includes('Lenis'));
});

test('styles never list :has with simpler selectors', () => {
  // Firefox before 121 throws the whole rule away when one selector is unknown.
  for (const file of ['yard', 'walk', 'motion', 'bold', 'farm', 'coop', 'demo']) {
    const css = readFileSync(new URL(`${file}.css`, import.meta.url), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
    for (const [, selector] of css.matchAll(/([^{};]+)\{/g)) {
      if (selector.trim().startsWith('@') || !selector.includes(':has(')) continue;
      let depth = 0;
      const list = [...selector].some(c => (depth += (c === '(') - (c === ')'), c === ',' && !depth));
      assert.ok(!list, `${file}.css: ${selector.trim()}`);
    }
  }
});

test('pictures beside a named radio are hidden from assistive tech', () => {
  const labels = render(pending, pending).match(/<label[\s\S]*?<\/label>/g);
  assert.ok(labels.length);
  for (const label of labels) assert.match(label, /<img[^>]* alt=""/);
});

test('downloads require a release tag, platform file and actual size', () => {
  assert.throws(() => render({ ...mac, file: '' }, pending), /configuration for Mac/);
  assert.throws(() => render(mac, { ...windows, tag: '' }), /configuration for Windows/);
  assert.throws(() => render({ ...mac, bytes: 0 }, pending), /configuration for Mac/);
  assert.throws(() => render(pending, { ...windows, file: mac.file }), /configuration for Windows/);
});

test('released installers link to the checksum file of their own release', () => {
  const sums = tag => 'href="https://github.com/mar-developer/floxxy/releases/download/' + tag + '/SHA256SUMS"';
  const both = render(mac, windows);
  assert.ok(both.includes(sums('mac-1')) && both.includes(sums('win-2')));
  const one = render({ ...mac, tag: 'v9' }, { ...windows, tag: 'v9' });
  assert.equal(one.split(sums('v9')).length, 2);
  const macOnly = render(mac, pending);
  assert.ok(macOnly.includes(sums('mac-1')) && !macOnly.includes('win-2'));
  assert.ok(!render(pending, pending).includes('SHA256SUMS'));
});

test('coffee sits between the signs, opens separately and disappears without an address', () => {
  const settings = { release: { Mac: pending, Windows: pending }, flock: [{id:0,name:'Ruby'}] };
  assert.doesNotMatch(page(settings), /coffee/i);
  const url = 'https://example.com/coffee';
  const html = page({...settings,coffee:url});
  assert.equal(html.split(url).length, 2);
  assert.ok(html.includes('href="' + url + '"'));
  assert.match(html, /id="get"[^]*<strong>Mac<\/strong>[^]*target="_blank" rel="noopener noreferrer"[^]*Buy me a coffee[^]*<strong>Windows<\/strong>[^]*id="questions"/);
  assert.doesNotMatch(page({...settings,coffee:''}), /class="coffee"/);
  assert.match(page(settings), /class="goodbye"><a href="#home"/);
  for (const coffee of ['javascript:void(0)', 'https:missing-slashes', 'http://example.com', 'https://', 'https://me:secret@example.com']) {
    assert.throws(() => page({ ...settings, coffee }), /HTTPS/);
  }
});

test('the desktop comes before the garden and leaves video loading to the player', () => {
  const description = readFileSync(new URL('video/demo.txt', import.meta.url), 'utf8').trim();
  const html = page({ release: { Mac: pending, Windows: pending }, flock: [{id:0,name:'Ruby'}],
    demo: { description, words: 'demo.words.json' } });
  assert.match(html, /href="#demo"[^]*id="demo"[^]*href="#try"[^]*id="try"/);
  assert.match(html, /<img loading="lazy"[^>]*src="demo.webp"/);
  const [video] = html.match(/<video[^>]+>/);
  assert.match(video, /muted playsinline preload="none"/);
  assert.match(video, /data-src="demo.mp4"/);
  assert.doesNotMatch(video, / (?:src|autoplay)\b/);
  assert.match(video, /aria-describedby="demo-description"/);
  assert.ok(html.includes('id="demo-description">' + description + '</p>'));
  assert.match(html, /<button [^>]*class="play">Play<\/button>/);
  assert.match(html, /class="volume invite" role="switch" aria-checked="false" aria-describedby="voice-note"/);
  assert.match(html, /<span>Play with sound<\/span>/);
  assert.ok(html.indexOf('Play with sound') < html.indexOf('class="play"'));
  assert.match(html, /alt="Ruby and three chicks follow the pointer on a Mac desktop/);
  assert.match(html, /<track kind="metadata" srclang="en" data-src="demo.vtt">/);
  // Both controls must precede the closing bezel. The sign is a sibling
  // of the stand, so neither captions nor their surface cover the film.
  assert.match(html, /<\/video>\s*<\/div>\s*<div class="transport"/);
  assert.match(html, /class="play">Play<\/button>\s*<\/div>\s*<\/div>\s*<svg class="stand"/);
  assert.match(html, /<\/svg>\s*<div class="subtitles" aria-hidden="true" data-words="demo.words.json"><span><\/span>/);
  assert.doesNotMatch(html, /<track [^>]* (?:src|default)\b/);
  assert.match(description, /narrator, captions/);
  assert.match(description, /The whole desktop stays in view/);
  assert.match(description, /Ruby stands on the Dock[^]*brings the terminal to the front/);
});

test('the subtitle sign disappears when empty and keeps both inks readable', () => {
  const css = readFileSync(new URL('demo.css', import.meta.url), 'utf8');
  assert.match(css, /\.subtitles > span:empty\s*\{[^}]*opacity: 0; visibility: hidden/);
  function luminance(selector) {
    const rule = css.split(selector + ' {')[1].split('}')[0];
    const [, hex] = rule.match(/(?:color|background): #([\da-f]{6})/i);
    const [r, g, b] = hex.match(/../g).map(channel => {
      const s = parseInt(channel, 16) / 255;
      return s <= .04045 ? s / 12.92 : ((s + .055) / 1.055) ** 2.4;
    });
    return .2126*r + .7152*g + .0722*b;
  }
  const paper = luminance('.subtitles > span::before');
  for (const ink of ['.subtitles', '.subtitles .spoken']) {
    assert.ok((paper + .05) / (luminance(ink) + .05) >= 4.5);
  }
});

test('the farm has six keyboard toys, a reset, local destinations and one night', () => {
  const html = render(pending, pending);
  assert.equal(html.match(/class="block"/g)?.length, 6);
  for (const id of ['reset','corn','sack','dig','pinwheel','line','knock','butterfly']) {
    assert.match(html, new RegExp('<button [^>]*id="' + id + '"'));
  }
  assert.equal(html.match(/id="night"/g)?.length, 1);
  for (const [, name] of html.matchAll(/href="#([^"]+)"/g)) {
    assert.ok(html.includes('id="' + name + '"'));
  }
});

test('plaything notes have no stacked decoration or dashed outlines', () => {
  for (const file of ['yard', 'walk', 'motion', 'bold', 'farm', 'coop', 'demo']) {
    const css = readFileSync(new URL(`${file}.css`, import.meta.url), 'utf8');
    assert.doesNotMatch(css, /outline[^:]*:[^;}]*dashed|text-decoration[^:]*:[^;}]*double/);
    assert.doesNotMatch(css, /button[^{}]*:hover[^{}]*\{[^}]*text-decoration/);
  }
});

test('the lane stays one continuous ribbon around the walking line', () => {
  const { lane, halfWidth } = farmPieces();
  for (const [width, height, travel] of [[390,844,2990], [1440,900,3350], [1720,1290,4820], [2560,1440,5220]]) {
    const w = width*900/height;
    const dusk = 5*w + travel*900/height;
    const road = lane(w,dusk);
    assert.equal(road.at(1.46*w),787);
    assert.equal(road.at(2.49*w),555);
    const [upper,lower] = road.ribbon.slice(1,-1).split('L');
    for (const [edge,offset] of [[upper,-halfWidth],[lower,halfWidth]]) {
      const [start,...segments] = edge.split('C');
      let [x,y] = start.split(' ').map(Number);
      for (const segment of segments) {
        const [x1,y1,x2,y2,endX,endY] = segment.split(' ').map(Number);
        assert.equal(y1,y);
        assert.equal(y2,endY);
        assert.ok(Math.abs(endX-x) >= .8*w);
        for (const t of [0,.25,.5,.75,1]) {
          const cubic = (a,b,c,d) => a*(1-t)**3+3*b*t*(1-t)**2+3*c*t*t*(1-t)+d*t**3;
          const bank = cubic(y,y1,y2,endY);
          assert.ok(Math.abs(bank-road.at(cubic(x,x1,x2,endX))-offset) < 1e-6);
          assert.ok(bank > 0 && bank < 900);
        }
        x=endX;
        y=endY;
      }
    }
  }
});

test('the gate exposes one keyboard button and a live description for each call', () => {
  const html = render(pending, pending);
  assert.equal(html.split('Try me').length, 2);
  assert.match(html, /<button type="button" id="try-me" aria-describedby="call-note">[\s\S]*?Try me\s*<\/button>/);
  assert.match(html, /<span id="call-note" role="status" aria-atomic="true">Hear Ruby<\/span>/);
  assert.match(html, /class="pitch">\s*<h1 id="title">[^]*?pointer\.<\/h1>\s*<div class="listen live">/);
  assert.doesNotMatch(html.slice(html.indexOf('class="foot"')), /id="try-me"/);
});

test('local signs use only the supplied files and the offline copy uses only releases', t => {
  const folder = mkdtempSync(join(tmpdir(), 'floxxy-'));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  const site = join(folder, 'site');
  const dmg = 'Floxxy-ad-hoc.dmg', exe = 'Floxxy-Setup-x64.exe';
  writeFileSync(join(folder, dmg), Buffer.alloc(2612088, 42));
  writeFileSync(join(folder, 'other.txt'), 'not an installer');
  assert.throws(() => localDownloads(folder, site), /ENOENT/);
  writeFileSync(join(folder, exe), Buffer.alloc(3206923, 24));
  const local = localDownloads(folder, site);
  const checksums = readFileSync(join(site, 'download', 'SHA256SUMS'), 'utf8');
  assert.deepEqual(readdirSync(join(site, 'download')).sort(), [exe, dmg, 'SHA256SUMS']);
  for (const { file, bytes, sha256 } of Object.values(local)) {
    const data = readFileSync(join(folder, file));
    assert.deepEqual(readFileSync(join(site, 'download', file)), data);
    assert.equal(bytes, data.length);
    assert.equal(sha256, createHash('sha256').update(data).digest('hex'));
    assert.ok(checksums.includes(sha256 + '  ' + file));
  }
  const settings = { local, release: { Mac: pending, Windows: pending }, flock: [{id:0,name:'Ruby'}] };
  const html = page(settings);
  assert.match(html, /href="download\/Floxxy-ad-hoc.dmg" download[^]*\.dmg · 2.6 MB · v0.1.0/);
  assert.match(html, /href="download\/Floxxy-Setup-x64.exe" download[^]*\.exe · 3.2 MB · v0.1.0/);
  assert.match(html, /System Settings → Privacy &amp; Security[^]*Open Anyway/);
  assert.match(html, /More info[^]*Run anyway/);
  const offline = page({...settings,preview:true});
  assert.doesNotMatch(offline, /href="download\//);
  assert.equal(offline.split('Coming soon').length, 3);
  const published = page({...settings,preview:true,release:{Mac:mac,Windows:pending}});
  assert.match(published, /releases\/download\/mac-1\/Floxxy%20Mac.dmg/);
  assert.doesNotMatch(published, /href="download\//);
  assert.equal(localDownloads('',site), null);
  assert.deepEqual(readdirSync(join(site,'download')), []);
});

test('the offline monitor carries the hidden track and its word timings inline', () => {
  const words = [{ text: 'This', cue: 0, start: .5, end: .74 }];
  const html = page({ preview: true, release: { Mac: pending, Windows: pending },
    flock: [{ id: 0, name: 'Ruby' }], demo: { captions: 'data:text/vtt;base64,V0VCVlRU', words } });
  assert.match(html, /<track kind="metadata"[^>]+data-src="data:text\/vtt;base64,V0VCVlRU"/);
  assert.ok(html.includes('id="word-times">' + JSON.stringify(words) + '</script>'));
  assert.doesNotMatch(html, /data-words|demo\.vtt|demo\.words\.json/);
});

test('the privacy page is built at the address the app links to, and runs nothing', () => {
  assert.match(readFileSync('web/build.mjs', 'utf8'), /save\(out \+ '\/privacy\.html', privacy\(\)\)/);
  const html = privacy();
  assert.doesNotMatch(html, /<script|\/Users\//);
  assert.match(html, /collects nothing/);
  assert.match(html, /href="mailto:[^"@]+@reymar\.app"/);
});
