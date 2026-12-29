#!/bin/sh
# Builds the core for the browser, draws the test pictures with it in Node.js
# and compares their checksums with the stored ones. No window opens.
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh

target=wasm32-unknown-unknown
# Keep local source and dependency paths out of the embedded module.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=."
cargo build --quiet --release -p floxxy-core --example browser_pictures --target "$target"
module="${CARGO_TARGET_DIR:-target}/$target/release/examples/browser_pictures.wasm"

node --input-type=module - "$module" core/tests/picture_set/checksums.txt <<'JS'
import { readFileSync } from "node:fs";

const [module, stored] = process.argv.slice(2).map((path) => readFileSync(path));
if(module.includes("/Users/")) throw Error("Local path in browser module");
const { instance } = await WebAssembly.instantiate(module, {});
const start = instance.exports.draw_set();
const memory = instance.exports.memory.buffer;
const length = new DataView(memory).getUint32(start, true);
const drawn = new TextDecoder().decode(new Uint8Array(memory, start + 4, length));

const lines = drawn.trimEnd().split("\n");
const expected = stored.toString().trimEnd().split(/\r?\n/);
const changed = lines.filter((line, index) => line !== expected[index]);
if (lines.length !== expected.length || changed.length > 0) {
  console.error(`${changed.length} of ${expected.length} pictures differ:\n${changed.join("\n")}`);
  process.exit(1);
}
console.log(`all ${lines.length} pictures match`);
if (!instance.exports.motion_matches()) throw Error("motion checksums differ");
console.log("all motion replays match");
JS
