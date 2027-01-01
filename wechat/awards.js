// Guest progress only. The classroom derives these awards again from its own ledger.
// Keep the priority order aligned with practice/medals.py (one medal per answer).
function group(map, key) {
  if (!map.has(key)) map.set(key, new Set())
  return map.get(key)
}
function another(set, value) {
  return set.size > (set.has(value) ? 1 : 0)
}
function alternating(recent, word, q) {
  for (let i = 0; i < recent.length - 2; i++) {
    const [a, x] = recent[i]
    if (a === word) continue
    for (let j = i + 1; j < recent.length - 1; j++) {
      const [b, y] = recent[j]
      if (b !== word || y === q) continue
      for (let k = j + 1; k < recent.length; k++) {
        const [c, z] = recent[k]
        if (c === a && z !== x) return true
      }
    }
  }
  return false
}

module.exports = function automatic(attempts, bank) {
  const earned = new Set(), games = new Map(), gameWords = new Map()
  const gameCorrect = new Map(), gameRepeated = new Map(), tried = new Map()
  const firstGame = new Map(), firstRight = new Map(), rightWords = new Set()
  const meanings = new Map(), rightMeanings = new Map(), rightTexts = new Map(), wrongTexts = new Map()
  const errors = new Map(), pending = new Map(), lastSeen = new Map(), corrected = new Set(), recent = []

  attempts.forEach(([q, ok, game], i) => {
    const item = bank[q], word = item.target
    const newGame = !games.has(game)
    if (newGame) games.set(game, games.size)
    const order = games.get(game), latest = order === games.size - 1
    const missed = group(pending, word), fixed = ok && missed.has(q)
    const words = group(gameWords, order), seen = group(tried, word)
    const candidates = []
    if (!i) candidates.push(1)
    if (fixed) {
      if (errors.get(q) >= 2) candidates.push(24)
      if (missed.size >= 2) candidates.push(23)
      if (i - lastSeen.get(q) > 2) candidates.push(26)
      candidates.push(21)
    }
    if (ok && corrected.has(q)) candidates.push(28)
    if (firstRight.has(q)) {
      const repeated = group(gameRepeated, game)
      repeated.add(q)
      if (ok && order - firstRight.get(q) >= 2) candidates.push(64)
      if (ok && i - lastSeen.get(q) > 6 && !fixed) candidates.push(69)
      if (repeated.size >= 2) candidates.push(67)
    }
    if (ok && latest && order >= 2 && gameWords.get(order - 2).has(word) &&
        !gameWords.get(order - 1).has(word) && !words.has(word)) candidates.push(63)
    if (i) {
      const [prev, right] = attempts[i - 1]
      if (newGame && !right) candidates.push(17)
      if (!right && q !== prev) {
        if (ok) candidates.push(14)
        candidates.push(11)
      }
      if (latest && ok && another(group(gameCorrect, (order - 1) + word), q)) candidates.push(55)
      if (bank[prev].target !== word && another(seen, q)) candidates.push(62)
    }
    if (!earned.has(68) && alternating(recent, word, q)) candidates.push(68)
    if (!item.corrected && item.instruction.includes('用法')) {
      const meaning = item.labels[item.answer], key = word + meaning
      const text = item.text.replace(/[^a-zA-Z0-9\u3400-\u9fff\ud800-\udfff]/g, '')
      if (ok) {
        if (another(group(wrongTexts, key), text)) candidates.push(38)
        if (another(group(rightTexts, key), text)) candidates.push(31)
        if (another(group(rightMeanings, word), meaning)) candidates.push(58)
        group(rightTexts, key).add(text)
        group(rightMeanings, word).add(meaning)
      } else group(wrongTexts, key).add(text)
      if (another(group(meanings, word), meaning)) candidates.push(32)
      group(meanings, word).add(meaning)
    }
    if (ok && seen.size && !rightWords.has(word)) candidates.push(53)
    if (!firstGame.has(q)) firstGame.set(q, game)
    if (firstGame.get(q) !== game) candidates.push(61)
    if (i && !seen.size) candidates.push(2)
    if (another(words, word)) candidates.push(5)
    const medal = candidates.find(id => !earned.has(id))
    if (medal) earned.add(medal)

    recent.push([word, q])
    if (recent.length > 7) recent.shift()
    words.add(word)
    seen.add(q)
    lastSeen.set(q, i)
    if (fixed) corrected.add(q)
    else corrected.delete(q)
    if (ok) {
      missed.delete(q)
      group(gameCorrect, order + word).add(q)
      if (!firstRight.has(q)) firstRight.set(q, order)
      rightWords.add(word)
    } else {
      missed.add(q)
      errors.set(q, (errors.get(q) || 0) + 1)
    }
  })
  return Array.from(earned).sort((a, b) => a - b)
}
