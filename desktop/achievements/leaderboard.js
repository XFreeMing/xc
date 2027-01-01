
const periods={today:'今日',week:'本周',month:'本月',all:'累计'}
let chosenBoard=boards[0],period='week',examples=false,maskNames=true,showAll=false
const sampleRank=()=>!persons.some(p=>p.seed==null)
const rankMenu=$('rk-type')
for(const group of ['成长','专项']){
  const entries=boards.filter(b=>b.group===group)
  const opt=document.createElement('optgroup')
  opt.label=group+'榜'
  for(const b of entries)opt.append(new Option(b.name,b.id))
  rankMenu.append(opt)
  $('rk-list').insertAdjacentHTML('beforeend',`<h2>${group}榜 <small>${number(entries.length,2)}</small></h2><div class="rk-choices">${entries.map(b=>`<button data-board="${b.id}">${art(badges[b.icon-1])}<span>${b.name}</span></button>`).join('')}</div>`)
}
$('rk-time').innerHTML=Object.entries(periods).map(([k,v])=>`<button data-period="${k}">${v}</button>`).join('')
function showRankings(){
  if($('rankings').hidden)examples=sampleRank()
  document.body.classList.remove('inspect')
  $('gallery').setAttribute('aria-pressed',false)
  $('shelf').setAttribute('aria-pressed',false)
  $('ranks').setAttribute('aria-pressed',true)
  $('people').hidden=true
  $('album').hidden=true
  $('rankings').hidden=false
  showAll=false
  refreshRanks()
  window.scrollTo(0,0)
}
function rankData(){
  const now=Date.now()
  return {now,roster:examples?rankDemo(now):persons}
}
const rankName=(person,i)=>examples||!maskNames?clean(person.name):'同学 '+number(i-2,2)
const rankRule=board=>period==='all'&&board.allRule?board.allRule:board.rule
function chooseBoard(id){
  chosenBoard=boards.find(b=>b.id===id)
  showAll=false
  refreshRanks()
}
function rankHeading(board){
  const badge=badges[board.icon-1],ch=chapters[badge.section]
  return `<div class="rk-title" style="${tone(ch)}">
    ${art(badge)}<div><h2>${board.name}</h2><p>${board.description}</p></div>
    <svg class="rk-hills" aria-hidden="true" viewBox="0 0 330 135">
      <g stroke="var(--light)" fill="none" stroke-width="1">
        <circle cx="206" cy="61" r="33" fill="var(--light)" fill-opacity=".12"/>
        <path d="M109 41h81m-27 8h54m28 22h85m-183-1h51M89 58q7-3 13 3q4-8 13-6m2-14q6-3 10 2q4-7 11-5"/>
        <path d="M3 136l96-40 33 6 48-27 64 21 42-33 44-10v85" fill="#152a3f"/>
        <path d="M95 135l68-22 40 3 54-30 26 5 47-25v73" fill="#0e1c2e"/>
        <path d="M33 126h110m-53-5h37m103-3h42l60-23"/>
      </g></svg>
  </div>`
}
function rankSeal(rank){
  return `<span class="rk-place" aria-label="第${rank}名">${rank}</span>`
}
function rankGrid(board,rows,roster){
  const visible=showAll?rows:rows.filter(r=>r.rank<=5)
  const cards=visible.map(entry=>{
    const {rank,index,score,detail,ids}=entry
    const tied=rows.filter(r=>r.rank===rank).length>1
    const name=rankName(roster[index],index)
    const faces=ids.slice(-4).reverse().map(id=>art(badges[id-1])).join('')
    return `<button class="rk-row place${Math.min(rank,4)}" data-detail="${index}">
      ${rankSeal(rank)}
      <span class="rk-person"><b>${name}</b>${tied?'<small>并列</small>':''}</span>
      <span class="rk-result">${clean(detail)}</span>
      <span class="rk-icons">${faces}</span>
      <span class="rk-value">${board.id==='growth'?'+':''}${score} <small>${board.unit}</small></span>
      <span class="rk-arrow">›</span></button>`
  }).join('')
  const note=board.id==='growth'?'先在前后两段都留下尝试。想看看今天迈出的第一步，可以打开「持续努力榜」。':
    board.section!==null?'在图鉴的「'+chapters[board.section].title+'」中挑一件适合的事，达成后就能上榜。':'先为一次真实尝试留下记录，达成上面的条件就能上榜。'
  const blank=!examples&&sampleRank()
  return `<div class="rk-rule"><b>上榜规则</b><span>${rankRule(board)}</span></div>`+(rows.length?
    `<div class="rk-table">${cards}</div>
    <div class="rk-caption"><span>${showAll?'展示全部上榜同学':'展示前五名，含全部并列'} · 点选查看上榜依据</span>${rows.some(r=>r.rank>5)?`<button id="rk-more">${showAll?'收起全榜':'查看全榜（'+rows.length+' 人）'}</button>`:''}</div>`:
    `<div class="empty"><h2>${blank?'先从第一位学生开始':'这一期还在等第一份记录'}</h2>
      <p>${blank?'添加学生代号后，在图鉴里记录真实表现。示例学生不会进入班级榜。':note}</p>
      ${blank?'<button class="primary" id="rk-add">添加学生</button>':'<button class="lineBtn" id="rk-go">去看相关勋章</button>'}
    </div>`)
}
function showReason(person,entry){
  const board=chosenBoard
  const {index,score,detail,ids}=entry
  modal(`${rankName(person,index)} · ${board.name}`,`
    <div class="plaque"><div class="row"><b>第 ${entry.rank} 名</b><strong>${score} ${board.unit}</strong></div>
      <p>${clean(detail)}</p></div>
    <h3>怎样计算</h3><p>${rankRule(board)}</p>
    ${ids.length?`<h3>${['effort','growth'].includes(board.id)?'期间获得的勋章':'相关勋章'}</h3><div class="rk-evidence">${ids.map(id=>{
      const b=badges[id-1]
      return `<div>${art(b)}<b>${b.name}</b></div>`
    }).join('')}</div>`:''}
    <p>上榜只作纪念，个人评语和未完成的目标留在自己的记录中。</p>`)
}
function refreshRanks(){
  const {now,roster}=rankData()
  const rows=rankBoard(roster,chosenBoard,period,now)
  $('rk-source').value=examples?'demo':'real'
  $('rk-privacy').hidden=examples
  $('rk-note').textContent=examples?'当前展示虚构班级，用来预览各榜效果。切换「我的班级」即可查看本机添加的学生。':
    '只统计本勋章册里的非示例学生。'+(maskNames?'当前使用编号展示。':'当前使用学生代号。')+'投屏前请征得学生同意。'
  $('rk-summary').textContent=(examples?'示例数据':maskNames?'编号展示':'学生代号')+'　·　'+periods[period]
  rankMenu.value=chosenBoard.id
  document.querySelectorAll('[data-board]').forEach(btn=>btn.setAttribute('aria-pressed',btn.dataset.board===chosenBoard.id))
  document.querySelectorAll('[data-period]').forEach(btn=>btn.setAttribute('aria-pressed',btn.dataset.period===period))
  $('rk-results').innerHTML=rankHeading(chosenBoard)+rankGrid(chosenBoard,rows,roster)
  $('rk-results').onclick=e=>{
    const row=e.target.closest('[data-detail]')
    if(row){
      const i=+row.dataset.detail
      showReason(roster[i],rows.find(r=>r.index===i))
    }else if(e.target.id==='rk-more'){
      showAll=!showAll
      refreshRanks()
    }else if(e.target.id==='rk-add')selectPerson()
    else if(e.target.id==='rk-go'){
      const id=chosenBoard.icon
      page(false,id)
      choose(id)
      document.querySelector('.tile[aria-pressed=true]').scrollIntoView({block:'center'})
    }
  }
}
$('ranks').onclick=showRankings
$('rk-source').onchange=e=>{examples=e.target.value==='demo';showAll=false;refreshRanks()}
$('rk-list').onclick=e=>{
  const b=e.target.closest('[data-board]')
  if(b)chooseBoard(b.dataset.board)
}
rankMenu.onchange=()=>chooseBoard(rankMenu.value)
$('rk-time').onclick=e=>{
  if(e.target.dataset.period){period=e.target.dataset.period;showAll=false;refreshRanks()}
}
$('rk-privacy').onclick=()=>{
  modal('展示设置',`<p>勾选愿意参与榜单的学生。未勾选的同学照常获得勋章，个人记录和难度保持不变。</p>
    <label class="rk-check"><input type="checkbox" id="rk-mask" ${maskNames?'checked':''}>只显示编号（重开网页时默认启用）</label>
    <h3>参与同学</h3>
    ${persons.map((p,i)=>p.seed==null?`<label class="rk-check"><input type="checkbox" data-join="${i}" ${p.hideRank?'':'checked'}>同学 ${number(i-2,2)}　${clean(p.name)}</label>`:'').join('')||'<p>还没有添加学生。</p>'}
    <div class="actions"><button class="lineBtn" id="rk-manage">管理学生</button><button class="primary" id="rk-apply">保存设置</button></div>`)
  $('rk-manage').onclick=selectPerson
  $('rk-apply').onclick=()=>{
    maskNames=$('rk-mask').checked
    popup.querySelectorAll('[data-join]').forEach(box=>{persons[+box.dataset.join].hideRank=!box.checked})
    save();popup.close();refreshRanks()
  }
}


