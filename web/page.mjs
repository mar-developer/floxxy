import { house, download } from './coop.mjs';
import { barn, tryHer } from './playground.mjs';
import { farmPieces } from './art.mjs';
import { letters, landscape } from './letters.mjs';
const repo = 'https://github.com/mar-developer/floxxy';
const title = 'Floxxy | A chicken for your mouse pointer';
const description = 'Pick a chicken and watch her chase your pointer. Floxxy is a free desktop app for Mac and Windows.';
const shareAlt = 'FLOXXY. A chicken for your mouse pointer. Ruby and three chicks walk past a red barn toward a white hen and a black rooster.';

const questions = [
  ['How do I hide her?', 'Press Control + Option + Command + F on Mac or Ctrl + Alt + Shift + F on Windows. Press it again to bring her back. You can also choose Pause in the Floxxy menu.'],
  ['Can I turn the sounds off?', 'Yes. Open Floxxy in the Mac menu bar or the Windows system tray. Switch off Sounds, or turn down the volume.'],
  ['What does Floxxy collect?', 'Floxxy reads your pointer movements, clicks and scrolling on your computer. It saves your settings there. The app doesn’t send your activity anywhere; this website counts visits with Cloudflare Web Analytics.'],
];

function support(address) {
  if (!address) return '';
  const url = URL.parse(address);
  if (!/^https:\/\//i.test(address) || !url || url.username || url.password) throw Error('Use an HTTPS coffee link');
  return `<a class="coffee" href="${url.href.replaceAll('&','&amp;')}" target="_blank" rel="noopener noreferrer">
    <svg viewBox="0 0 100 90" aria-hidden="true">
      <path stroke="#fffbed" stroke-linecap="round" stroke-width="5" fill="none" d="M32 21C17 11 43 11 31 3M54 23C40 13 65 12 55 4"/>
      <ellipse cx="46" cy="83" rx="43" ry="7" fill="#be7947"/>
      <ellipse cx="46" cy="79" rx="44" ry="7" fill="#fff2cf"/>
      <path fill="none" stroke="#fffbed" stroke-width="9" d="M71 42Q98 31 92 53Q89 65 69 65"/>
      <path fill="#f5cd95" d="M10 37H80L76 61Q72 81 45 81T14 61Z"/>
      <path fill="#fffbed" d="M10 37H71L68 61Q64 78 40 78T14 61Z"/>
      <ellipse cx="45" cy="37" rx="35" ry="10" fill="#fffbed"/>
      <ellipse cx="45" cy="38" rx="30" ry="7" fill="#69391f"/>
      <path fill="#be7a43" d="M20 39Q36 28 67 38Q41 34 20 39"/>
      <path fill="#ce502a" d="M42 57C33 44 19 62 42 72C65 62 51 44 42 57"/>
    </svg><span>Buy me a coffee</span></a>`;
}
function desktop({ poster = 'demo.webp', video = 'demo.mp4', captions = 'demo.vtt', words, description = '' } = {}) {
  return `<section id="demo" aria-labelledby="demo-title">
    <h2 id="demo-title">Floxxy on your desktop</h2>
    <div class="demo-player">
      <div class="monitor">
        <div class="display">
          <img loading="lazy" width="1280" height="720" src="${poster}" alt="Ruby and three chicks follow the pointer on a Mac desktop, with the menu bar and Dock in view.">
          <video muted playsinline preload="none" width="1280" height="720" data-src="${video}"
            aria-labelledby="demo-title" aria-describedby="demo-description">
            <track kind="metadata" srclang="en" data-src="${captions}">
          </video>
        </div>
        <div class="transport" hidden>
          <button type="button" class="volume invite" role="switch" aria-checked="false" aria-describedby="voice-note">
            <svg aria-hidden="true" viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
              <path fill="currentColor" d="M3 9h4l6-5v16l-6-5H3z"/>
              <path d="M17 9q2 3 0 6m3-9q4 6 0 12"/>
            </svg><span>Play with sound</span>
          </button>
          <span id="voice-note" hidden>Restarts the film from the beginning with narration and turns on farm sounds.</span>
          <progress value="0" max="1" aria-label="Video progress"></progress>
          <button type="button" class="play">Play</button>
        </div>
      </div>
      <svg class="stand" viewBox="0 0 300 60" aria-hidden="true">
        <path fill="#60371f" d="M112 0H188L202 38H98Z"/>
        <path fill="#b66b3b" d="M116 8H176L186 38H105Z"/>
        <path fill="#8e4c29" d="M42 42H258V54L250 59H50L42 54Z"/>
        <path fill="#e9a55c" d="M42 42L86 30H214L258 42L250 48H50Z"/>
        <path fill="#ffcd80" d="M42 42H258L250 48H50Z"/>
      </svg>
      <div class="subtitles" aria-hidden="true"${typeof words === 'string' ? ` data-words="${words}"` : ''}><span></span></div>
      ${Array.isArray(words) ? `<script type="application/json" id="word-times">${JSON.stringify(words).replaceAll('<','\\u003c')}</script>` : ''}
    </div>
    <p class="sr" id="demo-description">${description.replaceAll('&','&amp;').replaceAll('<','&lt;')}</p>
    <a class="next-stop" href="#try">To the garden →</a>
  </section>`;
}
function installation({ Mac, Windows }) {
  if (!Mac.released && !Windows.released) return '';
  return `<section id="install" aria-labelledby="install-title">
    <h2 id="install-title">First time opening?</h2>
    ${Mac.released ? `<h3>Mac</h3><p>Open the .dmg and drag Floxxy to Applications. Try to open Floxxy once.</p>
      <div id="open-Mac"><p>This copy has no Apple Developer ID signature or notarization, so macOS can’t verify it. Click <strong>Done</strong> to keep Floxxy. <strong>Move to Trash</strong> removes it.</p>
      <p>If you trust this copy, go to <strong>System Settings → Privacy &amp; Security</strong>. Scroll down and click <strong>Open Anyway</strong> within about an hour of your first try. Enter your Mac login password when asked.</p></div>` : ''}
    ${Windows.released ? `<h3>Windows</h3><p>Open the .exe. No admin rights needed.</p>
      <p id="open-Windows">The installer is unsigned. If Windows shows a warning, choose <strong>More info</strong>, then <strong>Run anyway</strong> only if you downloaded it here.</p>
      <p>Smart App Control may block unsigned apps. The Windows copy passed its automated tests, but nobody has tried it by hand on a Windows 10 or 11 PC yet, and we haven’t tested Windows on ARM.</p>` : ''}
    ${Mac.local || Windows.local ? '<p><a href="download/SHA256SUMS" download>Download SHA-256 checksums</a></p>'
      : [...new Set([Mac, Windows].filter(system => system.released).map(system => system.tag))].map(tag =>
        `<p><a href="${repo}/releases/download/${encodeURIComponent(tag)}/SHA256SUMS">SHA-256 checksums for ${tag}</a></p>`).join('')}
  </section>`;
}

function breedGroup(birds) {
  return `<section class="breed">
    <h3>${birds[0].breed}</h3>
    <div class="lineup">${birds.map(({ id, name, breed, image, body }) => `
      <label data-body="${body}">
        <input type="radio" name="chicken" value="${id}" aria-label="${name}, ${breed} ${body}" ${id === 0 ? 'checked' : ''}>
        <img src="${image}" width="320" height="320" alt="" draggable="false">
        <span>${name}</span>
      </label>`).join('')}
    </div>
  </section>`;
}

export function page({ preview, release: published, local, coffee, demo, flock, icon, sleep, policy, styles, script, lenis, site = 'https://floxxy.reymar.app/' }) {
  const url = URL.parse(site);
  if (!/^https:\/\//i.test(site) || !url || url.username || url.password || /[?#]/.test(site)) {
    throw Error('FLOXXY_SITE_URL must be an HTTPS site address without credentials, query or fragment');
  }
  if (!url.pathname.endsWith('/')) url.pathname += '/';
  const canonical = url.href.replaceAll('&', '&amp;');
  const release = preview ? published : local ?? published;
  const breeds = Object.values(Object.groupBy(flock, bird => bird.breed));
  return `<!doctype html>
<html lang="en"${preview ? ' class="preview"' : ''}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="${policy}">
<title>${title}</title>
<meta name="description" content="${description}">
<link rel="canonical" href="${canonical}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Floxxy">
<meta property="og:title" content="${title}">
<meta property="og:description" content="${description}">
<meta property="og:url" content="${canonical}">
<meta property="og:image" content="${canonical}share.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:type" content="image/png">
<meta property="og:image:alt" content="${shareAlt}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${title}">
<meta name="twitter:description" content="${description}">
<meta name="twitter:image" content="${canonical}share.png">
<meta name="twitter:image:alt" content="${shareAlt}">
<link rel="icon" href="${icon}">
${styles}
</head>
<body id="home">
<main>
<div class="route">
  <div class="distance" aria-hidden="true"></div>
  <div class="lens"><div class="rail">
  <div class="gate">
<header>
  <div class="brand"><img src="${icon}" width="42" height="42" alt="">Floxxy</div>
  <nav aria-label="Page controls">
    <div class="utilities">
    <button class="live" id="pause" title="Pause">Pause</button>
    <button class="live" id="sound" role="switch" aria-checked="false" aria-label="Sound" title="Sound">
      <svg aria-hidden="true" viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
        <path d="M3 9h4l6-5v16l-6-5H3z"/>
        <path class="off" d="m17 10 4 4m0-4-4 4"/>
        <path class="on" d="M17 9q2 3 0 6m3-9q4 6 0 12"/>
      </svg><span>Sound <span class="off">off</span><span class="on">on</span></span>
    </button>
    </div>
    <a href="#get">Get Floxxy →</a>
  </nav>
</header>
  <section class="yard" aria-labelledby="title">
    <div class="clouds" aria-hidden="true"><i></i><i></i><i></i></div>
    <div class="pitch">
      <h1 id="title"><span class="sr">Floxxy. </span>A chicken for your mouse pointer.</h1>
      <div class="listen live">
        <button type="button" id="try-me" aria-describedby="call-note">
          <svg aria-hidden="true" viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M3 9h4l6-5v16l-6-5H3zM17 9q2 3 0 6m3-9q4 6 0 12"/>
          </svg>Try me
        </button>
        <span id="call-note" role="status" aria-atomic="true">Hear ${flock[0].name}</span>
      </div>
    </div>
    <noscript><svg class="static-barn" viewBox="-214 -382 428 490" aria-hidden="true">
      <g id="still-barn">${farmPieces().shed()}</g>
    </svg></noscript>
    ${landscape}
    <div class="blocks" role="group" aria-label="Floxxy, six loose letters">${letters()}</div>
    <div class="perch"><img src="${flock[0].image}" width="320" height="320" alt="Ruby, Rhode Island Red hen" fetchpriority="high"><div id="solo" aria-hidden="true"></div></div>
    <div class="foot">
      <button id="reset" class="live"><span aria-hidden="true">↺</span> <span>Throw a letter</span></button>
      <a href="#demo">See the demo <span aria-hidden="true">→</span></a>
    </div>
  </section>
  </div>
  ${desktop(demo)}
  ${tryHer()}
  ${barn}
  <section id="flock" aria-labelledby="heading">
    <div class="view"><div class="walk"><div class="track">
    <div class="heading">
      <h2 id="heading">The flock</h2>
      <p class="live"><span class="desktop">Pick a chicken to chase your pointer.</span><span class="phone">Pick a chicken, then tap to lead her.</span></p>
    </div>
    <fieldset disabled aria-labelledby="heading">
      ${breeds.map(breedGroup).join('\n')}
    </fieldset>
    </div></div></div>
  </section>
  <section id="night" aria-labelledby="night-title">
    <h2 id="night-title" class="sr">Night</h2>
    <div id="nest" class="scene" role="img" aria-label="Ruby asleep">
      <img src="${sleep}" width="320" height="320" alt="">
    </div>
    <p><span class="watch-note">Stay for ten seconds to see an egg hatch. </span>A hen can hatch up to three chicks.</p>
    <button class="live" id="watch" aria-controls="nest">Watch it hatch</button>
  </section>
  <section id="get" aria-labelledby="get-title">
    <h2 id="get-title">Get Floxxy</h2>
    <p>One free app. All twelve chickens.</p>
    <div class="platforms">
      <div class="coop">
        ${house('Mac',flock[3] ?? flock[0])}
        ${download(release,'Mac',repo)}
      </div>
      ${support(coffee)}
      <div class="coop">
        ${house('Windows',flock[9] ?? flock[0])}
        ${download(release,'Windows',repo)}
      </div>
    </div>
    <a class="down" href="${release.Mac.released || release.Windows.released ? '#install' : '#questions'}">${release.Mac.released || release.Windows.released ? 'First time opening?' : 'Questions'} ↓</a>
  </section>
  </div></div>
</div>
  ${installation(release)}
  <section id="questions" aria-labelledby="questions-title">
    <h2 id="questions-title">Ask the flock</h2>
    <div class="answers">${questions.map(([question, answer], i) => `
      <details>
        <summary><img src="${(flock[[4,0,7][i]] ?? flock[0]).image}" alt="" width="320" height="320"><span>${question}</span></summary>
        <div class="answer"><p>${answer}</p></div>
      </details>`).join('')}
    </div>
    <div class="goodbye"><a href="#home">Back to the farm ↑</a></div>
  </section>
</main>
<footer>
  <div class="maker">Made by <a href="https://reymar.app/">reymar.app</a></div>
  <p><a href="${repo}/blob/main/LICENSE">The code uses the <span>MIT licence</span>.</a>
    <a href="${repo}/blob/main/LICENSE-ART.md"><span>All rights reserved</span> for the chickens, sounds, icon and name.</a>${lenis ? `
    <a href="${lenis}">Smooth scrolling by Lenis, <span>MIT licence</span>.</a>` : ''}</p>
</footer>
<div id="chase" aria-hidden="true"></div>
${script}
</body>
</html>`;
}
