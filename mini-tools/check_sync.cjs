// Invoked by check_sync.py against a one-off loopback server, never bundled.
const assert = require('node:assert/strict')
const [port, binding] = process.argv.slice(2)
require('../wechat/config').api = 'https://example.invalid/v1'
const Account = require('../wechat/account')
const { bank } = require('../wechat/data')
const local = new Map()
const wx = {
  login(opts) { opts.success({ code: 'student' }) },
  async request(opts) {
    const path = new URL(opts.url).pathname
    const res = await fetch('http://127.0.0.1:' + port + path, {
      method: opts.method, headers: opts.header, body: JSON.stringify(opts.data)
    })
    opts.success({ statusCode: res.status, data: await res.json() })
  },
  getStorageSync: k => local.get(k),
  setStorageSync: (k, v) => local.set(k, v)
}

async function run() {
  const account = new Account(wx)
  await account.login(binding)
  assert.equal(account.profile.name, '小满')
  assert.equal(account.profile.items[0].skin, 1)
  assert.equal(account.profile.balance, 10)
  await account.perform('begin', { mode: 'mixed' })
  const { deck, id } = account.profile.round
  for (const [index, card] of deck.entries()) {
    const q = bank[card.qid]
    const choice = card.options.indexOf(q.labels[q.answer])
    await account.perform('answer', { round: id, index, choice })
  }
  assert.equal(account.profile.effort, 24)
  assert.equal(account.profile.balance, 165)
  for (const form of [1, 2, 3]) {
    await account.perform('dress', { slot: 2, skin: 1, form, pay: true })
  }
  const other = new Account(wx)
  assert.ok(other.restore)
  await other.login('')
  assert.equal(other.profile.balance, 65)
  assert.deepEqual(other.profile, account.profile)
  await assert.rejects(account.perform('profile', {}), err => err.status === 401)
}
run().catch(err => { console.error(err); process.exitCode = 1 })
