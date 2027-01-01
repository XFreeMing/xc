const { api } = require('./config')
const { create, local } = require('./practice')

const GUEST = 'army.guest.v1'
const LINK = 'army.classroom.v1'

function request(platform, op, body, token) {
  return new Promise((resolve, reject) => {
    platform.request({
      url: api + '/' + op, method: 'POST', data: body, timeout: 10000,
      header: { 'Content-Type': 'application/json', Authorization: token ? 'Bearer ' + token : '' },
      success(res) {
        if (res.statusCode === 200 && res.data && res.data.profile) return resolve(res.data)
        const error = new Error((res.data && res.data.error) || '课堂服务暂时不可用')
        error.status = res.statusCode
        reject(error)
      },
      fail() { reject(new Error('未能连接课堂，请检查网络后重试')) }
    })
  })
}

class Account {
  constructor(platform) {
    this.wx = platform
    this.token = ''
    this.configured = /^https:\/\/[^/]+\/.+/.test(api)
    this.restore = false
    this.readGuest()
    try { this.restore = this.configured && !!platform.getStorageSync(LINK) } catch (_) {}
  }
  readGuest() {
    try {
      const saved = this.wx.getStorageSync(GUEST)
      this.profile = saved && Array.isArray(saved.history) ? saved : create()
    } catch (_) { this.profile = create() }
  }
  login(binding) {
    if (this.pending) return this.pending
    if (!this.configured) return Promise.reject(new Error('暂未配置课堂服务'))
    this.pending = new Promise((resolve, reject) => {
      this.wx.login({
        timeout: 8000,
        success: res => res.code ? resolve(res.code) : reject(new Error('微信登录未成功')),
        fail: () => reject(new Error('微信登录未成功，请重试'))
      })
    }).then(code => request(this.wx, 'login', { code, binding })).then(res => {
      if (!res.token) throw new Error('未取得课堂登录凭证')
      this.token = res.token
      this.profile = res.profile
      try { this.wx.setStorageSync(LINK, true) } catch (_) {}
    })
    const end = () => { this.pending = null }
    this.pending.then(end, end)
    return this.pending
  }
  guest() {
    this.token = ''
    this.readGuest()
    try { this.wx.removeStorageSync(LINK) } catch (_) {}
  }
  perform(op, body) {
    if (this.token) {
      return request(this.wx, op, body, this.token).then(res => {
        this.profile = res.profile
      })
    }
    return Promise.resolve().then(() => {
      const next = local(this.profile, op, body)
      try { this.wx.setStorageSync(GUEST, next) }
      catch (_) { throw new Error('本机存档失败，请检查存储空间') }
      this.profile = next
    })
  }
}
module.exports = Account
