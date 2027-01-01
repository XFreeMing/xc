// node scripts/build-guide.cjs   (rustup target add wasm32-unknown-unknown)
'use strict';
const fs = require('node:fs');
const { execFileSync } = require('node:child_process');
const path = require('node:path');
process.chdir(path.join(__dirname, '..'));
fs.mkdirSync('target', { recursive:true });
fs.mkdirSync('dist', { recursive:true });
const dst = 'dist/一字成军-武器图鉴.html';
const wasm = 'target/armory.wasm';
const sysroot = process.env.WASM_SYSROOT;
execFileSync('rustc', [
  '--target', 'wasm32-unknown-unknown', '--crate-type', 'cdylib', '--edition=2024',
  '-Copt-level=s', '-Cpanic=abort', '-Cstrip=symbols',
  ...(sysroot ? ['--sysroot', sysroot] : []),
  'scripts/armory-preview.rs', '-o', wasm,
], { stdio:'inherit' });
const bytes = fs.readFileSync(wasm);
new WebAssembly.Module(bytes);
const html = fs.readFileSync('scripts/armory-guide.html', 'utf8');
fs.writeFileSync(dst, html.replace('__WASM_BASE64__', bytes.toString('base64')));
console.log(dst, fs.statSync(dst).size, 'bytes');
