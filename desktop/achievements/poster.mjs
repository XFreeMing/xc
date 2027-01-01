// 海报使用固定画幅，浏览器截图或整页打印时保留十列。
function landscape() {
  const stars = Array.from({length:64},(_,i)=>{
    const x = 70 + (i * 239.4 % 1470), y = 42 + (i * 39.7 % 138)
    if(x>325 && x<1275 && y>65) return ''
    return `<circle cx="${x}" cy="${y}" r="${i%4===0?1.8:1.1}" fill="#ffe0a8" opacity="${.24+i%6*.08}"/>`
  }).join('')
  const ridge = (d,fill,opacity) => `<path d="${d}" fill="${fill}" stroke="#dbbb7d" stroke-opacity="${opacity}" stroke-width="1.3"/>`
  const roof = (x,y,k) => `<g transform="translate(${x} ${y}) scale(${k})">
    <path fill="#142c43" d="M-29 0H29L28 21H-28Z"/>
    <path stroke="#edc58b" stroke-width="4" d="M-19 2v17M-11 2v17M-3 2v17M5 2v17M13 2v17M21 2v17"/>
    <path stroke="#bda37c" stroke-width="1.3" fill="#0c2137" d="M0-25Q19-5 47-10Q45-4 33 1Q0 5-33 1Q-45-4-47-10Q-19-5 0-25Z"/>
    <path d="M-27-7Q-12-9 0-24Q12-9 27-7" stroke="#62839a" stroke-width="2" fill="none"/>
  </g>`
  const clouds = `<g fill="none" stroke="#e7c68f" stroke-width="1.5" opacity=".54" stroke-linecap="round">
    <path d="M0 13H86Q101 13 95 4Q84-10 65 6H21M-28 21H152M130 14H179M189 14H201M78 31H132"/>
  </g>`
  const gulls = `<path d="M0 3Q10 0 16 7Q18 0 31-1M40-14Q47-16 51-11Q54-17 63-17M62 8Q70 6 74 12Q77 6 86 6" fill="none" stroke="#f4d494" stroke-width="2.3" stroke-linecap="round"/>`
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 250" aria-hidden="true" class="landscape">
    <defs>
      <radialGradient id="aura"><stop stop-color="#ffc071" stop-opacity=".44"/><stop offset="1" stop-color="#ffc071" stop-opacity="0"/></radialGradient>
      <linearGradient id="moon" x2="0" y2="1"><stop stop-color="#fff5c8"/><stop offset="1" stop-color="#ed9354"/></linearGradient>
    </defs>
    ${stars}
    <circle cx="202" cy="130" r="147" fill="url(#aura)"/>
    <circle cx="202" cy="130" r="55" stroke="#e9c894" stroke-opacity=".5" fill="none"/>
    <circle cx="202" cy="130" r="48" fill="url(#moon)"/>
    <g transform="translate(123 97)">${clouds}</g>
    <g transform="translate(282 93) rotate(-10)">${gulls}</g>
    <g transform="translate(1220 61) rotate(15) scale(.7)">${gulls}</g>
    <g transform="translate(1360 110) scale(.84)">${clouds}</g>
    ${ridge('M-5 111L61 127L103 122L133 145L184 157L215 143L252 150L302 137L330 150L367 146L448 206L532 225L740 253H-5Z','#264664',.35)}
    ${ridge('M1605 85L1516 115L1463 142L1408 148L1340 177L1303 168L1265 182L1204 171L1148 195L1129 192L1048 222L895 253H1605Z','#264664',.35)}
    ${ridge('M-5 132L57 147L98 157L115 148L128 151L185 175L206 182L280 160L311 172L340 188L361 186L425 213L517 232L677 253H-5Z','#1b374f',.47)}
    ${ridge('M1605 119L1511 147L1470 141L1432 159L1390 170L1316 164L1277 197L1208 185L1161 210L1116 217L1031 233L880 253H1605Z','#193850',.4)}
    <g transform="translate(1343 0)">
      <path d="M0 51V93" stroke="#d8b477" stroke-width="2"/><circle cy="59" r="3" fill="#ffe0a8"/>
      ${roof(0,93,.71)}${roof(0,113,.84)}${roof(0,135,1)}${roof(0,160,1.16)}
    </g>
    ${ridge('M-5 155L68 162L110 183L151 182L236 202L264 198L288 204L308 201L392 222L535 246L633 253H-5Z','#0e263c',.62)}
    ${ridge('M1605 145L1521 172L1487 176L1425 201L1390 193L1368 177L1324 173L1264 197L1196 213L1162 225L1090 231L934 253H1605Z','#0e263c',.62)}
    <g transform="translate(101 188) scale(.74)">${clouds}</g>
    <g transform="translate(1303 193) scale(.78)">${clouds}</g>
    <path d="M80 224Q250 212 440 240M1520 223Q1300 213 1160 240" stroke="#7aa2b5" opacity=".25" fill="none"/>
  </svg>`
}

function frameLegend(stages) {
  const frames = [
    'M16 2a14 14 0 1 0 0 28a14 14 0 1 0 0-28',
    'M10 2H22L30 10V22L22 30H10L2 22V10Z',
    'M16 1Q23 5 29 5V16Q29 24 16 31Q3 24 3 16V5Q9 5 16 1Z',
    'M16 1Q20 1 22 4Q29 3 29 10Q34 16 29 22Q29 29 22 28Q16 34 10 28Q3 29 3 22Q-2 16 3 10Q3 3 10 4Q12 1 16 1Z',
    'M16 1L21 5L27 5L28 11L32 16L28 21L27 27L21 28L16 32L11 28L5 27L4 21L0 16L4 11L5 5L11 5Z'
  ]
  return stages.map((stage,i)=>`<span><svg viewBox="-2 -2 36 36" width="34" height="34" aria-hidden="true">
    <path d="${frames[i]}" stroke-width="2.5" stroke="${i?'#e6bd7a':'#bbdceb'}" fill="none" stroke-linejoin="round"/>
    <path d="M16 8L18 14L24 16L18 18L16 24L14 18L8 16L14 14Z" fill="${i?'#e6bd7a':'#bbdceb'}"/></svg>${stage}</span>`).join('')
}

export function poster(badges,chapters,stages) {
  const title = '一字成军 · 百枚成长勋章'
  const corner = `<svg viewBox="0 0 94 94" aria-hidden="true">
    <path d="M0 94V0H94M9 70V24H39V9H70M24 9V39H9V9H24M9 49H15V44M49 9V15H44" fill="none" stroke="#d8b479" stroke-width="1.7"/>
    <path fill="#f6d494" d="M36 28L38 34L44 36L38 38L36 44L34 38L28 36L34 34Z"/>
  </svg>`
  const rows = chapters.map((chapter,i)=>{
    const figures = badges.filter(b=>b.section===i).map(b=>{
      const size = Math.min(21,Math.floor(124/b.name.length))
      return `<figure><img src="${b.src}" width="111" height="117" alt="${b.icon}"><figcaption style="font-size:${size}px">${b.name}</figcaption></figure>`
    }).join('')
    return `<section style="--accent:${chapter.light}">
      <h2><small>第${'一二三四五六七八九十'[i]}章</small>${chapter.title}<i></i></h2>
      ${figures}
    </section>`
  }).join('')
  return `<!doctype html><html lang="zh-CN"><head><meta charset="utf-8"><title>${title}</title>
  <style>
    @page{margin:0;size:1600px 2040px}
    *{box-sizing:border-box;margin:0;padding:0}
    body{width:1600px;height:2040px;background:#091927;color:#faf3de;print-color-adjust:exact;-webkit-print-color-adjust:exact;
      font:500 21px/1.4 "PingFang SC","Microsoft YaHei","Noto Sans CJK SC",sans-serif}
    main{width:1600px;height:2040px;overflow:hidden;position:relative;isolation:isolate;
      background:radial-gradient(ellipse 70% 22% at 51% 0,#22405a,#0f233800),
      linear-gradient(120deg,#11283d 5%,#091926 48%,#11243a)}
    main::before,main::after{content:"";position:absolute;inset:21px;border:1px solid #bb9858;pointer-events:none}
    main::after{inset:30px;border-color:#b58d463f}
    aside svg{position:absolute;top:21px;left:21px;width:94px;height:94px;z-index:2}
    aside svg:nth-child(even){left:auto;right:21px;transform:scaleX(-1)}
    aside svg:nth-child(n+3){top:auto;bottom:21px;transform:scaleY(-1)}
    aside svg:last-child{transform:scale(-1)}
    header{height:250px;position:relative;text-align:center;padding-top:46px;overflow:hidden}
    .landscape{position:absolute;inset:0;z-index:-1;clip-path:inset(0 22px)}
    header strong,footer{display:flex;justify-content:center;align-items:center}
    header strong{font-size:18px;color:#eaca8d;letter-spacing:7px;gap:18px;font-weight:500}
    header strong:before,header strong:after,footer:before,footer:after{content:"";width:145px;height:9px;
      background:linear-gradient(90deg,transparent,#d7aa67) left center/100% 1px no-repeat,
      linear-gradient(45deg,#e4bd7d,#fff2c7) right center/9px 9px no-repeat;
      clip-path:polygon(0 0,calc(100% - 9px) 0,calc(100% - 9px) 50%,calc(100% - 4.5px) 0,100% 50%,calc(100% - 4.5px) 100%,calc(100% - 9px) 50%,calc(100% - 9px) 100%,0 100%)}
    header strong:after,footer:after{transform:scaleX(-1)}
    h1,h2{font-family:"Songti SC","STSong","SimSun",serif;font-weight:900}
    h1{font-size:73px;line-height:1.42;letter-spacing:5px;color:#ffedbb;text-shadow:0 3px 0 #775333,0 8px 21px #0007;margin-top:3px}
    header p{margin-top:5px;font-size:22px;letter-spacing:2.5px;color:#d2e1eb}
    article{margin:0 55px;border-top:1px solid #b49260;border-bottom:1px solid #b49260}
    section{height:166px;display:grid;grid-template-columns:154px repeat(10,1fr);align-items:center;padding:0 7px;
      background:linear-gradient(90deg,color-mix(in srgb,var(--accent) 8%,transparent),transparent 22%)}
    section:nth-child(odd){background-color:#abcffa06}
    section+section{border-top:1px solid #b2cde022}
    h2{text-align:center;font-size:28px;letter-spacing:1px;line-height:1.45;color:var(--accent);
      margin-right:5px;position:relative}
    h2:after{content:"";position:absolute;right:0;top:-15px;bottom:-15px;width:1px;
      background:linear-gradient(transparent,var(--accent),transparent);opacity:.54}
    small{display:block;letter-spacing:4px;font-size:16px;font-weight:500;color:#d4e1ec;margin-bottom:5px}
    i{display:block;width:9px;height:9px;transform:rotate(45deg);background:currentColor;margin:14px auto 0}
    figure{display:flex;align-items:center;flex-direction:column;justify-content:center;gap:2px}
    img{display:block;filter:drop-shadow(0 5px 4px #0004)}
    figcaption{line-height:1.5;text-align:center;letter-spacing:.5px;white-space:nowrap}
    footer{height:106px;color:#eed5aa;letter-spacing:3px;gap:49px}
    footer span{display:flex;align-items:center;gap:11px}
  </style></head>
  <body><main>
    <aside>${corner.repeat(4)}</aside>
    <header>${landscape()}<strong>高三语文　文言虚词</strong><h1>${title}</h1>
      <p>有的进步只有你自己知道，也值得为它留一枚勋章。</p></header>
    <article>${rows}</article><footer>${frameLegend(stages)}</footer>
  </main></body></html>`
}
