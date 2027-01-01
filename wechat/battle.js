const data = require('./data')
const medals = require('./medals')
const { tier } = require('./practice')
const { cream, gold, muted, mint, coral } = require('./canvas')

function equipped(p, slot) {
  return p.items.find(i => i.slot === slot && i.equipped) || { skin: 0, form: 1 }
}
function hero(s, p, x, feet, w, t) {
  const cloth = equipped(p, 1), pet = equipped(p, 2)
  const bob = Math.round(1.4 * Math.sin(t / 300))
  s.bevel(x - w * 0.34, feet - 3, w * 0.68, 7, 'rgba(29,15,39,.56)', 3)
  s.sprite(cloth.skin ? 'dresses' : 'roles', cloth.skin ? cloth.skin - 1 : p.role,
    x, feet - w * 0.41 + bob, w)
  if (pet.skin) s.sprite('styles', 48 + (pet.form - 1) * 16 + pet.skin,
    x + w * 0.47, feet - w * 0.24 - bob * 2, Math.floor(w * 0.51))
}
function coin(s, x, y, amount) {
  s.bevel(x - 8, y - 8, 16, 16, '#ff9e3d', 4)
  s.bevel(x - 7, y - 8, 14, 13, '#ffe07c', 4)
  s.rect(x - 2, y - 4, 4, 6, '#c86c2f')
  s.text(amount, x + 15, y, 16, gold, 'left', true, 66)
}
function mastery(s, p, x, y, w) {
  const n = tier(p.effort)
  const next = data.required[n + 1]
  const paint = equipped(p, 0).skin
  s.panel(x, y, w, 80, '#65547b', s.gradient(y, 80, '#34305a', '#26264a'))
  s.panel(x + 12, y + 12, 56, 56, '#a57e63', '#1a1936')
  s.sprite('weapons', n * data.weapons.length + p.weapon, x + 40, y + 40, 52)
  if (paint) s.sprite('styles', paint, x + 61, y + 60, 24)
  s.text(data.weapons[p.weapon], x + 80, y + 24, 17, cream, 'left', true, 120)
  s.text(data.tiers[n], x + w - 16, y + 24, 15, gold, 'right', true)
  s.bar(x + 80, y + 39, w - 96, 9, next ? p.effort / next : 1, mint)
  s.text(paint ? data.names[0][paint] : '武器成长', x + 80, y + 61, 12, muted, 'left')
  s.text(next ? p.effort + ' / ' + next + '   下一阶 · ' + data.tiers[n + 1] : '已成神器 · ' + p.effort + ' 点',
    x + w - 16, y + 61, 12, mint, 'right')
}

