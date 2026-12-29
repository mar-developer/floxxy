// Times every shot from the narration: narration.words.json says when each
// line and word is spoken. A new take is one file copy and a new build.
//   node scripts/timing.mjs <words.json> <work folder> [folder for the page's captions]
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

export const RATE = 60
/** Seconds of picture before and after each line, for what the words leave out. */
const ROOM = [
  [0.5, 0.3], // she walks in
  [0.05, 0.3], // run, flight
  [0.05, 0.35], // the names
  [0.05, 2.3], // the crow comes after the last word
  [0.05, 1.7], // the chick steps out after the last word
  [0.05, 1.0], // the family runs together
  [0.05, 0.5], // the clicks
  [0.05, 0.5], // the other desktop
]
const CARD = 4

/** One sentence per caption, and a long one breaks at its colon or comma. */
function captions(words) {
  const text = list => list.map(w => w.text).join(' ')
  const out = []
  let now = []
  for (const w of words) {
    now.push(w)
    if (/[.!?]$/.test(w.text)) { out.push(now); now = [] }
  }
  if (now.length) out.push(now)
  return out.flatMap(list => {
    if (text(list).length <= 88) return [list]
    const cuts = list.map((w, i) => i + 1).filter(i => i < list.length && /[,:;]$/.test(list[i - 1].text))
    const cut = cuts.sort((a, b) => Math.abs(a - list.length / 2) - Math.abs(b - list.length / 2))[0]
    return cut ? [list.slice(0, cut), list.slice(cut)] : [list]
  })
}

/** A long caption takes two lines, as even as they can be. Gives the word to break after. */
function breakAfter(words) {
  const long = list => list.map(w => w.text).join(' ').length
  if (long(words) <= 52) return null
  const widest = i => Math.max(long(words.slice(0, i)), long(words.slice(i)))
  return words.slice(1).map((_, i) => i + 1).sort((a, b) => widest(a) - widest(b))[0] - 1
}

/** Every caption in film time. Each stays until the next, so there is time to read it. */
export function cues({ rate, shots }) {
  const list = shots.flatMap(s => s.captions.map((words, i) => {
    const from = s.from / rate, film = t => +(from + t).toFixed(3)
    return {
      start: film(i ? words[0].start - 0.08 : 0),
      breakAfter: breakAfter(words),
      words: words.map(w => ({ text: w.text, start: film(w.start), end: film(w.end) })),
    }
  }))
  const card = +(shots.at(-1).from / rate).toFixed(3)
  return list.map((c, i) => ({ start: c.start, end: list[i + 1]?.start ?? card, breakAfter: c.breakAfter, words: c.words }))
}

const clock = t => {
  const ms = Math.round(t * 1000), two = n => String(n).padStart(2, '0')
  return `${two(Math.floor(ms / 3600000))}:${two(Math.floor(ms / 60000) % 60)}:${two(Math.floor(ms / 1000) % 60)}.${String(ms % 1000).padStart(3, '0')}`
}
export const vtt = list => 'WEBVTT\n\n' + list.map((c, i) => {
  const text = c.words.map((w, k) => w.text + (k === c.breakAfter ? '\n' : ' ')).join('').trim()
  return `${i + 1}\n${clock(c.start)} --> ${clock(c.end)}\n${text}\n`
}).join('\n')

/** For lighting the spoken word: seconds in the film, and the caption (from 0) each word is in. */
export const wordList = ({ rate, frames }, list) => `{\n "duration": ${+(frames / rate).toFixed(3)},\n "words": [\n${
  list.flatMap((c, cue) => c.words.map(w => '  ' + JSON.stringify({ ...w, cue }))).join(',\n')}\n ]\n}\n`

export function plan({ lines, words }) {
  if (lines.length !== ROOM.length) throw new Error(`${lines.length} lines, not ${ROOM.length}`)
  let frame = 0
  const shots = lines.map((line, i) => {
    const said = words.filter(w => w.start >= line.start - 0.01 && w.end <= line.end + 0.01)
    if (said.map(w => w.text).join(' ') !== line.text) throw new Error(`line ${i + 1} does not match its words`)
    const [before, after] = ROOM[i]
    // Seconds from the start of the shot.
    const at = t => +(t - line.start + before).toFixed(3)
    const shot = {
      from: frame,
      frames: Math.round((before + line.end - line.start + after) * RATE),
      voice: { from: line.start, to: line.end, at: +(frame / RATE + before).toFixed(4) },
      captions: captions(said).map(list => list.map(w => ({ text: w.text, start: at(w.start), end: at(w.end) }))),
    }
    // A sentence is also a caption unless it was too long for one.
    shot.parts = []
    let began = null
    for (const w of said) {
      began ??= at(w.start)
      if (/[.!?]$/.test(w.text)) { shot.parts.push([began, at(w.end)]); began = null }
    }
    frame += shot.frames
    return shot
  })
  shots.push({ from: frame, frames: CARD * RATE, voice: null, captions: [], parts: [] })
  return { rate: RATE, frames: frame + CARD * RATE, shots }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [voice, out, web] = process.argv.slice(2)
  const result = plan(JSON.parse(readFileSync(voice, 'utf8')))
  result.cues = cues(result)
  mkdirSync(out, { recursive: true })
  writeFileSync(`${out}/plan.json`, JSON.stringify(result, null, 1))
  writeFileSync(`${out}/plan.txt`, result.shots.map(s => [s.frames, ...s.parts.flat()].join(' ') + '\n').join(''))
  if (web) {
    writeFileSync(`${web}/demo.vtt`, vtt(result.cues))
    writeFileSync(`${web}/demo.words.json`, wordList(result, result.cues))
  }
  for (const [i, s] of result.shots.entries()) console.log(`shot ${i + 1}: ${(s.from / RATE).toFixed(2)} s, ${(s.frames / RATE).toFixed(2)} s long`)
}
