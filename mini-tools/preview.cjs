// Build the playable guest version as a single offline browser document.
'use strict'
const fs = require('node:fs')
const path = require('node:path')
const vm = require('node:vm')

const source = path.resolve(__dirname, '../wechat')
const output = path.resolve(__dirname, '../output/一字成军-单人练习.html')

// Bundle only static local imports, leaving the classroom configuration unread.
const modules = new Map()
function bundle(file) {
  if (modules.has(file)) return
  modules.set(file, '')
  if (file === 'config.js') {
    modules.set(file, "module.exports = { api: '' }")
    return
  }
  const code = fs.readFileSync(path.join(source, file), 'utf8')
  const resolved = code.replace(/\brequire\(\s*(['"])(\.[^'"]+)\1\s*\)/g, (_, quote, request) => {
    const name = path.posix.join(path.posix.dirname(file), request)
    if (name.startsWith('../')) throw Error('Import outside wechat: ' + name)
    const child = name.endsWith('.js') ? name : name + '.js'
    bundle(child)
    return 'require(' + JSON.stringify(child) + ')'
  })
  modules.set(file, resolved)
}
bundle('game.js')
const factories = Array.from(modules, ([file, code]) =>
  JSON.stringify(file) + ': function(module, exports, require) {\n' + code + '\n}'
)
const images = {}
for (const name of fs.readdirSync(source, { recursive: true }).sort()) {
  if (name !== 'medals.png' && !(name.startsWith('art' + path.sep) && name.endsWith('.png'))) continue
  const pathKey = name.split(path.sep).join('/')
  images[pathKey] = 'data:image/png;base64,' + fs.readFileSync(path.join(source, name), 'base64')
}

// This function runs in the browser. Use a real HTMLImageElement so the exact
// classroom sprite sheets can be passed straight to CanvasRenderingContext2D.
function preview(factories, images) {
  const screen = document.querySelector('canvas')
  const local = new Map()
  let storage
  try { storage = window.localStorage } catch (_) {}
  function size() {
    const { width, height } = screen.getBoundingClientRect()
    return { windowWidth: width, windowHeight: height, pixelRatio: Math.max(2, window.devicePixelRatio || 1) }
  }
  window.wx = {
    createCanvas: () => screen,
    createImage() {
      const image = new Image()
      const src = Object.getOwnPropertyDescriptor(HTMLImageElement.prototype, 'src')
      Object.defineProperty(image, 'src', {
        get() { return src.get.call(image) },
        set(path) {
          const key = path.replace(/^\.?\//, '')
          if (!images[key]) throw Error('Missing image: ' + path)
          src.set.call(image, images[key])
        }
      })
      return image
    },
    getWindowInfo: size,
    getStorageSync(key) {
      const raw = storage ? storage.getItem(key) : local.get(key)
      return raw ? JSON.parse(raw) : ''
    },
    setStorageSync(key, value) {
      const raw = JSON.stringify(value)
      if (storage) storage.setItem(key, raw)
      else local.set(key, raw)
    },
    removeStorageSync(key) {
      if (storage) storage.removeItem(key)
      else local.delete(key)
    },
    onTouchEnd(handler) {
      screen.addEventListener('pointerup', event => {
        if (!event.isPrimary || event.button !== 0) return
        const { left, top } = screen.getBoundingClientRect()
        handler({ changedTouches: [{ clientX: event.clientX - left, clientY: event.clientY - top }] })
      })
    },
    onShow(handler) {
      document.addEventListener('visibilitychange', () => { if (!document.hidden) handler() })
    },
    onHide(handler) {
      document.addEventListener('visibilitychange', () => { if (document.hidden) handler() })
    },
    onWindowResize(handler) {
      window.addEventListener('resize', () => handler(size()))
    }
  }
  const cache = Object.create(null)
  function require(name) {
    if (!cache[name]) {
      const module = cache[name] = { exports: {} }
      factories[name](module, module.exports, require)
    }
    return cache[name].exports
  }
  require('game.js')
}

const script = ('(' + preview.toString() + ')({\n' + factories.join(',\n') + '\n},' +
  JSON.stringify(images) + ')').replace(/<\/script/gi, '<\\/script')
new vm.Script(script) // Reject a broken bundle before replacing a playable build.
const html = `<!doctype html>
<html lang="zh-CN">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'">
<title>一字成军 · 单人练习</title>
<style>
* { box-sizing:border-box }
html, body { margin:0; width:100%; height:100%; overflow:hidden; overscroll-behavior:none }
body {
  display:grid; place-items:center;
  background:
    radial-gradient(ellipse at 50% 78%, #763d5144, transparent 45%),
    radial-gradient(ellipse at 50% 24%, #313469, transparent 64%),
    #0b0c1b;
}
canvas {
  display:block; touch-action:none; user-select:none; -webkit-user-select:none;
  -webkit-touch-callout:none; -webkit-tap-highlight-color:transparent; cursor:pointer;
  height:min(94vh, 950px); height:min(94dvh, 950px);
  width:auto; aspect-ratio:390 / 800;
  background:#15162f; border-radius:18px;
  box-shadow:0 0 0 1px #ffdb9b60, 0 0 0 7px #101328, 0 0 0 8px #989ad42b,
             0 25px 64px #060715cc, 0 0 100px #6361e020;
}
@media (max-width:600px), (pointer:coarse) {
  body {
    display:block; height:100%; height:100dvh; background:#15162f;
    padding:env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left);
  }
  canvas { width:100%; height:100%; border-radius:0; box-shadow:none }
}
</style>
</head>
<body>
<canvas aria-label="一字成军 · 单人练习"></canvas>
<script>${script}</script>
</body>
</html>
`
fs.mkdirSync(path.dirname(output), { recursive: true })
fs.writeFileSync(output, html)
console.log(output, Buffer.byteLength(html), 'bytes')
