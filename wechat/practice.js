// A guest has a separate, local save. Its scores are never sent to the classroom.
const data = require('./data')
const automatic = require('./awards')

function create() {
  return {
    name: '本机试玩', total: 0, correct: 0, points: 0, balance: 0, effort: 0, role: 0, weapon: 0,
    first: null, milestone: null, weapons: {}, stats: [0, 0, 0, 0, 0, 0], items: [],
    mistakes: [], medals: [], round: null, history: [], serial: 0
  }
}

function tier(effort) {
  return data.required.filter(n => n <= effort).length - 1
}

function shuffle(list) {
  for (let i = list.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    const v = list[j]
    list[j] = list[i]
    list[i] = v
  }
  return list
}

function deal(mode, word, mistakes) {
  const group = w => shuffle(data.pool.filter(i => data.bank[i].target === w))
  let ids
  if (mode === 'review') ids = shuffle(mistakes.slice())
  else if (mode === 'word') ids = group(word)
  else ids = shuffle(data.words.slice()).map(w => group(w)[0])
  if (!ids.length) throw new Error('错题已经全部订正')
  return ids.slice(0, 10).map(qid => {
    const q = data.bank[qid]
    const key = q.labels[q.answer]
    const others = shuffle(Array.from(new Set(q.labels)).filter(s => s !== key))
    return { qid, options: shuffle([key].concat(others.slice(0, 3))) }
  })
}

function progress(p, qid, right) {
  const tried = new Set(), words = new Set(), fixed = new Set(), wrong = new Set()
  const recovered = new Set(), run = new Set()
  let best = 0, gain = 0, missed = null
  p.history.push([qid, right, p.serial])
  p.history.forEach(([q, ok], i) => {
    tried.add(q)
    words.add(data.bank[q].target)
    if (ok) {
      if (wrong.delete(q)) fixed.add(q)
      if (missed !== null && missed !== q) recovered.add(q)
      missed = null
      run.add(q)
      best = Math.max(best, run.size)
    } else {
      missed = q
      wrong.add(q)
      run.clear()
    }
    if (i >= 5) {
      const six = p.history.slice(i - 5, i + 1)
      if (new Set(six.map(a => a[0])).size === 6) {
        gain = Math.max(gain, six.reduce((sum, a, n) => sum + (n < 3 ? -1 : 1) * Number(a[1]), 0))
      }
    }
  })
  p.mistakes = Array.from(wrong)
  p.stats = [tried.size, words.size, fixed.size, recovered.size, best, gain]
  p.medals = automatic(p.history, data.bank)
  p.total++
  p.correct += Number(right)
  p.effort = p.total + p.correct
  p.weapons[p.weapon] = (p.weapons[p.weapon] || 0) + 1
  if (!p.milestone && p.effort >= data.required[data.required.length - 1]) {
    p.milestone = p.total
    p.first = p.weapon
  }
}

function answer(p, body) {
  const { id, deck, answers } = p.round
  const { index, choice } = body
  if (body.round !== id || index !== answers.length || !deck[index] ||
      !Number.isInteger(choice) || choice < 0 || choice > 3) throw new Error('题目已更新')
  const { qid, options } = deck[index]
  const q = data.bank[qid]
  const key = options.indexOf(q.labels[q.answer])
  const right = key === choice
  const delta = right ? 10 : -5
  const streak = right ? (index ? answers[index - 1].streak : 0) + 1 : 0
  let bonus = ({ 3: 5, 5: 10, 10: 20 })[streak] || 0
  const correct = answers.filter(a => a.delta > 0).length + Number(right)
  if (index + 1 === deck.length && deck.length >= 5 && correct * 10 >= deck.length * 9) bonus += 20
  answers.push({ choice, key, explain: q.explain, delta, bonus, streak })
  p.points += delta + bonus
  progress(p, qid, right)
}

function quote(p, slot, skin, form) {
  const owned = p.items.find(i => i.slot === slot && i.skin === skin)
  const level = owned ? owned.level : 0
  if (form > level + 1) return null
  return !owned ? data.prices[slot][skin] : form > level ? data.evolution[form] : 0
}

function dress(p, body) {
  const { slot, skin, form, pay } = body
  const cost = quote(p, slot, skin, form)
  if (cost === null) throw new Error('请依次解锁形态')
  if (cost && !pay) throw new Error('请先确认兑换')
  if (cost > p.balance) throw new Error('可用积分不足')
  p.items.forEach(i => { if (i.slot === slot) i.equipped = 0 })
  if (!skin) return
  let item = p.items.find(i => i.slot === slot && i.skin === skin)
  if (!item) {
    item = { slot, skin, paid: 0, level: 1 }
    p.items.push(item)
  }
  item.level = Math.max(item.level, form)
  item.form = form
  item.paid += cost
  item.equipped = 1
}

function local(profile, op, body) {
  const p = JSON.parse(JSON.stringify(profile))
  if (op === 'begin') {
    const deck = deal(body.mode, body.word, p.mistakes)
    p.round = { id: ++p.serial, mode: body.mode, word: body.word, deck, answers: [] }
  } else if (op === 'answer') answer(p, body)
  else if (op === 'dress') dress(p, body)
  else if (op === 'loadout') {
    if (body.role !== undefined) p.role = body.role
    if (body.weapon !== undefined) p.weapon = body.weapon
  }
  p.balance = Math.max(0, p.points - p.items.reduce((sum, i) => sum + i.paid, 0))
  return p
}

module.exports = { create, local, tier, quote, deal }
