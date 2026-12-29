import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import { farmPieces } from './art.mjs';
import { letters } from './letters.mjs';

const picture = new URL('share.png', import.meta.url);

export function writeShare(out) {
  copyFileSync(picture, join(out, 'share.png'));
  rmSync(join(out, 'flock.png'), { force: true });
}

function farm() {
  const { curve, group, shed, orchard, flowers, hay, fence, repeat } = farmPieces();
  const sand = curve([[0, 484], [470, 512], [1130, 471], [1300, 491]]);
  const grit = repeat(60, i => {
    const x = i * 173 % 1200, y = Math.round(sand.at(x)) + i * 73 % 114 - 57;
    return `M${x} ${y}l7 -3 7 3 -7 3Z`;
  });
  return `<svg viewBox="0 0 1200 630">
    <rect width="1200" height="630" fill="#bde8fb"/>
    <path fill="white" d="M0 63Q55 33 89 79Q158 62 170 113H0ZM994 138Q1001 88 1064 98Q1103 27 1163 70Q1184 62 1200 72V138Z"/>
    <path fill="#b6da77" d="${curve([[0,257],[438,322],[940,277],[1200,256]]).bank}"/>
    <path fill="#a4ce64" d="${curve([[0,355],[373,313],[747,354],[1200,305]]).bank}"/>
    <path fill="#95c257" d="${curve([[0,568],[646,600],[1200,539]]).bank}"/>
    <path fill="#f5d698" d="${sand.ribbon}"/>
    <path opacity=".07" d="${grit}"/>
    ${group(146,345,shed(),.68)}
    ${group(296,367,hay(-42,-30)+hay(42,-30)+hay(-6,-28,50),.73)}
    ${group(20,409,flowers())}
    ${group(1042,297,orchard(),1.06)}
    ${group(878,388,flowers(),.58)}
    ${group(931,312,fence(3,true),.76)}
    ${group(1117,397,flowers(),.85)}
    ${group(96,597,flowers(),1.24)}
    ${group(1003,582,flowers(),1.26)}
  </svg>`;
}

// This is a still composition. Use fixed steps of the core's walk cycle.
function scene(still) {
  function bird(id, size, x, feet, time) {
    const image = still(id, size * 2, time).toString('base64');
    return `<img src="data:image/webp;base64,${image}" style="width:${size*2.2}px;left:${x}px;top:${feet}px">`;
  }
  return `<!doctype html><meta charset="utf-8">
    <base href="${new URL('./', import.meta.url).href}">
    <link rel="stylesheet" href="bold.css">
    <link rel="stylesheet" href="farm.css">
    <style>
      @font-face { font-family: Schibsted; src: url(font/schibsted-grotesk.woff2); font-weight: 400 800 }
      body { margin: 0; overflow: hidden }
      .blocks { width: 580px; top: 85px }
      .block { border: 0; padding: 0; background: none }
      h1 { position: absolute; top: 224px; width: 100%; margin: 0; text-align: center;
        color: var(--ink); font: 800 38px/1 Schibsted; letter-spacing: -.045em }
      img { position: absolute; translate: -50% -80% }
    </style>
    ${farm()}
    <div class="blocks">${letters()}</div>
    <h1>A chicken for your mouse pointer.</h1>
    ${bird(7, 157, 1016, 496, .12)}
    ${bird(3, 140, 806, 516, 1.56)}
    ${bird(5, 160, 118, 477, .08)}
    ${bird(2, 159, 233, 522, .17)}
    ${bird(11, 164, 375, 500, .01)}
    ${bird(0, 208, 605, 515, .07)}`;
}

export function renderShare(still, chrome) {
  const dir = mkdtempSync(resolve('target/share-'));
  try {
    const html = join(dir, 'index.html');
    const frame = join(dir, 'frame.png');
    writeFileSync(html, scene(still));
    execFileSync(chrome, [
      '--headless', '--no-first-run', '--disable-background-networking', '--disable-extensions',
      '--disable-gpu', '--virtual-time-budget=1000', '--hide-scrollbars', '--window-size=1200,630', '--force-device-scale-factor=2',
      '--user-data-dir=' + join(dir, 'profile'), '--screenshot=' + frame, pathToFileURL(html).href,
    ], { stdio: 'pipe' });
    const image = readFileSync(frame);
    if (image.readUInt32BE(16) !== 2400 || image.readUInt32BE(20) !== 1260) {
      throw Error('Expected a double-resolution frame from headless Chrome');
    }
    const png = execFileSync('ffmpeg', ['-loglevel', 'error', '-i', frame,
      '-vf', 'scale=1200:630:flags=lanczos,format=rgb24', '-map_metadata', '-1',
      '-frames:v', '1', '-f', 'image2pipe', '-c:v', 'png', '-']);
    writeFileSync(picture, png);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