function home(g, t) {
  const { s, p } = g
  const extra = s.h - 680, h = 273 + Math.round(extra * 0.45)
  s.landscape('portrait', 0, h)
  s.rect(0, 0, 390, 75, s.gradient(0, 75, 'rgba(16,17,46,.66)', 'rgba(16,17,46,0)'))
  s.panel(15, 10, 163, 33, '#666092', 'rgba(23,20,53,.9)')
  s.text('◆', 29, 27, 10, g.online ? mint : gold)
  s.text(p.name, 42, 27, 13, cream, 'left', true, 55)
  s.text(g.online ? '课堂档案 ›' : '绑定课堂 ›', 168, 27, 13, g.online ? mint : gold, 'right')
  s.hit(8, 4, 176, 47, () => g.go('link'))
  s.panel(280, 10, 95, 33, '#706185', 'rgba(23,20,53,.9)')
  coin(s, 298, 27, p.balance)
  s.hit(277, 4, 105, 47, () => g.shop(0))
  const ty = h * 0.286
  const c = s.c
  c.save()
  c.font = 'bold 46px serif'
  c.textAlign = 'center'
  c.textBaseline = 'middle'
  c.lineJoin = 'round'
  c.strokeStyle = '#411f46'
  c.lineWidth = 6
  c.strokeText('一 字 成 军', 195, ty + 3)
  c.fillStyle = '#c06236'
  c.fillText('一 字 成 军', 195, ty + 3)
  c.fillStyle = s.gradient(ty - 21, 42, '#fffde3', '#ffe29e')
  c.fillText('一 字 成 军', 195, ty)
  c.restore()
  s.bevel(117, ty + 32, 156, 27, '#812f33', 11)
  s.text('◆   虚 词 单 人 练 习   ◆', 195, ty + 46, 13, '#ffebae', 'center', true)
  hero(s, p, 109, Math.round(h * 0.876), Math.round(h * 0.386), t)
  for (let i = 0; i < 12; i++) {
    const y = (i * 59 + t / 65) % (h - 65) + 50
    const x = (i * 79 + 18 + Math.sin(t / 670 + i) * 12) % 390
    s.rect(Math.round(x), Math.round(y), 3, 2, i % 2 ? '#ff9359' : '#fff2b5')
  }
  s.rect(0, h - 21, 390, 22, s.gradient(h - 21, 21, 'rgba(31,26,55,0)', '#1f1e3e'))
  s.rect(0, h, 390, s.h - h, s.gradient(h, s.h - h, '#1f1e3e', '#13152d'))
  const space = s.h - h - 407
  const gap = 13 + Math.floor(space / 5)
  const base = h + 3 + Math.round(space / 10)
  mastery(s, p, 18, base, 354)
  s.hit(18, base, 354, 80, () => g.go('growth'))
  const y = base + 80 + gap
  const r = p.round, active = r && r.answers.length < r.deck.length
  const action = active ? '继续练习   ' + r.answers.length + ' / ' + r.deck.length : '开始练习   ·   10 题'
  s.button(18, y, 354, 60, action, active ? () => g.resume() : () => g.begin('mixed'), true, 21)
  const sub = y + 63 + gap
  s.button(18, sub, 171, 51, '单字专项', () => g.go('words'), false, 17)
  s.button(201, sub, 171, 51, '错题本  ' + p.mistakes.length, () => g.review(), false, 17)
  const middle = sub + 72 + Math.floor(gap / 2)
  if (active) {
    s.text('另开一组混合练习  ›', 195, middle, 14, gold)
    s.hit(70, middle - 17, 250, 37, () => g.begin('mixed', null, true))
  } else if (r) {
    s.text('回看上一组成绩与解析  ›', 195, middle, 14, gold)
    s.hit(70, middle - 17, 250, 37, () => g.go('result'))
  } else {
    s.text('18 个虚词    ·    540 个考点    ·    每题即看解析', 195, middle, 13, muted)
  }
  const foot = s.h - 108 - Math.floor(space / 6)
  s.rect(19, foot - 7, 352, 1, '#444779')
  const links = [['成长录', 'medals', 67, () => g.go('growth')], ['勋章册', 'medals', 23, () => g.book()],
    ['装扮阁', 'styles', 32, () => g.shop(0)], ['武器库', 'weapons', 10, () => g.shop(4)]]
  links.forEach(([name, atlas, id, fn], i) => {
    const x = 60 + i * 90
    s.sprite(atlas, id, x, foot + 32, 48)
    s.text(name, x, foot + 74, 15, cream, 'center', true)
    s.hit(x - 44, foot, 88, 95, fn)
  })
}

function words(g) {
  const { s } = g
  s.header('单字专项', () => g.go('home'))
  s.landscape('sunset', 67, 125)
  s.rect(0, 67, 390, 125, 'rgba(24,14,40,.57)')
  s.text('选一个字，读懂它的不同用法', 195, 121, 20, cream, 'center', true)
  s.text('每组最多十题', 195, 153, 14)
  const dy = (s.h - 234) / 6
  data.words.forEach((w, i) => {
    const x = 18 + i % 3 * 121, y = 214 + Math.floor(i / 3) * dy
    s.button(x, y, 111, dy - 13, '', () => g.begin('word', w))
    s.text(w, x + 31, y + (dy - 13) / 2, 25, gold, 'center', true)
    s.text(data.pool.filter(q => data.bank[q].target === w).length + ' 题', x + 76, y + (dy - 13) / 2, 13, cream)
  })
}

