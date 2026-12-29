#!/bin/sh
# Build one offline file, including the rig, data, controls and test script.
set -eu
cd "$(dirname "$0")/.."
. scripts/env.sh
target=wasm32-unknown-unknown
# Keep local source and dependency paths out of the embedded module.
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=."
CARGO_PROFILE_RELEASE_OPT_LEVEL=s CARGO_PROFILE_RELEASE_STRIP=true \
  cargo build --locked --release -p floxxy-core --example chase --target "$target"
module="${CARGO_TARGET_DIR:-target}/$target/release/examples/chase.wasm"
node --input-type=module - "$module" "${1:-target/try.html}" <<'JS'
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
const wasm=readFileSync(process.argv[2]);
const bytes=gzipSync(wasm,{level:9});
const html=readFileSync('web/try.html.in','utf8').replace('WASM_BYTES',bytes.toString('base64'));
const size=Buffer.byteLength(html);
console.log('Wasm',wasm.length,'gzip',bytes.length,'HTML',size,'bytes');
if(wasm.includes('/Users/') || html.includes('/Users/')) throw Error('Local path in demo');
if(size>=512000) throw Error('Over the size limit');
writeFileSync(process.argv[3],html);
JS
