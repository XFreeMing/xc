import { readFileSync, writeFileSync, mkdirSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { resolve, dirname } from 'node:path'
import { badges, chapters, stages, steps } from './catalog.mjs'
import { emblem } from './art/frame.mjs'
import { printBook } from './print.mjs'
import { poster } from './poster.mjs'
import { boards } from './ranking.mjs'
const here = dirname(fileURLToPath(import.meta.url))
const dest = resolve(process.argv[2] || here + '/../dist/成长勋章')
const folder = dest+'/图案'
mkdirSync(folder,{recursive:true})
const read = file=>readFileSync(resolve(here,file),'utf8')
const csv=[['编号','章节','勋章','图案','纪念等级','核对方式',...steps,'颁章词','文件']]
for(const b of badges){
  const svg=emblem(b)
  const num=String(b.id).padStart(3,'0')
  const filename=num+'-'+b.name+'.svg'
  writeFileSync(folder+'/'+filename,svg)
  b.src='data:image/svg+xml;base64,'+Buffer.from(svg).toString('base64')
  csv.push([num,chapters[b.section].title,b.name,b.icon,stages[b.rarity-1],b.source==='A'?'个人作答':'课堂见证',...b.goals,b.words,filename])
}
writeFileSync(dest+'/百枚成长勋章.csv','\ufeff'+csv.map(row=>row.map(x=>'"'+x.replaceAll('"','""')+'"').join(',')).join('\r\n'))
const template=read('album.html')
const source = 'const {badges,chapters,stages,steps}='+JSON.stringify({badges,chapters,stages,steps})+';\n'+
  ['progress.mjs','ranking.mjs','album.js','leaderboard.js'].map(f=>read(f).replace(/^export /gm,'')).join('\n')
const album=template.replace('/* style */',()=>read('album.css')+'\n'+read('leaderboard.css'))
  .replace('<!-- booklet -->',()=>printBook(badges,chapters,stages,steps,boards))
  .replace('/* source */',()=>source)
writeFileSync(dest+'/一字成军-百枚成长勋章.html',album)
writeFileSync(dest+'/百章全图.html',poster(badges,chapters,stages))
console.log(dest)
