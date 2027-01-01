// Rebuild from the classroom album without duplicating its artwork or copy.
import { createRequire } from 'node:module'
import { mkdir, writeFile } from 'node:fs/promises'
import { badges, chapters } from '../desktop/achievements/catalog.mjs'
import { emblem } from '../desktop/achievements/art/frame.mjs'

const sharp = createRequire(import.meta.url)('sharp')
const out = new URL('../wechat/', import.meta.url)
await mkdir(out, { recursive: true })
const cell = 80
// Comparing groups needs a teacher to agree on comparable sets ahead of time.
const paired = new Set([51, 52, 54, 56, 57, 59, 60])
const data = badges.map(({ id, name, section, rarity, source, goals, words }, i) => {
  if (id !== i + 1 || section !== Math.floor(i / 10)) throw Error('勋章编号和章节不匹配')
  return { id, name, chapter: chapters[section].title, rarity, source, goals, words,
    auto: source === 'A' && !paired.has(id) }
})
await writeFile(new URL('medals.js', out), 'module.exports = ' + JSON.stringify(data) + '\n')
const layers = await Promise.all(badges.map(async (badge, i) => ({
  input: await sharp(Buffer.from(emblem(badge)))
    .resize(cell, cell, { fit: 'contain', background: '#0000' }).png().toBuffer(),
  top: Math.floor(i / 10) * cell, left: (i % 10) * cell
})))
const atlas = await sharp({ create: {
  width: cell * 10, height: cell * Math.ceil(data.length / 10), channels: 4, background: '#0000'
} }).composite(layers).png({ palette: true, colours: 256, dither: 0, compressionLevel: 9 }).toBuffer()
await writeFile(new URL('medals.png', out), atlas)
console.log(`${data.length} 枚勋章，${data.filter(b => b.auto).length} 枚自动核对，图集 ${atlas.length} 字节`)
