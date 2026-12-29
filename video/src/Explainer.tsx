import { memo, useEffect, useState } from 'react'
import { AbsoluteFill, Easing, Img, interpolate, staticFile, useCurrentFrame, useDelayRender } from 'remotion'
import '../public/desktop/desktop.css'
import './explainer.css'
import { COLOUR, SCALE } from './data'
import type { Birds, Cue, Plan, Shot, Take } from './data'
import { Desktop } from './Desktop'
import type { Name } from './Desktop'

const clamp = { extrapolateLeft: 'clamp', extrapolateRight: 'clamp' } as const
const out = { ...clamp, easing: Easing.out(Easing.cubic) }

/** The folder that is selected throughout. */
const CHOSEN = 'Recipes'

function Flock({ birds, frame }: { birds: Birds; frame: number }) {
  const [now, , , , , before, left] = birds.frames[frame]
  const picture = (n: number, opacity: number, key: string) => {
    const [x, y, w, h] = birds.boxes[n]
    return <Img key={key} src={staticFile(`birds/${String(n).padStart(4, '0')}.png`)} style={{ position: 'absolute', left: x, top: y, width: w, height: h, maxWidth: 'none', opacity }} />
  }
  return <>{before !== undefined && picture(before, left ?? 0, 'before')}{picture(now, before === undefined ? 1 : Math.min(1, (1 - (left ?? 0)) * 1.6), 'now')}</>
}

function Pointer({ birds, frame }: { birds: Birds; frame: number }) {
  const [, x, y] = birds.frames[frame]
  const click = birds.clicks.find(c => frame >= c.at && frame < c.at + 24)
  const since = click ? frame - click.at : 99
  const press = interpolate(since, [0, 3, 9], [1, 0.86, 1], clamp)
  return <svg viewBox="-60 -60 120 120" width={120} height={120} style={{ position: 'absolute', left: x - 60, top: y - 60, overflow: 'visible' }}>
    {click && <circle r={interpolate(since, [0, 24], [6, 34], out)} fill="none" stroke={COLOUR.orange} strokeWidth={interpolate(since, [0, 24], [6, 0], clamp)} />}
    <g transform={`scale(${1.3 * press})`}>
      <path d="M0 0L24.500 10.800L13.700 14.100L10 24.900Z" fill={COLOUR.ink} stroke="#fff" strokeWidth={4} strokeLinejoin="round" paintOrder="stroke" />
    </g>
  </svg>
}

function Caption({ cues, time }: { cues: Cue[]; time: number }) {
  const cue = cues.find(c => time >= c.start && time < c.end)
  if (!cue) return null
  return <div className="caption"><div>{cue.words.map((w, i) => {
    const said = time >= w.start && time < (cue.words[i + 1]?.start ?? w.end)
    return <span key={i}><span className={said ? 'now' : ''}>{w.text}</span>{i === cue.breakAfter ? <br /> : ' '}</span>
  })}</div></div>
}

function NameTag({ birds, shot, frame }: { birds: Birds; shot: Shot; frame: number }) {
  const n = birds.names.findLast(n => n.at <= frame && n.at >= shot.from)
  if (!n || frame >= shot.from + shot.frames) return null
  const pop = interpolate(frame - n.at, [0, 7], [0.9, 1], { ...clamp, easing: Easing.out(Easing.back(2)) })
  return <div className="name" style={{ transform: `scale(${pop})` }}><b>{n.name}</b><span>{n.breed}</span></div>
}

// The farm page's own cut-out letters.
const CUTS: Record<string, string> = {
  F: 'M8 9Q8 3 16 3H93Q99 3 99 10V32Q99 38 92 38H50V50H82Q88 50 88 56V75Q88 81 81 81H50V114Q50 120 43 120H15Q8 120 8 113Z',
  L: 'M7 10Q7 3 14 3H43Q50 3 50 10V82H93Q99 82 99 89V113Q99 120 92 120H14Q7 120 7 113Z',
  O: 'M54 0C83 0 107 48 107 73C107 103 85 122 54 122C22 122 1 103 1 73C1 47 26 0 54 0Z',
  X: 'M7 3H39Q46 3 48 10L56 33L67 9Q69 3 75 3H102Q111 3 106 13L79 59L108 110Q113 120 103 120H71Q64 120 62 114L52 87L41 114Q39 120 32 120H5Q-4 120 1 110L30 61L2 13Q-3 3 7 3Z',
  Y: 'M6 3H36Q43 3 45 10L54 40L65 10Q67 3 74 3H103Q112 3 107 13L76 77V113Q76 120 69 120H40Q33 120 33 113V77L1 13Q-4 3 6 3Z',
}

