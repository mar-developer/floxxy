// Mixes the narration with the app's own sounds and masters them.
//   node scripts/mix.mjs <file.wav>
// The voice is cut at the gaps between its lines and never stretched. Each
// sound plays where the core asked for it, lower while the voice speaks.
import { spawnSync } from 'node:child_process'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const LOUD = -14, PEAK = -1.5 // LUFS, and dBTP with half a decibel spare for AAC
const root = fileURLToPath(new URL('..', import.meta.url)), out = process.argv[2]
if (!out) throw new Error('say where to write the sound')
const json = f => JSON.parse(readFileSync(join(root, 'public/birds', f), 'utf8'))
const plan = json('plan.json'), { cues } = json('birds.json'), length = plan.frames / plan.rate
const run = args => {
  const r = spawnSync('ffmpeg', ['-hide_banner', '-nostats', '-y', ...args], { encoding: 'utf8' })
  if (r.status) throw new Error(r.stderr.slice(-2000))
  return r.stderr
}
const spoken = plan.shots.flatMap(s => s.captions.flat().map(w => [s.from / plan.rate + w.start, s.from / plan.rate + w.end]))
const lines = plan.shots.filter(s => s.voice).map(s => s.voice)
const inputs = ['-i', join(root, 'public/voice/narration.mp3')], filters = []
lines.forEach((v, i) => {
  // Half of the shortest gap is a safe place to cut.
  const from = Math.max(0, v.from - 0.08), to = v.to + 0.1
  filters.push(`[0:a]atrim=${from}:${to},asetpts=PTS-STARTPTS,afade=t=in:d=0.02,afade=t=out:st=${to - from - 0.04}:d=0.04,aresample=48000,adelay=${Math.round((v.at - (v.from - from)) * 1000)}:all=1[v${i}]`)
})
filters.push(`${lines.map((_, i) => `[v${i}]`).join('')}amix=${lines.length}:normalize=0:duration=longest,highpass=70,acompressor=threshold=-26dB:ratio=2.5:attack=8:release=140:makeup=1,volume=9dB[voice]`)
cues.forEach((c, i) => {
  const at = c.at / plan.rate, under = spoken.some(([a, b]) => at < b && at + 0.35 > a)
  inputs.push('-i', join(root, '../sounds', `${c.clip}.wav`))
  filters.push(`[${i + 1}:a]aresample=48000,volume=${(c.gain * (under ? 0.35 : 0.9)).toFixed(3)},adelay=${Math.round(at * 1000)}:all=1[c${i}]`)
})
filters.push(`[voice]${cues.map((_, i) => `[c${i}]`).join('')}amix=${cues.length + 1}:normalize=0:duration=longest,apad,atrim=0:${length}[mix]`)

const master = (gain, to) => run([...inputs, '-filter_complex', `${filters.join(';')};[mix]volume=${gain}dB,aresample=192000,alimiter=limit=${10 ** (PEAK / 20)}:attack=4:release=60:level=0,aresample=48000,aformat=sample_fmts=s16:channel_layouts=stereo,ebur128=peak=true[out]`,
  '-map', '[out]', '-map_metadata', '-1', '-fflags', '+bitexact', '-flags:a', '+bitexact', ...to])
const read = log => ({ loud: +log.match(/.*I:\s+(-?[\d.]+) LUFS/s)[1], peak: +log.match(/.*Peak:\s+(-?[\d.]+) dBFS/s)[1] })
let gain = 0, now
for (let i = 0; i < 4; i++) {
  now = read(master(gain, ['-f', 'null', '-']))
  if (Math.abs(now.loud - LOUD) < 0.1) break
  gain += LOUD - now.loud
}
now = read(master(gain, [out]))
console.log(`${now.loud} LUFS, ${now.peak} dBTP, ${length.toFixed(2)} s`)
if (Math.abs(now.loud - LOUD) > 0.3 || now.peak > -1) throw new Error('the master missed its level')
