// Coordinates use a 390-wide portrait stage below the WeChat capsule.
const ink = '#15162f', cream = '#fff4d8', gold = '#ffcf76', muted = '#b2b9db'
const mint = '#65f4c7', coral = '#ff937b'
const sheets = {
  roles: [8, 72, 64], dresses: [8, 72, 64], weapons: [32, 40, 40],
  styles: [8, 40, 40], medals: [10, 80, 80]
}

class Stage {
  constructor(wx, redraw) {
    this.wx = wx
    this.canvas = wx.createCanvas()
    this.c = this.canvas.getContext('2d')
    this.images = {}
    this.targets = []
    this.resize()
    Object.keys(sheets).concat(['portrait', 'sunset']).forEach(name => {
      const image = wx.createImage()
      image.onload = () => { this.images[name] = image; redraw() }
      image.src = (name === 'medals' ? '' : 'art/') + name + '.png'
    })
  }
  resize() {
    const wx = this.wx
    const info = wx.getWindowInfo ? wx.getWindowInfo() : wx.getSystemInfoSync()
    const { windowWidth: w, windowHeight: h } = info
    const ratio = Math.min(info.pixelRatio || 1, 3)
    const safe = info.safeArea || { top: 0, bottom: h }
    const cap = wx.getMenuButtonBoundingClientRect && wx.getMenuButtonBoundingClientRect()
    const top = Math.max(safe.top || 0, cap && cap.bottom > 0 ? cap.bottom + 3 : 0)
    const room = Math.max(h * 0.66, Math.min(h, safe.bottom || h) - top)
    this.canvas.width = Math.round(w * ratio)
    this.canvas.height = Math.round(h * ratio)
    this.scale = Math.min(w / 390, room / 680)
    this.h = Math.min(846, Math.floor(room / this.scale))
    this.x = (w - this.scale * 390) / 2
    this.y = top + (room - this.h * this.scale) / 2
    this.c.scale(ratio, ratio)
    this.c.fillStyle = ink
    this.c.fillRect(0, 0, w, h)
    this.c.translate(this.x, this.y)
    this.c.scale(this.scale, this.scale)
    this.c.imageSmoothingEnabled = false
  }
  reset() {
    this.targets = []
    this.rect(0, 0, 390, this.h, this.gradient(0, this.h, '#222348', '#121329'))
  }
  tap(x, y) {
    const a = (x - this.x) / this.scale, b = (y - this.y) / this.scale
    for (let i = this.targets.length - 1; i >= 0; i--) {
      const t = this.targets[i]
      if (a >= t.x && a <= t.x + t.w && b >= t.y && b <= t.y + t.h) return t.action()
    }
  }
  hit(x, y, w, h, action) {
    if (action) this.targets.push({ x, y, w, h, action })
  }
  gradient(y, h, from, to) {
    const g = this.c.createLinearGradient(0, y, 0, y + h)
    g.addColorStop(0, from)
    g.addColorStop(1, to)
    return g
  }
  rect(x, y, w, h, fill) {
    this.c.fillStyle = fill
    this.c.fillRect(x, y, w, h)
  }
  bevel(x, y, w, h, color, n = 5) {
    const c = this.c
    c.fillStyle = color
    c.beginPath()
    c.moveTo(x + n, y)
    c.lineTo(x + w - n, y)
    c.lineTo(x + w, y + n)
    c.lineTo(x + w, y + h - n)
    c.lineTo(x + w - n, y + h)
    c.lineTo(x + n, y + h)
    c.lineTo(x, y + h - n)
    c.lineTo(x, y + n)
    c.closePath()
    c.fill()
  }
  panel(x, y, w, h, edge = '#515581', color = '#292c54', n = 6) {
    this.bevel(x, y, w, h, edge, n)
    this.bevel(x + 1.5, y + 1.5, w - 3, h - 3, color, n - 1)
  }
  button(x, y, w, h, title, action, primary = false, size = 17) {
    this.bevel(x, y + 4, w, h, primary ? '#a43b31' : '#0c0f23', 8)
    const edge = primary ? '#ffe3a0' : '#686a99'
    const bg = primary ? this.gradient(y, h, '#ffd16b', '#ff8c40') : this.gradient(y, h, '#424577', '#30345c')
    this.panel(x, y, w, h, edge, bg, 8)
    if (primary && w > 160) {
      for (const dx of [17, w - 17]) this.text('◆', x + dx, y + h / 2, 10, '#b35b2c')
    }
    this.text(title, x + w / 2, y + h / 2, size, primary ? '#592319' : cream, 'center', true, w - 16)
    this.hit(x, y, w, h + 4, action)
  }
  text(value, x, y, size, color = cream, align = 'center', bold = false, limit = 390) {
    const c = this.c
    c.textAlign = align
    c.textBaseline = 'middle'
    c.fillStyle = color
    c.font = (bold ? 'bold ' : '') + size + 'px sans-serif'
    const s = String(value)
    const width = c.measureText(s).width
    if (width > limit) c.font = (bold ? 'bold ' : '') + Math.floor(size * limit / width) + 'px sans-serif'
    c.fillText(s, x, y)
  }
  lines(s, x, y, width, size, color = cream, align = 'center', leading = 8) {
    const chars = Array.from(s)
    const capacity = Math.max(1, Math.floor(width / size))
    const n = Math.ceil(chars.length / Math.ceil(chars.length / capacity))
    for (let i = 0; i < chars.length;) {
      let end = Math.min(i + n, chars.length)
      while (end < chars.length && '，。！？、；：”」）'.includes(chars[end])) end++
      this.text(chars.slice(i, end).join(''), x, y, size, color, align, false, width)
      i = end
      y += size + leading
    }
    return y
  }
  sprite(name, i, x, y, width) {
    const image = this.images[name]
    if (!image) return
    const [cols, w, h] = sheets[name]
    const height = width * h / w
    this.c.drawImage(image, i % cols * w, Math.floor(i / cols) * h, w, h,
      Math.round(x - width / 2), Math.round(y - height / 2), width, height)
  }
  landscape(name, y, height) {
    const img = this.images[name]
    if (!img) return
    const w = Math.min(img.width, img.height * 390 / height)
    const h = Math.min(img.height, img.width * height / 390)
    this.c.drawImage(img, (img.width - w) / 2, (img.height - h) / 2, w, h, 0, y, 390, height)
  }
  bar(x, y, w, h, fraction, color = gold) {
    this.rect(x, y, w, h, '#10132e')
    const length = Math.round(Math.min(1, Math.max(0, fraction)) * (w - 4))
    this.rect(x + 2, y + 2, length, h - 4, color)
    this.rect(x + 2, y + 2, length, 2, 'rgba(255,255,255,0.38)')
  }
  header(title, back, note) {
    this.button(16, 10, 64, 36, '‹ 返回', back, false, 14)
    this.text(title, 195, 30, 20, cream, 'center', true, 205)
    if (note) this.text(note, 374, 31, 13, gold, 'right', true, 73)
  }
}
module.exports = { Stage, ink, cream, gold, muted, mint, coral }