const slide=$('slideShow')
let frames=[], slideIndex=0, interval=null
function paintSlide(){
  const frame=frames[slideIndex], board=frame.board
  const detail=frame.rows.map(row=>`<div class="slide-name place${row.rank}">
    ${rankSeal(row.rank)}<b>${row.alias}</b>
    <div class="rk-value">${board.id==='growth'?'+':''}${row.score} ${board.unit}</div>
    <p>${clean(row.detail)}</p>
  </div>`).join('')
  $('slide-head').innerHTML=`<span>一字成军　·　${examples?'示例班级':maskNames?'本班编号':'我的班级'}　/　${periods[period]}</span><span>${slideIndex+1} / ${frames.length}</span>`
  $('slide-body').innerHTML=`${rankHeading(board)}<div class="slide-row">${detail}</div>
    <div class="slide-sub">${rankRule(board)}${frame.parts>1?`　·　并列分屏 ${frame.part} / ${frame.parts}`:''}</div>`
}
function advanceSlide(n){
  slideIndex=(slideIndex+n+frames.length)%frames.length
  paintSlide()
}
function setPlaying(on){
  clearInterval(interval)
  interval=on?setInterval(()=>advanceSlide(1),8000):null
  $('slide-pause').textContent=on?'暂停':'继续'
}
$('rk-show').onclick=()=>{
  const {now,roster}=rankData(),start=boards.indexOf(chosenBoard)
  frames=[]
  for(const board of boards.slice(start).concat(boards.slice(0,start))){
    const rows=rankBoard(roster,board,period,now).filter(r=>r.rank<=3)
    const parts=Math.ceil(rows.length/3)
    for(let i=0;i<rows.length;i+=3){
      frames.push({board,part:i/3+1,parts,rows:rows.slice(i,i+3).map(r=>({...r,alias:rankName(roster[r.index],r.index)}))})
    }
  }
  if(!frames.length){
    toast('这个周期还没有上榜记录，可以切换周期或预览示例班级。')
    return
  }
  slideIndex=0
  paintSlide()
  slide.showModal()
  setPlaying(frames.length>1&&!matchMedia('(prefers-reduced-motion: reduce)').matches)
  for(const name of ['next','prev','pause'])$('slide-'+name).hidden=frames.length===1
}
$('slide-prev').onclick=()=>{setPlaying(false);advanceSlide(-1)}
$('slide-next').onclick=()=>{setPlaying(false);advanceSlide(1)}
$('slide-pause').onclick=()=>setPlaying(!interval)
$('slide-exit').onclick=()=>slide.close()
slide.onclose=()=>{setPlaying(false);frames=[];$('slide-body').replaceChildren()}
slide.onkeydown=e=>{
  if(e.key==='ArrowRight')$('slide-next').click()
  if(e.key==='ArrowLeft')$('slide-prev').click()
}
document.addEventListener('visibilitychange',()=>{
  if(!document.hidden&&!$('rankings').hidden&&!slide.open)refreshRanks()
})
if(location.hash==='#rank')showRankings()

