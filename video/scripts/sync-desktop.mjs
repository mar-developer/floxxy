// Copies the made-up desktop from the AltNav website into public/desktop.
//   node scripts/sync-desktop.mjs <the AltNav site's public folder>
// Only the desktop: no wheel, name, logo or page copy. The folder is read,
// never written. sources.json records what came from where.
import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const from = process.argv[2]
if (!from) throw new Error('give the public folder of the AltNav website')
const to = join(dirname(fileURLToPath(import.meta.url)), '../public/desktop')
const sources = []
const read = file => {
  const bytes = readFileSync(join(from, file))
  sources.push({ file, sha256: createHash('sha256').update(bytes).digest('hex') })
  return bytes
}
const swap = (text, a, b) => {
  if (!text.includes(a)) throw new Error(`the source has changed: ${a}`)
  return text.replaceAll(a, b)
}
const between = (text, a, b) => {
  const start = text.indexOf(a), end = text.indexOf(b, start)
  if (start < 0 || end < 0) throw new Error(`the source has changed: ${a}`)
  return text.slice(start, end)
}

// The apps inside the windows. The made-up page keeps its text but not an
// address on a real domain.
let apps = read('apps.js').toString()
const address = apps.match(/fieldnotes\.[a-z.]+/)?.[0]
if (!address) throw new Error('the source has changed: the page address')
apps = swap(apps, address, 'fieldnotes.example')
apps = swap(apps, '`/demo/${n}.webp`', '`desktop/${n}.webp`')

// The menu bar, Dock, taskbar and tray, with an egg for the site's own mark.
const EGG = '<svg class="us" viewBox="0 0 16 16"><path d="M8 1.500c2.900 0 5 4.100 5 7.300a5 5 0 0 1-10 0c0-3.200 2.100-7.300 5-7.300z"/></svg>'
const page = read('index.html').toString(), wheel = read('wheel.js').toString()
const mark = between(page, '<svg class="us"', '<b id="front">')
const bar = swap(between(page, '<div class="bar"', '<div class="dock"'), mark, EGG).trim()
const tray = between(page, '<div class="d-sky"', '<div class="dim">').trim()
const part = name => between(wheel, `part('${name}', '`, "')").slice(`part('${name}', '`.length)
const shell = { egg: EGG, bar, tray, look: part('look'), views: part('views'), down: part('down'), bin: part('bin') }

// The styles. One open font stands in for each system's own, so a render
// looks the same on every computer.
const site = read('style.css').toString().split('\n')
const start = site.findIndex(l => l.startsWith('.screen { position')), end = site.findIndex(l => l.startsWith('.dim {'))
if (start < 0 || end < start) throw new Error('the source has changed: style.css')
const css = [
  '@font-face { font-family: Geist; font-weight: 100 900; src: url("geist-latin.woff2") format("woff2"); }',
  ...site.slice(start, end).filter(l => !/^\.(foot|screen\.busy)/.test(l)),
  read('apps.css').toString(),
].join('\n')
  .replace(/\/\*[\s\S]*?\*\//g, '').replace(/[ \t]+$/gm, '').replace(/\n{2,}/g, '\n')
  // Pictures of apps that the video never opens.
  .replace(/url\(\/demo\/(covers|lemons|games)\.webp\)/g, 'none')
  .replaceAll('url(/demo/', 'url(')
  .replace(/ui-monospace, ("SF Mono", )?/g, '').replaceAll('ui-serif, ', '')
  .replaceAll('"Segoe UI", ', '').replaceAll(', "Segoe UI"', '')
  .replaceAll('system-ui, -apple-system, ', '').replaceAll('system-ui, ', '')
  .replace(/(font(?:-family)?: [^;]*?)\bsans-serif/g, '$1var(--font)')

const files = {
  'apps.js': apps,
  'shell.json': JSON.stringify(shell, null, 1) + '\n',
  'desktop.css': css.trim() + '\n',
  'geist-latin.woff2': read('fonts/geist-latin.woff2'),
  'Geist-OFL.txt': read('fonts/Geist-OFL.txt'),
}
for (const f of ['wall-mac.webp', 'wall-pc.webp', 'photos.webp', 'coast.webp', 'pc-buttons.svg']) files[f] = read(`demo/${f}`)
for (const os of ['mac', 'pc'])
  for (const f of ['files', 'globe', 'shell', 'code', 'chat', 'vinyl', 'notebook', 'post'])
    files[`${os}/${f}.webp`] = read(`demo/${os}/${f}.webp`)
files['sources.json'] = JSON.stringify({ from: "AltNav website, public folder", sources }, null, 1) + '\n'

// Nothing from a real person or computer: no home folder, address or e-mail.
for (const [name, body] of Object.entries(files)) {
  if (!/\.(?:js|css|json|svg)$/.test(name)) continue
  // SVG's namespace identifies the format and makes no network request.
  const text = body.toString().replaceAll('xmlns="http://www.w3.org/2000/svg"', '')
  if (/\/Users\/|\/home\/|[\w.]+@[\w-]+\.\w|\w\.(app|com|dev)\b|https?:\/\/|(?:src=|url\()["']?\/\//i.test(text))
    throw new Error(`${name} contains a private path or outside address`)
}
rmSync(to, { recursive: true, force: true })
for (const [name, body] of Object.entries(files)) {
  const path = join(to, name)
  mkdirSync(dirname(path), { recursive: true })
  writeFileSync(path, body)
}
console.log(`${Object.keys(files).length} files`)
