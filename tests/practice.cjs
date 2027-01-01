const { test } = require('node:test')
const assert = require('node:assert/strict')
const data = require('../wechat/data')
const { create, local, deal, tier } = require('../wechat/practice')
const Account = require('../wechat/account')

function submit(p, right = true) {
  const index = p.round.answers.length
  const c = p.round.deck[index]
  const q = data.bank[c.qid]
  const key = c.options.indexOf(q.labels[q.answer])
  assert.ok(key >= 0)
  return local(p, 'answer', { choice: (key + Number(!right)) % 4, index, round: p.round.id })
}

test('every classroom question is playable and points to the highlighted character', () => {
  const cards = data.bank.map((q, i) => deal('review', null, [i])[0])
  assert.equal(new Set(data.pool).size, 540)
  cards.forEach((c, i) => {
    const q = data.bank[i]
    assert.equal(Array.from(q.text)[q.position], q.target)
    assert.equal(new Set(c.options).size, 4)
    assert.ok(c.options.includes(q.labels[q.answer]))
  })
  for (const w of data.words) {
    const deck = deal('word', w)
    assert.equal(new Set(deck.map(c => c.qid)).size, 10)
    assert.ok(deck.every(c => data.bank[c.qid].target === w))
  }
})

test('growth follows the student through a new round, new equipment, and a review', () => {
  let p = create()
  for (let i = 0; i < 3; i++) {
    p = local(p, 'begin', { mode: 'mixed' })
    for (let j = 0; j < 10; j++) p = submit(p)
  }
  assert.equal(p.points, 465)
  assert.equal(tier(p.effort), 4)
  p = local(p, 'loadout', { weapon: 182 })
  p = local(p, 'begin', { mode: 'word', word: '之' })
  p = submit(p, false)
  for (let j = 0; j < 5; j++) p = submit(p)
  assert.equal(p.first, 182)
  assert.equal(tier(p.effort), 5)
  assert.equal(p.mistakes.length, 1)
  p = local(p, 'begin', { mode: 'review' })
  p = submit(p)
  assert.equal(p.round.answers[0].bonus, 0)
  assert.equal(p.mistakes.length, 0)
  assert.equal(p.stats[2], 1)
  assert.ok(p.medals.includes(1))
  const before = p.points
  const dress = form => ({ slot: 2, skin: 9, form, pay: true })
  assert.throws(() => local(p, 'dress', dress(2)))
  for (const form of [1, 2, 3, 1, 3]) p = local(p, 'dress', dress(form))
  assert.equal(p.balance, before - 150)
  assert.equal(p.items[0].level, 3)
  assert.equal(p.items[0].form, 3)
})

test('guest storage stays separate from an authenticated profile and failed login', async () => {
  const localStorage = new Map()
  let logins = 0, requests = 0
  const platform = {
    getStorageSync: k => localStorage.get(k), setStorageSync: (k,v) => localStorage.set(k,v),
    removeStorageSync: k => localStorage.delete(k),
    login: opt => { logins++; opt.success({ code: 'one-use' }) },
    request(opt) {
      requests++
      if (requests === 1) return opt.fail()
      if (requests === 2) {
        assert.deepEqual(opt.data, { code: 'one-use', binding: 'BIND' })
        return opt.success({ statusCode: 200, data: { token: 'session', profile: { name: '小满' } } })
      }
      assert.equal(opt.header.Authorization, 'Bearer session')
      return opt.success({ statusCode: 401, data: { error: '过期' } })
    }
  }
  const account = new Account(platform)
  account.configured = true
  await account.perform('begin', { mode: 'mixed' })
  const guest = account.profile
  await assert.rejects(account.login('BIND'), /未能连接/)
  assert.deepEqual(account.profile, guest)
  await Promise.all([account.login('BIND'), account.login('BIND')])
  assert.equal(logins, 2)
  assert.deepEqual(account.profile, { name: '小满' })
  await assert.rejects(account.perform('profile', {}), e => e.status === 401)
  account.guest()
  assert.deepEqual(account.profile, guest)
  assert.ok(!JSON.stringify([...localStorage]).includes('session'))
})
