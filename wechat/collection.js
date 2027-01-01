const { cream, gold, muted, mint, coral } = require('./canvas')
const { mastery, hero, equipped } = require('./battle')
const { quote, tier } = require('./practice')
const data = require('./data')
const medals = require('./medals')
const tabs = ['涂装', '服装', '伙伴', '主将', '武器']

function pages(s, y, page, count, fn) {
  s.button(18, y, 88, 36, '‹ 上页', () => fn((page - 1 + count) % count), false, 14)
  s.text((page + 1) + '  /  ' + count, 195, y + 19, 14, muted)
  s.button(284, y, 88, 36, '下页 ›', () => fn((page + 1) % count), false, 14)
}

function growth(g, t) {
  const { s, p } = g
  const more = s.h - 680
  s.header('我的成长录', () => g.go('home'))
  const h = 107 + Math.floor(more * .35)
  s.landscape('sunset', 63, h)
  hero(s, p, 90, 63 + h * .9, 100, t)
  s.panel(175, 63 + h / 2 - 39, 194, 78, '#997454', 'rgba(29,23,51,.90)')
  s.text(p.name, 272, 63 + h / 2 - 15, 18, gold, 'center', true, 165)
  s.text('作答 ' + p.total + ' 题   ·   答对 ' + p.correct, 272, 63 + h / 2 + 14, 14, cream, 'center', false, 173)
  mastery(s, p, 18, 76 + h, 354)
  const y = 177 + h
  const labels = ['勇于尝试', '字海探索', '错题攻克', '越战越勇', '连对纪录', '稳步精进']
  const tips = ['不同考点', '不同虚词', '改对旧题', '错后答对另一题', '连续答对不同题', '后 3 题比前 3 题']
  const step = 70 + Math.floor(more * .14)
  labels.forEach((label, i) => {
    const x = 18 + (i % 2) * 182, top = y + Math.floor(i / 2) * step
    s.panel(x, top, 172, step - 9)
    s.text(label, x + 12, top + 19, 15, cream, 'left', true)
    s.text((i === 5 ? '+' : '') + p.stats[i], x + 155, top + 22, 20, mint, 'right', true)
    s.text(tips[i], x + 12, top + step - 26, 12, muted, 'left')
  })
  const first = p.first === null ? (p.milestone ? '首件神器缺少旧记录' : '成长达到 70 点，解锁首件神器') :
    '首件神器 · ' + data.weapons[p.first] + '    第 ' + p.milestone + ' 题'
  s.text(first, 195, y + 3 * step + 22, 16, gold, 'center', true, 347)
  s.text(data.weapons[p.weapon] + ' 已陪你作答 ' + (p.weapons[p.weapon] || 0) + ' 次', 195, y + 3 * step + 52, 14, muted)
  s.button(18, s.h - 80, 354, 51, '我的勋章    ' + p.medals.length + ' / 100', () => g.book(), true)
}

function book(g) {
  const { s, p, page, pick } = g
  s.header('百枚勋章', () => g.go('home'), p.medals.length + ' / 100')
  const list = g.ownedOnly ? medals.filter(m => p.medals.includes(m.id)) : medals
  const item = list[pick]
  s.text(g.ownedOnly ? '我的珍藏' : '第 ' + (page + 1) + ' 章  ·  ' + item.chapter, 20, 86, 17, gold, 'left', true)
  s.button(265, 67, 106, 34, g.ownedOnly ? '全部勋章' : '只看已获', () => g.book(!g.ownedOnly), false, 14)
  const dy = 90 + Math.floor((s.h - 680) / 6)
  list.slice(page * 10, page * 10 + 10).forEach((m, j) => {
    const x = 19 + j % 5 * 71, y = 121 + Math.floor(j / 5) * dy
    const own = p.medals.includes(m.id)
    if (m === item) s.panel(x, y, 66, dy - 6, gold, '#453957')
    s.c.globalAlpha = own ? 1 : 0.48
    s.sprite('medals', m.id - 1, x + 33, y + dy / 2 - 13, 54)
    s.c.globalAlpha = 1
    s.text(m.name, x + 33, y + dy - 20, 12, own ? gold : muted, 'center', false, 61)
    s.hit(x, y, 66, dy, () => { g.pick = page * 10 + j; g.draw() })
  })
  const y = 126 + 2 * dy
  pages(s, y, page, Math.ceil(list.length / 10), n => { g.page = n; g.pick = n * 10; g.draw() })
  const top = y + 57
  s.panel(18, top, 354, s.h - top - 21, '#816383', s.gradient(top, 230, '#38325c', '#212442'))
  s.sprite('medals', item.id - 1, 76, top + 59, 84)
  s.text(item.name, 134, top + 38, 21, gold, 'left', true)
  const own = p.medals.includes(item.id)
  s.text(own ? '已点亮' : item.auto ? '待点亮 · 作答自动核对' : '待点亮 · 由老师核对', 134, top + 73, 14, own ? mint : muted, 'left')
  const bottom = s.lines(item.goals[0], 39, top + 121, 315, 15, cream, 'left')
  s.lines(item.words, 39, bottom + 17, 315, 14, '#d0bde0', 'left')
}

