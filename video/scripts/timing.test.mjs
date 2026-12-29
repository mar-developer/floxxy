import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
import test from 'node:test'
import { cues, plan, vtt, wordList } from './timing.mjs'

const take = JSON.parse(readFileSync(new URL('../public/voice/narration.words.json', import.meta.url), 'utf8'))
/** The same take, spoken slower or faster. */
const paced = by => {
  const t = list => list.map(w => ({ ...w, start: w.start * by, end: w.end * by }))
  return { duration: take.duration * by, lines: t(take.lines), words: t(take.words) }
}

for (const by of [0.85, 1, 1.2])
  test(`every shot holds its whole line at ${by} times the length`, () => {
    const { lines } = paced(by), { shots, frames } = plan(paced(by))
    assert.equal(shots.length, 9)
    let from = 0
    for (const [i, shot] of shots.entries()) {
      assert.equal(shot.from, from)
      from += shot.frames
      if (!shot.voice) continue
      const said = shot.captions.flat()
      assert.equal(said.map(w => w.text).join(' '), lines[i].text)
      assert.ok(said.at(-1).end <= shot.frames / 60, 'the picture outlasts the words')
      assert.ok(Math.abs(shot.voice.at - shot.from / 60 - said[0].start) < 0.002, 'voice and captions agree')
    }
    assert.equal(from, frames)
    const gaps = shots.slice(1, 8).map((s, i) => s.voice.at - (shots[i].voice.at + shots[i].voice.to - shots[i].voice.from))
    assert.ok(Math.min(...gaps) > 0.15, 'no line runs into the next')
    assert.ok(gaps[3] > 2.1, 'the crow has room after line 4')
  })

test('the sentences the birds act on are found', () => {
  assert.deepEqual(plan(take).shots.map(s => s.parts.length), [2, 2, 1, 2, 2, 1, 1, 1, 0])
})

test('a caption fits on two lines', () => {
  for (const s of plan(take).shots) for (const c of s.captions) assert.ok(c.map(w => w.text).join(' ').length <= 88)
})

test('words that do not match their line stop the build', () => {
  const bad = structuredClone(take)
  bad.words[2].text = 'Foxy.'
  assert.throws(() => plan(bad), /line 1/)
})

test('every caption and word keeps to the voice', () => {
  const p = plan(take), list = cues(p), said = list.flatMap(c => c.words)
  assert.equal(list.length, 12)
  assert.equal(said.map(w => w.text).join(' '), take.words.map(w => w.text).join(' '))
  let k = 0
  for (const [i, line] of take.lines.entries()) {
    // Where the mix puts this line of the recording.
    const { at, from } = p.shots[i].voice
    for (const word of line.text.split(' ')) {
      const heard = take.words[k], shown = said[k++]
      assert.equal(shown.text, word)
      assert.ok(Math.abs(shown.start - (at + heard.start - from)) < 0.003, `${word} starts with the voice`)
      assert.ok(Math.abs(shown.end - (at + heard.end - from)) < 0.003, `${word} ends with the voice`)
    }
  }
  for (const [i, c] of list.entries()) {
    assert.ok(c.start <= c.words[0].start && c.end >= c.words.at(-1).end, 'a caption covers its words')
    if (i) assert.equal(c.start, list[i - 1].end, 'one caption at a time, with no gap')
  }
})

test('the caption files hold what the film shows', () => {
  const p = plan(take), list = cues(p), blocks = vtt(list).trim().split('\n\n')
  assert.equal(blocks.shift(), 'WEBVTT')
  assert.deepEqual(blocks.map(b => b.split('\n').slice(2).join(' ')), list.map(c => c.words.map(w => w.text).join(' ')))
  assert.match(blocks[1], /^2\n00:00:01\.\d{3} --> 00:00:05\.\d{3}\nA chicken that lives on your desktop\nand chases your mouse pointer\.$/)
  const json = JSON.parse(wordList(p, list))
  assert.equal(json.words.length, take.words.length)
  assert.equal(json.words.at(-1).cue, 11)
})
