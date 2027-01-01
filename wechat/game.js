const Account = require('./account')
const { Stage, cream, gold } = require('./canvas')
const battle = require('./battle')
const collection = require('./collection')

const routes = {
  home: battle.home, words: battle.words, quiz: battle.quiz, result: battle.result,
  growth: collection.growth, book: collection.book, shop: collection.shop, link: collection.link
}

class Game {
  constructor(platform) {
    this.wx = platform
    this.account = new Account(platform)
    this.scene = 'home'
    this.code = ''
    this.answerTime = 0
    this.s = new Stage(platform, () => this.draw())
    platform.onTouchEnd(event => {
      const touch = event.changedTouches[0]
      if (touch && !this.busy && !this.hidden) this.s.tap(touch.clientX, touch.clientY)
    })
    if (platform.onWindowResize) platform.onWindowResize(() => { this.s.resize(); this.draw() })
    if (platform.onKeyboardInput) platform.onKeyboardInput(e => {
      if (this.scene === 'link') { this.code = e.value.toUpperCase().replace(/[\s-]/g, '').slice(0, 12); this.draw() }
    })
    if (platform.onKeyboardConfirm) platform.onKeyboardConfirm(() => platform.hideKeyboard())
    platform.onHide(() => { this.hidden = true; this.code = '' })
    platform.onShow(() => {
      this.hidden = false
      if (this.online && this.scene === 'home' && !this.busy) this.sync(false)
      this.draw()
    })
    this.draw()
    if (this.account.restore) this.login(false)
  }
  get p() { return this.account.profile }
  get online() { return !!this.account.token }

  go(scene) {
    this.scene = scene
    this.dialog = null
    this.notice = null
    if (scene !== 'link') this.code = ''
    this.draw()
  }
  draw() {
    const s = this.s
    if (!s || this.hidden) return
    clearTimeout(this.timer)
    const now = Date.now()
    s.reset()
    routes[this.scene](this, now)
    if (this.dialog) {
      const { message, confirm, action } = this.dialog
      s.targets = []
      s.rect(0, 0, 390, s.h, 'rgba(9,10,30,.80)')
      const y = s.h / 2 - 105
      s.panel(24, y, 342, 210, '#b48b75', '#2a2950')
      s.lines(message, 195, y + 55, 288, 17, cream, 'center', 10)
      s.button(44, y + 135, 110, 49, '取消', () => { this.dialog = null; this.draw() })
      s.button(167, y + 135, 179, 49, confirm, () => { this.dialog = null; action() }, true)
    }
    if (this.notice && this.until < now) this.notice = null
    if (this.notice || this.busy) {
      const tip = this.busy ? '正在连接课堂…' : this.notice
      s.panel(15, s.h / 2 - 34, 360, 68, '#af875d', '#201d3b')
      s.text(tip, 195, s.h / 2, 15, gold, 'center', true, 330)
    }
    const active = !this.dialog && ['home', 'quiz', 'growth', 'result'].includes(this.scene)
    if (this.notice || active) {
      const delay = active ? (now - this.answerTime < 600 ? 33 : 85) : Math.max(50, this.until - now + 1)
      this.timer = setTimeout(() => this.draw(), delay)
    }
  }
  say(text) {
    this.notice = text
    this.until = Date.now() + 2150
    this.draw()
  }
  ask(message, confirm, action) {
    this.dialog = { message, confirm, action }
    this.draw()
  }
  run(task, done) {
    if (this.busy) return
    this.busy = true
    this.notice = null
    // Most answers finish before this delay. Avoid flashing a loading overlay.
    const spinner = setTimeout(() => this.draw(), 350)
    const finish = () => { clearTimeout(spinner); this.busy = false }
    return task().then(() => {
      finish()
      done()
    }, error => {
      finish()
      if (error.status === 401 && this.online) {
        this.account.guest()
        this.go('link')
      } else if (error.status === 409 && this.online) this.go('link')
      this.say(error.message || '暂时无法完成，请重试')
    })
  }
  resume() {
    const r = this.p.round
    this.index = r.answers.length
    this.viewing = false
    this.newMedal = 0
    this.go(this.index < r.deck.length ? 'quiz' : 'result')
  }
  begin(mode, word, restart = false) {
    const start = () => this.run(() => this.account.perform('begin', { mode, word }), () => this.resume())
    const r = this.p.round
    if (r && r.answers.length < r.deck.length) {
      if (!restart && r.mode === mode && (mode !== 'word' || r.word === word)) return this.resume()
      return this.ask('当前练习还没结束。另开一组会保留已答记录，放弃剩余题目。', '另开一组', start)
    }
    return start()
  }
  review() {
    if (!this.p.mistakes.length) return this.say('暂时没有错题，继续保持！')
    return this.begin('review')
  }
  answer(choice) {
    const round = this.p.round.id, index = this.index
    const before = this.p.medals
    return this.run(() => this.account.perform('answer', { round, index, choice }), () => {
      this.answerTime = Date.now()
      this.newMedal = this.p.medals.find(n => !before.includes(n))
      this.draw()
    })
  }
  book(ownedOnly = false) {
    if (ownedOnly && !this.p.medals.length) return this.say('完成第一题，点亮第一枚勋章')
    this.ownedOnly = ownedOnly
    this.pick = ownedOnly || !this.p.medals.length ? 0 : this.p.medals[0] - 1
    this.page = Math.floor(this.pick / 10)
    this.go('book')
  }
  shop(tab, id) {
    this.tab = tab
    const item = battle.equipped(this.p, tab)
    const active = tab < 3 ? item.skin : tab === 3 ? this.p.role : this.p.weapon
    this.pick = id === undefined ? active : id
    this.page = Math.floor(this.pick / 12)
    const selected = this.p.items.find(i => i.slot === tab && i.skin === this.pick)
    this.form = selected ? selected.form : 1
    this.go('shop')
  }
  equip(cost, name) {
    const { tab, pick, form } = this
    const body = tab < 3 ? { slot: tab, skin: pick, form, pay: cost > 0 } : tab === 3 ? { role: pick } : { weapon: pick }
    const apply = () => this.run(() => this.account.perform(tab < 3 ? 'dress' : 'loadout', body), () => {
      this.shop(tab)
      this.say('已装备 · ' + name)
    })
    if (cost) this.ask('确定花 ' + cost + ' 积分兑换「' + name + '」并装备吗？', '确认兑换', apply)
    else apply()
  }
  keyboard() {
    this.wx.showKeyboard({ defaultValue: this.code, maxLength: 20, multiple: false, confirmType: 'done',
      fail: () => this.say('键盘不可用，请在微信客户端重试') })
  }
  login(bind) {
    if (bind && !/^[A-HJ-NP-Z2-9]{12}$/.test(this.code)) return this.say('请输入老师提供的 12 位绑定码')
    return this.run(() => this.account.login(bind ? this.code : ''), () => { this.go('home'); this.say('已同步课堂档案') })
  }
  sync(show = true) {
    return this.run(() => this.account.perform('profile', {}), () => {
      if (show) this.say('课堂档案已刷新')
      else this.draw()
    })
  }
  guest() {
    this.account.guest()
    this.go('home')
  }
}
new Game(wx)