function shop(g) {
  const { s, p, tab, pick, page, form } = g
  s.header(tab < 3 ? '装扮阁' : '武器库', () => g.go('home'), p.balance + ' 分')
  const names = tab < 3 ? data.names[tab] : tab === 3 ? data.roles : data.weapons
  const active = tab < 3 ? equipped(p, tab).skin : tab === 3 ? p.role : p.weapon
  const get = id => p.items.find(i => i.slot === tab && i.skin === id)
  function sprite(id, x, y, size, stage) {
    if (tab === 4) s.sprite('weapons', tier(p.effort) * data.weapons.length + id, x, y, size)
    else if (tab === 3) s.sprite('roles', id, x, y, size * 1.16)
    else if (id === 0) s.text('原', x, y, Math.floor(size * .56), muted, 'center', true)
    else if (tab === 1 && size > 60) s.sprite('dresses', id - 1, x, y, size * 1.15)
    else s.sprite('styles', tab * 24 + id + (tab === 2 ? (stage - 1) * 16 : 0), x, y, size)
  }
  tabs.forEach((name, i) => {
    const x = 18 + i * 72
    s.panel(x, 68, 65, 37, i === tab ? gold : '#515581', i === tab ? '#5b3a42' : '#292c54')
    s.text(name, x + 32, 87, 15, i === tab ? gold : muted, 'center', true)
    s.hit(x, 62, 65, 49, () => g.shop(i))
  })
  const dy = 85 + Math.floor((s.h - 680) / 5)
  names.slice(page * 12, page * 12 + 12).forEach((name, i) => {
    const x = 18 + i % 4 * 90, y = 122 + Math.floor(i / 4) * dy, id = page * 12 + i
    const owned = get(id)
    s.panel(x, y, 83, dy - 7, id === pick ? gold : '#50537e', id === pick ? '#534063' : '#282948')
    sprite(id, x + 41, y + dy / 2 - 13, 46, owned ? owned.form : 1)
    s.text(name, x + 41, y + dy - 22, 13, cream, 'center', false, 76)
    if (id === active || owned) s.text(id === active ? '◆' : '✓', x + 72, y + 12, 11, id === active ? gold : mint)
    s.hit(x, y, 83, dy - 5, () => { g.pick = id; g.form = owned ? owned.form : 1; g.draw() })
  })
  const y = 129 + 3 * dy
  if (names.length > 12) pages(s, y, page, Math.ceil(names.length / 12), n => g.shop(tab, 12 * n))
  else s.text('◆  正在使用      ✓  已拥有', 195, y + 20, 14, muted)
  const top = y + 55
  const pet = tab === 2 && pick !== 0
  const name = pet ? data.forms[pick][form - 1] : names[pick]
  const cost = tab < 3 ? quote(p, tab, pick, form) : 0
  const current = active === pick && (!pet || form === equipped(p, 2).form)
  sprite(pick, 76, top + 43, 79, form)
  s.text(name, 136, top + 24, 19, gold, 'left', true)
  const tip = tab === 3 ? '切换主将，保留武器' : tab === 4 ? '所有武器共享成长' :
    cost === null ? '请按顺序进化' : cost ? '兑换需要 ' + cost + ' 分' : current ? '当前使用中' : '可免费换装'
  s.text(tip, 136, top + 57, 14, cost > p.balance ? coral : muted, 'left')
  if (pet) {
    const level = get(pick) ? get(pick).level : 0
    ;['初遇', '觉醒', '神话'].forEach((label, i) => {
      const x = 18 + 121 * i
      s.panel(x, top + 91, 111, 35, i + 1 === form ? gold : '#515581')
      s.text(label + (level >= i + 1 ? ' ✓' : ''), x + 55, top + 109, 14, i + 1 === form ? gold : muted)
      s.hit(x, top + 91, 111, 35, () => { g.form = i + 1; g.draw() })
    })
  }
  const can = !current && cost !== null && cost <= p.balance
  const title = current ? '已装备' : cost === null ? '请先解锁前一阶' : cost > p.balance ? '还差 ' + (cost - p.balance) + ' 分' :
    cost ? '花 ' + cost + ' 分兑换并装备' : '确认装备'
  s.button(18, s.h - 72, 354, 49, title, can ? () => g.equip(cost, name) : null, can)
}

function link(g) {
  const { s, p } = g
  s.header('课堂档案', () => g.go('home'))
  const online = g.online
  s.landscape('sunset', 62, 115)
  s.panel(18, 194, 354, 175)
  s.text(online ? p.name : '和课堂一起成长', 195, 229, 21, gold, 'center', true, 300)
  const text = online ? '已连接课堂。答题、兑换和换装会保存到你的课堂档案。更换微信前，请老师在课堂版解除绑定。' :
    '绑定后，两端共用个人成长、勋章、武器和装扮。只使用微信登录标识和课堂档案，不读取微信昵称、头像或手机号。'
  s.lines(text, 38, 268, 315, 15, cream, 'left', 9)
  if (online) {
    s.button(18, 400, 354, 50, '刷新课堂档案', () => g.sync(), true)
    s.button(18, 471, 354, 50, '切换到本机试玩', () => g.guest())
    s.lines('切换不会解除绑定。重新连接即可继续课堂练习。', 195, 572, 320, 14, muted)
  } else if (!g.account.configured) {
    s.text('当前是本机试玩版', 195, 422, 18, gold, 'center', true)
    s.lines('课堂服务尚未配置。正式版可在这里输入老师提供的绑定码，试玩记录只保存在这台设备上。', 195, 472, 308, 15, muted)
    s.button(18, s.h - 86, 354, 51, '继续试玩', () => g.go('home'), true)
  } else {
    s.lines('在老师的“换选手”页面领取 12 位绑定码，10 分钟内有效。试玩记录单独保存。', 195, 402, 330, 14, muted)
    s.button(18, 466, 354, 46, g.code || '点此输入绑定码', () => g.keyboard(), false, 16)
    s.button(18, 529, 354, 50, '同意并绑定课堂', () => g.login(true), true)
    s.button(18, 596, 354, 46, '已经绑定，微信登录', () => g.login(false))
  }
}
module.exports = { growth, book, shop, link }
