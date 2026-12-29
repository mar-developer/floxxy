// The made-up desktop: public/desktop, put together as its own website does.
import { memo, useMemo } from 'react'
import { staticFile } from 'remotion'
// @ts-ignore: plain JavaScript from the site
import { PARTS, scene } from '../public/desktop/apps.js'
import shell from '../public/desktop/shell.json'

export type Name = 'Files' | 'Globe' | 'Shell'
type Props = { os: 'mac' | 'pc'; order: Name[]; chosen: string }

/** Left, top and width of each window, in hundredths of the screen. They leave the sea, the
    terminal and the rocks open along the bottom, and the page's picture open on the right. */
const PLACES: Record<Name, [number, number, number]> = { Files: [3, 8.5, 47], Globe: [47, 12.5, 50], Shell: [20, 36.5, 44] }
const DOCK = ['files', 'globe', 'shell', 'code', 'chat', 'vinyl', 'notebook', 'post']
const MENUS: Record<Name, string[]> = { Files: ['View', 'Go'], Globe: ['View', 'History'], Shell: ['View'] }
const CLOCK = { mac: 'Tue Dec 29  10:24 AM', pc: '10:24 AM\n12/29/2026' }

const part = (kind: string, inside: string) => `<div class="d-part d-${kind}">${inside}</div>`
const icon = (os: string, name: string) => `<img src="${staticFile(`desktop/${os}/${name}.webp`)}" alt="">`

function build({ os, order, chosen }: Props) {
  const wins = [...order].reverse().map(name => {
    const app = scene(name) as HTMLElement
    for (const one of app.querySelectorAll('.one')) one.classList.toggle('on', one.textContent === chosen)
    const [x, y, w] = PLACES[name]
    const night = name === 'Shell' ? ' night' : ''
    return `<div class="win ${name.toLowerCase()}${night}" style="--x:${x};--y:${y};--w:${w}"><b>${icon(os, name.toLowerCase())}${name}</b>${app.outerHTML}</div>`
  })
  const front = order[0]
  const apps = DOCK.map(n => {
    const open = order.some(o => o.toLowerCase() === n)
    return `<i class="${open ? 'open' : ''} ${n === front.toLowerCase() ? 'here' : ''}">${icon(os, n)}</i>`
  })
  const menus = ['File', 'Edit', ...MENUS[front], 'Window', 'Help'].map(m => `<span>${m}</span>`).join('')
  const bar = shell.bar.replace(/(<b id="front">)[^<]*/, `$1${front}`)
    .replace(/<span id="menus">.*<\/span><\/span>/, `<span id="menus">${menus}</span>`)
  return `<img class="wall" src="${staticFile(`desktop/wall-${os}.webp`)}" alt="">
    <div class="wins">${PARTS}${wins.join('')}</div>
    ${bar.replace('<time></time>', `<time>${CLOCK.mac}</time>`)}
    <div class="dock"><i class="start">${shell.egg}</i>${part('look', shell.look)}${part('views', shell.views)}${apps.join('')}${part('down', shell.down)}${part('bin', shell.bin)}</div>
    ${shell.tray.replace('<time></time>', `<time>${CLOCK.pc}</time>`)}`
}

export const Desktop = memo(({ os, order, chosen }: Props) => {
  const html = useMemo(() => build({ os, order, chosen }), [os, order, chosen])
  return <div className={`os-${os}`} style={{ position: 'absolute', inset: 0 }}><div className="screen" dangerouslySetInnerHTML={{ __html: html }} /></div>
}, (a, b) => a.os === b.os && a.chosen === b.chosen && a.order.join() === b.order.join())