function Card({ since }: { since: number }) {
  const arrive = (from: number) => {
    const t = interpolate(since, [from, from + 20], [0, 1], { ...clamp, easing: Easing.out(Easing.back(1.6)) })
    return { transform: `translateY(${(1 - t) * 60}px)`, opacity: Math.min(1, Math.max(0, t * 1.5)) }
  }
  return <div className="card">
    <h1>{[...'FLOXXY'].map((l, i) => <svg key={i} viewBox="0 0 110 134" style={arrive(i * 2)}>
      <g fill={COLOUR.rust}><path d={CUTS[l]} transform="translate(0 12)" /><path d={CUTS[l]} transform="translate(0 6)" /></g>
      <path d={CUTS[l]} fill={i === 2 ? '#fffdf0' : COLOUR.orange} />
      {i === 2 && <circle cx={54} cy={71} r={24} fill={COLOUR.orange} />}
    </svg>)}</h1>
    <p className="what" style={arrive(14)}>A chicken for your mouse pointer.</p>
    <p className="where" style={arrive(20)}>Free for Mac and Windows</p>
  </div>
}

/** The frame is the whole screen from first to last. Only the birds, the pointer and the windows move. */
const Film = memo(({ plan, birds }: { plan: Plan; birds: Birds }) => {
  const frame = useCurrentFrame()
  const [, , names, , , , , windows, card] = plan.shots
  const [one, two] = birds.clicks
  const order: Name[] = frame >= two.at ? ['Globe', 'Shell', 'Files'] : frame >= one.at ? ['Shell', 'Files', 'Globe'] : ['Files', 'Globe', 'Shell']
  // The card slides up over the desktop.
  const end = interpolate(frame, [card.from - 16, card.from], [0, 1], { ...clamp, easing: Easing.inOut(Easing.cubic) })
  const live = <div style={{ position: 'absolute', width: birds.wide, height: birds.high, transformOrigin: '0 0', transform: `scale(${SCALE})` }}>
    {end < 1 && <Desktop os={frame >= windows.from ? 'pc' : 'mac'} order={order} chosen={CHOSEN} />}
    <Flock birds={birds} frame={frame} /><Pointer birds={birds} frame={frame} />
  </div>
  return <AbsoluteFill className="film">
    {end < 1 && live}
    <NameTag birds={birds} shot={names} frame={frame} />
    {end > 0 && <div style={{ position: 'absolute', inset: 0, transform: `translateY(${(1 - end) * 100}%)` }}>
      <Card since={frame - card.from + 12} />
      {end === 1 && live}
    </div>}
  </AbsoluteFill>
})

/** The film at 82 hundredths of its size, with the captions in a band below it. */
function Framed({ plan, birds }: { plan: Plan; birds: Birds }) {
  const time = useCurrentFrame() / plan.rate
  return <AbsoluteFill className="framed">
    <div style={{ position: 'absolute', left: 0, top: 0, width: 1920, height: 1080, transformOrigin: '50% 0', transform: 'translateY(18px) scale(.82)' }}><Film plan={plan} birds={birds} /></div>
    <Caption cues={plan.cues} time={time} />
  </AbsoluteFill>
}

/** The whole film. The bird list is a large file, so it is read here and not passed around. */
export const Explainer = ({ plan, captions }: Take) => {
  const [birds, setBirds] = useState<Birds | null>(null)
  const { delayRender, continueRender, cancelRender } = useDelayRender()
  const [handle] = useState(() => delayRender('birds and fonts'))
  useEffect(() => {
    Promise.all([
      fetch(staticFile('birds/birds.json')).then(r => r.json() as Promise<Birds>),
      ...['750 62px Schibsted', '400 16px Geist'].map(f => document.fonts.load(f)),
    ]).then(([b]) => setBirds(b), cancelRender)
  }, [cancelRender])
  useEffect(() => { if (birds) continueRender(handle) }, [birds, handle, continueRender])
  if (!birds || !plan) return null
  return captions ? <Framed plan={plan} birds={birds} /> : <Film plan={plan} birds={birds} />
}
