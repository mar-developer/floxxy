// The privacy page both stores and the app's About window link to.
// Plain HTML, no scripts: it has to work everywhere and say what is true.
const contact = 'support@reymar.app';

const parts = [
  ['The app',
    'Floxxy collects nothing. It has no account, no ads and no tracking, and it never goes online by itself. Links in the app open in your browser.'],
  ['What it reads on your computer',
    'To chase your pointer, Floxxy reads where it is and when you click or scroll. It also checks where your windows are, so your chicken shows up in front of the right ones. It uses this in the moment and doesn’t save it or send it anywhere. It doesn’t read what you type or what is in your windows.'],
  ['What it saves',
    'Your chicken, its size, the sound settings, whether it shows in screenshots and whether Floxxy opens when you log in. They stay on your computer.'],
  ['The stores',
    'If you buy Floxxy from the Mac App Store or the Microsoft Store, Apple or Microsoft handles the payment under its own privacy policy. We never see your card.'],
  ['This website',
    'The website counts visits with <a href="https://www.cloudflare.com/web-analytics/">Cloudflare Web Analytics</a>. The app does not.'],
  ['Questions',
    `Write to <a href="mailto:${contact}">${contact}</a>. If this page changes, the date at the top changes with it.`],
];

export function privacy() {
  return `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src 'self'; font-src 'self'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>Privacy | Floxxy</title>
<meta name="description" content="Floxxy collects nothing. What the app reads, what it saves, and what the website counts.">
<link rel="icon" href="portrait.png">
<style>
@font-face { font-family: Schibsted; src: url(font/schibsted-grotesk.woff2) format("woff2"); font-weight: 400 800; font-display: swap }
body { margin: 0; background: #fffbed; color: #35291f; font: 1.125rem/1.6 Schibsted, system-ui, sans-serif }
main { max-width: 38rem; margin: 0 auto; padding: clamp(2rem, 7vw, 5rem) 1.25rem 4rem }
.home { display: inline-flex; align-items: center; gap: .6rem; font-weight: 800; text-decoration: none }
.home img { border-radius: 45% }
h1 { font-size: clamp(2.2rem, 7vw, 3.4rem); line-height: 1.05; letter-spacing: -.03em; margin: 2.5rem 0 .4rem }
h2 { font-size: 1.3rem; line-height: 1.25; letter-spacing: -.01em; margin: 2.2rem 0 .3rem }
p { margin: 0 }
a { color: #265444; text-underline-offset: .15em }
a:focus-visible { outline: 3px solid #265444; outline-offset: 3px }
</style>
</head>
<body>
<main>
<a class="home" href="./"><img src="portrait.png" width="40" height="40" alt="">Floxxy</a>
<h1>Privacy</h1>
<p>January 2, 2027</p>
${parts.map(([head, text]) => `<h2>${head}</h2>\n<p>${text}</p>`).join('\n')}
</main>
</body>
</html>
`;
}
