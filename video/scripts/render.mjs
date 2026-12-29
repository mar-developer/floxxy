// Renders the picture, without sound.
//   node scripts/render.mjs film <Explainer|Captioned> <file.mp4>
//   node scripts/render.mjs stills <Explainer|Captioned> <folder> <frame> [frame ...]
// CHROME names the headless browser to use, so that nothing is downloaded.
import { bundle } from '@remotion/bundler'
import { renderMedia, renderStill, selectComposition } from '@remotion/renderer'
import { mkdirSync, rmSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('..', import.meta.url))
const [kind, id, to, ...frames] = process.argv.slice(2)
if (!['film', 'stills'].includes(kind) || !to) throw new Error('say film or stills, which one, and where to')
const browserExecutable = process.env.CHROME
if (!browserExecutable) throw new Error('set CHROME to a headless Chrome')
const outDir = join(root, 'work/bundle')
const serveUrl = await bundle({ entryPoint: join(root, 'src/index.tsx'), publicDir: join(root, 'public'), outDir, symlinkPublicDir: true, enableCaching: false })
const base = { serveUrl, browserExecutable, logLevel: 'warn' }
const composition = await selectComposition({ ...base, id })
if (kind === 'stills') {
  mkdirSync(to, { recursive: true })
  for (const f of frames.map(Number)) await renderStill({ ...base, composition, frame: f, output: join(to, `${String(f).padStart(4, '0')}.png`) })
} else {
  let shown = 0
  await renderMedia({
    ...base, composition, codec: 'h264', outputLocation: to, muted: true,
    crf: 12, x264Preset: 'veryfast', imageFormat: 'jpeg', jpegQuality: 96, colorSpace: 'bt709', pixelFormat: 'yuv420p',
    concurrency: process.env.CONCURRENCY ? Number(process.env.CONCURRENCY) : null,
    onProgress: ({ progress }) => { if (progress >= shown + 0.1) { shown = progress; console.log(`${Math.round(progress * 100)}%`) } },
  })
}
rmSync(outDir, { recursive: true, force: true })