function sentence(s, q, y) {
  const chars = Array.from(q.text)
  const font = chars.length <= 13 ? 24 : chars.length <= 26 ? 22 : 19
  const count = Math.ceil(chars.length / Math.floor(313 / font))
  const line = Math.ceil(chars.length / count)
  for (let i = 0; i < chars.length; i++) {
    const row = Math.floor(i / line), n = Math.min(line, chars.length - row * line)
    const x = 195 + ((i % line) - (n - 1) / 2) * font
    const top = y + (row - (count - 1) / 2) * (font + 9)
    if (i === q.position) s.bevel(x - font / 2, top - font / 2 - 3, font, font + 6, '#b23d31', 3)
    s.text(chars[i], x, top, font - 1, i === q.position ? '#fff7e3' : '#352334', 'center', true)
  }
}

function quiz(g, t) {
  const { s, p } = g, r = p.round
  const i = g.index, current = r.deck[i], a = r.answers[i], q = data.bank[current.qid]
  const extra = s.h - 680, artH = 90 + Math.round(extra * 0.42)
  const back = () => g.go(g.viewing ? 'result' : 'home')
  const title = r.mode === 'mixed' ? '混合练习' : r.mode === 'word' ? '「' + r.word + '」专项' : '错题重练'
  s.header(g.viewing ? '回看解析' : title, back, (i + 1) + ' / ' + r.deck.length)
  s.landscape('sunset', 59, artH)
  const dt = t - g.answerTime
  const hit = a && dt < 550 && dt >= 0 ? Math.sin(Math.PI * dt / 550) : 0
  hero(s, p, 83 + (a && a.delta > 0 ? hit * 80 : -hit * 17), 59 + artH * .88, Math.min(91, artH * .9), t)
  const right = a && a.delta > 0
  const rune = 305 + (right ? hit * 22 : 0), cy = 58 + artH / 2
  s.panel(rune - 25, cy - 25, 50, 50, gold, '#7d3238', 10)
  s.text(q.target, rune, cy, 29, cream, 'center', true)
  if (hit && right) {
    const x = 120 + Math.min(1, dt / 285) * 180
    const paint = equipped(p, 0).skin
    const colors = ['#ffe17a','#6cf1bf','#8ceaff','#ff885b','#ce91ff','#ffa4cb','#5cbaff','#9c9aff','#ffcd60']
    s.bevel(x - 66, cy, 66, 9, colors[paint], 4)
    s.rect(x - 43, cy + 3, 42, 3, cream)
    s.sprite('weapons', tier(p.effort) * data.weapons.length + p.weapon, x, cy, 50)
  }
  const by = 59 + artH
  s.bar(0, by - 3, 390, 7, (i + (a ? 1 : 0)) / r.deck.length, mint)
  const top = by + 15
  s.panel(17, top, 356, 133, '#dda46c', s.gradient(top, 133, '#fff4d8', '#f5dfba'))
  s.text(q.instruction, 195, top + 24, 15, '#825032', 'center', true, 324)
  sentence(s, q, top + 81)
  const step = 49 + Math.floor(extra * 0.098)
  current.options.forEach((label, j) => {
    const y = top + 146 + j * step
    const key = a && a.key === j, wrong = a && a.choice === j && !key
    const color = key ? mint : wrong ? coral : '#646b9d'
    s.panel(18, y, 354, step - 7, color, key ? '#194547' : wrong ? '#592d45' : '#30345b')
    const mid = y + (step - 7) / 2
    s.text('ABCD'[j], 44, mid, 17, key || wrong ? color : gold, 'center', true)
    s.rect(65, mid - 10, 1, 20, color)
    s.text(label, 83, mid, 17, cream, 'left', true, 226)
    if (key || wrong) s.text(key ? '正确' : '所选', 355, mid, 13, color, 'right', true)
    if (!a) s.hit(18, y, 354, step - 7, () => g.answer(j))
  })
  const bottom = top + 146 + 4 * step
  if (!a) {
    const streak = i ? r.answers[i - 1].streak : 0
    s.text(streak ? '已连对 ' + streak + ' 题' : '点选答案，即刻查看解析', 195, bottom + 40, 16, gold, 'center', true)
    s.text('答对 +10 分   ·   答错 −5 分   ·   每次作答都有成长', 195, bottom + 74, 13, muted)
    s.text('返回首页会保留进度', 195, s.h - 30, 13, muted)
    return
  }
  const note = right ? '答对了  +10' : '再看看  −5'
  s.text(note + (a.bonus ? '    奖励 +' + a.bonus : ''), 20, bottom + 15, 15, right ? mint : coral, 'left', true)
  const medal = !g.viewing && g.newMedal
  s.text(medal ? '点亮 · ' + medals[medal - 1].name : '成长 +' + (right ? 2 : 1), 369, bottom + 15, 14, gold, 'right', true, 155)
  const font = a.explain.length > 69 ? 13 : 14
  s.lines(a.explain, 21, bottom + 41, 345, font, cream, 'left', 4)
  const last = i + 1 === r.deck.length
  s.button(18, s.h - 65, 354, 48, last ? '查看成绩' : '下一题  ›', () => {
    if (dt < 240) return
    if (last) g.go('result')
    else { g.index++; g.newMedal = 0; g.draw() }
  }, true)
}

