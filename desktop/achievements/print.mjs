// Build the paper edition from the same artwork and conditions as the gallery.
export function printBook(badges, chapters, stages, steps, boards) {
  const two = n => String(n).padStart(2, '0')
  const three = n => String(n).padStart(3, '0')
  const chinese = '一二三四五六七八九十'
  const title = '一字成军 · 百枚成长勋章'
  const pages = 4 + 2 * chapters.length
  const escape = s => String(s).replaceAll('&', '&amp;').replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;').replaceAll('"', '&quot;')
  const medal = b => `<img src="${escape(b.src)}" alt="${escape(b.icon)}">`
  const leaf = (n, body, tone = '#99612b') => `
    <div class="paper" style="--tone:${tone}">
      ${body}
      <div class="folio">
        <span>${n === 1 ? '高三文言虚词课堂' : title}</span>
        <span class="line"></span><span class="number">${two(n)}　/　${pages}</span>
      </div>
    </div>`
  const picks = [1, 20, 24, 40, 48, 56, 70, 80, 86, 98]
  const index = chapters.map((ch, i) => `
    <div class="entry" style="--tone:${ch.dark}">
      ${medal(badges[picks[i]-1])}
      <div>
        <div class="entry-heading">
          <span class="number">${two(i+1)}</span><span class="entry-title">${ch.title}</span>
          <span class="range">${two(3+i*2)} 至 ${two(4+i*2)} 页</span>
        </div>
        <div class="motto">${escape(ch.motto).replace('，','，<br>')}</div>
      </div>
    </div>`).join('')
  const cover = leaf(1, `
    <div class="cover">
      <div>
        <div class="overline">高三文言虚词课堂　 /　 教师图册</div>
        <div class="cover-title">${title}</div>
        <div class="invitation">一处圈画，一次重试，一句说给同伴的提醒。<br>把学生走过的每一小步，留在他们自己的勋章册里。</div>
      </div>
      <div class="frontispiece">
        <svg viewBox="0 0 100 100" aria-hidden="true" fill="none" stroke="currentColor">
          <circle cx="50" cy="50" r="42" stroke-width=".5"/>
          <circle cx="50" cy="50" r="46" stroke-dasharray=".8 2.1" stroke-width="1.4"/>
          <ellipse cx="50" cy="50" rx="55" ry="22" transform="rotate(-37 50 50)" stroke-width=".7"/>
          <path d="M18 10Q18 18 25 18Q18 18 18 26Q18 18 11 18Q18 18 18 10M90 65Q90 71 96 71Q90 71 90 78Q90 71 84 71Q90 71 90 65" fill="currentColor"/>
        </svg>
        ${medal(badges[99])}
      </div>
    </div>
    <div class="index-top"><span>十章导读</span><span class="line"></span><span>选章与颁章　02 页　　成长排行榜　23 至 24 页</span></div>
    <div class="contents">${index}</div>`)

  const calibration = [
    ['不足 3 次，或达成 0 至 2 次', '先留下一个看得见的动作'],
    ['达成 3 至 4 次', '多说一句理由，或换个例子验证'],
    ['5 次全部达成', '把已有的方法带到更陌生的情境里']
  ].map(([count, cue], i) => `
      <div class="calibration"><span>${count}</span><span>${steps[i]}</span><span>${cue}</span></div>`).join('')
  const guide = leaf(2, `
    <div class="running"><span>使用指南</span><span class="line"></span><span>教师核对与颁发</span></div>
    <div class="guide-title">和学生约好，下一小步做什么</div>
    <div class="guide-blocks">
      <div>
        <div class="subhead"><span class="number">01</span> 先选值得鼓励的一件事</div>
        <div>从学生这次的尝试出发，在目录里找到对应章节。每枚勋章列出三个目标，完成约好的那一个就能获章。每章可与学生约定一个目标，约好之后不临时加码。</div>
        <div class="fineprint">${stages.join('、')}是勋章的纪念等级。每个等级都有三个可选目标，学生可以直接尝试自己喜欢的那一枚。</div>
      </div>
      <div>
        <div class="subhead"><span class="number">02</span> 为这个学生选合适的难度</div>
        <div>各章分开看。只看本人在本章最近最多 5 次有机会且实际尝试的目标。没抢到、缺课或没有合适的题目，都跳过这次记录。</div>
        <div class="ladder">
          <div class="calibration labels"><span>近期尝试与达成情况</span><span>建议目标</span><span>可以怎么做</span></div>
          ${calibration}
        </div>
        <div>同一个目标连续尝试两次都没完成，下次就从当前难度放宽一档。已经在「${steps[0]}」时，可以换枚勋章，找另一个方向。教师也可以按当时的情况手动调整。</div>
      </div>
      <div>
        <div class="subhead"><span class="number">03</span> 核对努力留下的证据</div>
        <div class="sources">
          <span>A　个人作答</span><div>只看本班本人实际提交且未撤销的答案。跨局只看本人参与的对局。新句按原文区分，选项换序仍算同一句。旧错看本人对该题最近一次实际作答。</div>
          <span>T　课堂见证</span><div>核对一份圈画、纸条或口头说明，也可以观察一次合作中的具体动作。学生可以私下表达，教师记下其中符合目标的细节。</div>
        </div>
      </div>
      <div>
        <div class="subhead"><span class="number">04</span> 颁章时，说清楚你看到了什么</div>
        <div>教师先用一句话记下具体表现，再核对目标，达成后颁章。一份新证据只记一次。一次符合多枚时，和学生选最有意义的一枚。每人每枚只收一次，各方向单独上榜。</div>
      </div>
      <div class="example">
        ${medal(badges[2])}
        <div><div class="example-title">课堂示例　·　${escape(badges[2].name)}</div>一位同学第一次尝试这一章，在原先留白的题上圈出了「而」后的关键词。<br>“上次这句空着。今天你找到了读懂后半句的线索，这一步值得记下来。”</div>
      </div>
    </div>`)

  const badge = b => `
    <div class="record">
      <div class="plate">${medal(b)}<span>${escape(b.icon)}</span></div>
      <div class="text">
        <div class="nameplate">
          <span class="number">${three(b.id)}</span><span class="name">${escape(b.name)}</span>
          <span class="grade">${stages[b.rarity-1]}</span>
          <span class="origin">${b.source}　${b.source === 'A' ? '个人作答' : '课堂见证'}</span>
        </div>
        <div class="goals">${b.goals.map((goal,i)=>`<span>${steps[i]}</span><div>${escape(goal)}</div>`).join('')}</div>
        <div class="encouragement">${escape(b.words)}</div>
      </div>
    </div>`
  const sections = chapters.map((ch,i)=>{
    const set = badges.filter(b => b.section === i)
    return [0,1].map(side => {
      const selection = set.slice(side*5, side*5+5)
      return leaf(3+i*2+side,`
        <div class="running"><span>第${chinese[i]}章　·　${side ? '下篇' : '上篇'}</span><span class="line"></span><span>勋章　${three(selection[0].id)} 至 ${three(selection.at(-1).id)}</span></div>
        <div class="chapter"><span>${ch.title}</span><span>${ch.motto}</span></div>
        <div class="tip">${ch.note}</div>
        <div class="records">${selection.map(badge).join('')}</div>`,ch.dark)
    }).join('')
  }).join('')
  const boardRows = group => boards.filter(b=>b.group===group).map(b=>`
    <div class="rank-entry" style="--accent:${chapters[badges[b.icon-1].section].dark}">
      ${medal(badges[b.icon-1])}
      <div>
        <div class="rank-name">${b.name}</div>
        <div>${b.rule}${b.allRule?'累计时，'+b.allRule:''}</div>
      </div>
    </div>`).join('')
  const general = leaf(pages-1,`
    <div class="running"><span>成长排行榜　·　六个方向</span><span class="line"></span><span>勋章册与桌面游戏</span></div>
    <div class="guide-title">看见不同的进步</div>
    <div>勋章册从教师记录中生成六张成长榜和十张专项榜。按本机日期切换今日、本周、本月和累计。本周从周一开始，本月从一号开始。</div>
    <div class="rank-entries">${boardRows('成长')}</div>
    <div class="rank-extra">
      <div class="subhead">游戏里的七张即时榜</div>
      <div>游戏独立读取本班实际作答，可看本局或累计。只有原答题积分榜决定出战顺序。</div>
      <div><b>勇于尝试</b>看不同题数，答错也算。<b>字海探索</b>看尝试过的不同虚词数。</div>
      <div><b>错题攻克</b>看改对的不同旧错题。<b>越战越勇</b>看答错后本人下一答答对另一题的不同题数。</div>
      <div><b>连对纪录</b>看本人最长连对中的不同题数。<b>稳步精进</b>看本人连续六道不同题里，后三题比前三题多答对几道，取最大的正增长。</div>
    </div>`)
  const specifics = leaf(pages,`
    <div class="running"><span>成长排行榜　·　十个专项</span><span class="line"></span><span>课堂展示</span></div>
    <div class="guide-title">让每一种特长都有上榜的机会</div>
    <div>各榜只显示有成绩的同学，同分并列。勋章册默认展示前五名，点选可看上榜依据。课堂轮播展示前三名，遇到多人并列会分屏展示，空榜自动跳过。</div>
    <div class="rank-entries">${boardRows('专项')}</div>
    <div class="rank-extra">投屏前征得学生同意。勋章册默认用编号，展示设置里可选择不参加。个人评语只保留在学生记录中。本次有没有上榜，都不影响下一次的目标。</div>`)
  return `<style>
    #growth-print[hidden]{display:none}
    @media print{
      @page{size:A4 portrait;margin:0}
      html,body{display:block!important;position:static!important;overflow:visible!important;min-width:0!important;width:auto!important;height:auto!important;min-height:0!important;padding:0!important;margin:0!important;background:#fffdf7!important}
      body::before,body::after,#app,dialog,dialog::backdrop{display:none!important}
      #growth-print[hidden]{
        --ink:#182e4b;--quiet:#485568;--gold:#946322;--line:#d8c7aa;--serif:'Songti SC','STSong','SimSun','Noto Serif CJK SC',serif;
        display:block!important;color-scheme:light;background:#fffdf7;color:var(--ink);
        font:10.5pt/1.65 'PingFang SC','Microsoft YaHei','Noto Sans CJK SC',sans-serif;
        text-align:left;letter-spacing:normal;print-color-adjust:exact;-webkit-print-color-adjust:exact
      }
      #growth-print :where(div,span,img){all:revert;box-sizing:border-box;padding:0;margin:0}
      #growth-print img{display:block;max-width:100%;height:auto}
      #growth-print .paper{
        width:210mm;height:296.5mm;padding:11mm 14mm 9mm;
        display:flex;flex-direction:column;break-inside:avoid;break-after:page;background:#fffdf7
      }
      #growth-print .paper:last-child{break-after:auto}
      #growth-print .line{flex:1;height:.26mm;background:var(--line)}
      #growth-print .number{font:600 10pt Georgia,serif;color:var(--gold);font-variant-numeric:tabular-nums;letter-spacing:.05em}
      #growth-print .running,#growth-print .folio,#growth-print .index-top{display:flex;gap:4mm;align-items:center;font-size:9.5pt;letter-spacing:.1em;color:var(--quiet)}
      #growth-print .running span:first-child{color:var(--tone);font-weight:600}
      #growth-print .folio{padding-top:5mm;font-size:9pt}
      #growth-print .folio .number{font-size:9pt}
      #growth-print .cover{display:flex;justify-content:space-between;align-items:center;padding:3mm 0 7mm}
      #growth-print .overline{color:var(--gold);font-weight:600;letter-spacing:.17em}
      #growth-print .cover-title{font:900 27pt/1.4 var(--serif);letter-spacing:.04em;margin:3.7mm 0}
      #growth-print .invitation{font:600 12pt/1.85 var(--serif);color:var(--quiet)}
      #growth-print .frontispiece{position:relative;width:57mm;height:57mm;display:grid;place-items:center}
      #growth-print .frontispiece svg{position:absolute;inset:0;color:#c29653;width:100%;height:100%}
      #growth-print .frontispiece img{width:40mm;position:relative}
      #growth-print .index-top{color:var(--gold);padding-block:3.5mm;letter-spacing:.07em}
      #growth-print .index-top span:first-child{font:800 16pt/1 var(--serif);color:var(--ink)}
      #growth-print .contents{flex:1;display:grid;grid-template-columns:1fr 1fr;grid-template-rows:repeat(5,1fr);column-gap:8mm}
      #growth-print .entry{display:grid;align-items:center;grid-template-columns:23mm 1fr;gap:3.5mm;border-top:.22mm solid var(--line)}
      #growth-print .entry:nth-child(-n+2){border-top:0}
      #growth-print .entry-heading,#growth-print .nameplate{display:flex;align-items:baseline;gap:2.5mm}
      #growth-print .entry-title{font:800 14pt/1.3 var(--serif);color:var(--tone)}
      #growth-print .range{font-size:8.7pt;color:var(--quiet);margin-left:auto}
      #growth-print .motto{margin-top:1.5mm;font-size:10pt;color:var(--quiet);text-wrap:balance}
      #growth-print .guide-title{font:900 23pt/1.4 var(--serif);padding:5mm 0;margin-bottom:5mm;border-bottom:.45mm solid var(--gold)}
      #growth-print .rank-entries{flex:1;display:flex;flex-direction:column;margin-block:2mm}
      #growth-print .rank-entry{flex:1;display:grid;align-items:center;grid-template-columns:17mm 1fr;gap:4mm;font-size:10pt;border-bottom:.2mm solid var(--line)}
      #growth-print .rank-entry:last-child{border:0}
      #growth-print .rank-entry img{width:15mm}
      #growth-print .rank-name{font:800 13pt/1.4 var(--serif);color:var(--accent);margin-bottom:.5mm}
      #growth-print .rank-extra{padding:3.4mm 4mm;background:#f7f0e2;border-left:.9mm solid #c79958;line-height:1.7;font-size:10pt}
      #growth-print .guide-blocks{flex:1;display:flex;flex-direction:column;justify-content:space-between;font-size:10.7pt;line-height:1.65}
      #growth-print .subhead{font:800 14.5pt/1.4 var(--serif);margin-bottom:1.7mm}
      #growth-print .subhead .number{font-size:13.5pt;margin-right:2mm}
      #growth-print .fineprint{margin-top:1mm;color:var(--quiet)}
      #growth-print .ladder{margin:2.8mm 0;border-bottom:.3mm solid var(--line)}
      #growth-print .calibration{display:grid;grid-template-columns:34% 21% 45%;padding:1.5mm 3mm;border-top:.2mm solid var(--line);font-size:10.2pt}
      #growth-print .calibration span:nth-child(2),#growth-print .sources span{font-weight:600;color:#176560}
      #growth-print .calibration.labels{font-size:9.5pt;color:var(--quiet);background:#f6f0e3;letter-spacing:.08em;font-weight:500}
      #growth-print .calibration.labels span{color:inherit}
      #growth-print .sources{display:grid;grid-template-columns:29mm 1fr;gap:1.8mm 2mm}
      #growth-print .example{display:grid;grid-template-columns:23mm 1fr;align-items:center;gap:4mm;background:#f7f0e2;padding:4mm 5mm;border-left:1mm solid #c79958}
      #growth-print .example-title{font-weight:600;color:var(--gold);font-size:10pt;letter-spacing:.07em;margin-bottom:.6mm}
      #growth-print .chapter{display:flex;align-items:baseline;gap:6mm;margin:3.2mm 0 1mm}
      #growth-print .chapter span:first-child{font:900 23pt/1.25 var(--serif);letter-spacing:.09em;color:var(--tone)}
      #growth-print .chapter span:last-child{font:600 11.5pt/1.3 var(--serif)}
      #growth-print .tip{color:var(--quiet);font-size:10pt;padding-bottom:3.5mm;border-bottom:.5mm solid var(--tone)}
      #growth-print .records{display:grid;grid-template-rows:repeat(5,1fr);flex:1}
      #growth-print .record{display:grid;align-items:center;grid-template-columns:35mm 1fr;gap:5mm;border-bottom:.22mm solid var(--line)}
      #growth-print .record:last-child{border:0}
      #growth-print .plate img{width:30mm;margin:auto}
      #growth-print .plate span{display:block;margin-top:1.1mm;color:var(--quiet);font-size:8.5pt;line-height:1.35;text-align:center}
      #growth-print .name{font:900 15pt/1.2 var(--serif);letter-spacing:.06em}
      #growth-print .grade{margin-left:auto;color:var(--tone);font-size:9.5pt;font-weight:600;letter-spacing:.12em}
      #growth-print .origin{font-size:9pt;color:var(--quiet);padding-left:3mm;border-left:.3mm solid var(--line);line-height:1.2}
      #growth-print .goals{display:grid;grid-template-columns:20mm 1fr;line-height:1.58;font-size:10.3pt;margin:1.65mm 0}
      #growth-print .goals span{font-size:9.6pt;font-weight:600;line-height:1.7;color:var(--tone)}
      #growth-print .encouragement{font:600 11pt/1.45 var(--serif);color:#754c21;border-left:.65mm solid #ce9c51;padding-left:2.3mm}
    }
  </style><div id="growth-print" hidden>${cover}${guide}${sections}${general}${specifics}</div>`
}
