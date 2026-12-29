// Time the exact module embedded in the demo, without canvas uploads.
// scripts/build-try.sh && node scripts/time-motion.mjs target/try.html
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { performance } from "node:perf_hooks";

const html = readFileSync(process.argv[2], "utf8");
const wasm = gunzipSync(Buffer.from(html.match(/atob\('([^']+)'\)/)[1], "base64"));
const { instance } = await WebAssembly.instantiate(wasm, {});
const c = instance.exports;
const text = new TextDecoder();
const names = Array.from({ length: c.catalog_count() }, (_, i) =>
  text.decode(new Uint8Array(c.memory.buffer, c.name(i), c.name_len(i)))
);

// Same tracks and sampling windows as the studio time-motion command.
// Columns are action, Behaviour discriminant, initial steps, rate and samples.
const cases = [
  ["Walk", 1, 0, 60, 96],
  ["Fly", 3, 0, 60, 96],
  ["Watch", 0, 0, 30, 15],
  ["Look", 10, 51, 20, 72],
  ["Sleep", 13, 214, 10, 72],
];
const step = (dt, x, y) => c.step(dt, x, y, 0, 0, 0, 100000, 100000, 2);
console.log("name size action steps changed median_ms slowest_ms busy_percent");
for (const [id, name] of names.entries()) {
  for (const size of [1, 2]) {
    for (const [action, expected, initial, rate, count] of cases) {
      c.launch(0);
      c.choose_chicken(id, size);
      c.quick_rest(true);
      step(0, 50000, 50000);
      for (let i = 0; i < initial; i++) step(0.1, 50000, 50000);
      const times = [];
      let changed = 0;
      for (let i = 0; i < count; i++) {
        let x = 50000, y = 50000;
        if (action === "Walk" || action === "Fly") {
          const t = i % 24 / 12 - 1;
          const [u, v] = [[1,t],[-t,1],[-1,-t],[t,-1]][Math.floor(i / 24)];
          const gap = action === "Walk" ? 96 : 850;
          x = c.left(0) + Math.floor(c.side(0) / 2) / 2 + gap * u;
          y = c.top(0) + Math.round(c.side(0) * 0.72) / 2 + gap * v;
        }
        const start = performance.now();
        step(1 / rate, x, y);
        const pixels = c.pixels(0);
        times.push(performance.now() - start);
        if (!pixels || c.action() !== expected) throw Error([name, size, action, i, c.action()]);
        changed += c.changed(0);
      }
      times.sort((a, b) => a - b);
      const median = (times[(count-1)>>1] + times[count>>1]) / 2;
      const busy = times.reduce((sum, ms) => sum + ms, 0) * rate / (10 * count);
      console.log(name, size === 1 ? "Medium" : "Large", action, count, changed,
        median.toFixed(3), times.at(-1).toFixed(3), busy.toFixed(2));
    }
  }
}