function result(g, t) {
  const { s, p } = g, r = p.round
  const n = r.answers.length
  const right = r.answers.filter(a => a.delta > 0).length
  const points = r.answers.reduce((sum, a) => sum + a.delta + a.bonus, 0)
  const extra = s.h - 680
  s.header('练习结算', () => g.go('home'))
  const h = 164 + Math.floor(extra * .6)
  s.landscape('portrait', 59, h)
  hero(s, p, 100, 59 + h * .91, 112, t)
  s.panel(188, 59 + h / 2 - 52, 173, 104, gold, 'rgba(32,24,57,.88)')
  s.text(right === n ? '全对！' : '本组答对', 274, 59 + h / 2 - 23, 16, gold, 'center', true)
  s.text(right + ' / ' + n, 274, 59 + h / 2 + 17, 33, cream, 'center', true)
  let y = 59 + h + 25
  for (const [i, label, value] of [[0, '本组积分', (points > 0 ? '+' : '') + points],
    [1, '获得成长', '+' + (n + right)], [2, '最高连对', Math.max(...r.answers.map(a => a.streak))]]) {
    s.text(label, 76 + i * 119, y, 14, muted)
    s.text(value, 76 + i * 119, y + 32, 24, gold, 'center', true)
  }
  mastery(s, p, 18, y + 64, 354)
  y += 177 + Math.floor(extra * .16)
  s.text('点题号回看解析', 195, y, 14, muted)
  r.answers.forEach((a, i) => {
    const x = 195 + (i - (n - 1) / 2) * 36
    s.panel(x - 15, y + 23, 30, 36, a.delta > 0 ? mint : coral, a.delta > 0 ? '#1d454b' : '#562f46')
    s.text(i + 1, x, y + 41, 15, cream, 'center', true)
    s.hit(x - 17, y + 18, 34, 47, () => { g.viewing = true; g.index = i; g.go('quiz') })
  })
  s.text(g.online ? '成长与装扮已同步到课堂' : '本组记录已保存到本机', 195, s.h - 115, 14, muted)
  s.button(18, s.h - 82, 140, 53, '回到首页', () => g.go('home'))
  s.button(170, s.h - 82, 202, 53, p.mistakes.length ? '订正错题' : '再练一组', () => {
    if (p.mistakes.length) g.review()
    else g.begin(r.mode === 'word' ? 'word' : 'mixed', r.word)
  }, true)
}

module.exports = { home, words, quiz, result, mastery, hero, equipped }
