
'use strict'
const $=id=>document.getElementById(id)
const clean=s=>String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const number=(n,width=3)=>String(n).padStart(width,'0')
const day=ms=>new Date(ms).toLocaleDateString('zh-CN',{year:'numeric',month:'long',day:'numeric'})
const sourceName=b=>b.source==='A'?'个人作答':'课堂见证'
const compact=matchMedia('(max-width:900px)')
const tone=ch=>`--light:${ch.light};--dark:${ch.dark}`
const key='word-army.achievement.album.v1'
const sampleProfiles=()=>[
  student('小禾',['','','','','','','','','','']),
  student('阿言',['11011','01110','11111','01110','11001','10111','11100','11011','01','11110']),
  student('清越',['11111','10111','11010','11111','11111','11111','11011','11111','11110','11011'])
]
let persons=sampleProfiles(),active=0,wall=false,items=[],current=1,level=0
let noticeTimer, writable=true
try{
  const snapshot=JSON.parse(localStorage.getItem(key))
  if(snapshot && snapshot.persons?.[snapshot.active]) ({persons,active}=snapshot)
}catch{writable=false}
const who=()=>persons[active]
const which=()=>badges[current-1]
const earnedBy=()=>who().events.filter(e=>e.met).reverse()
function toast(text){
  $('toast').textContent=text
  $('toast').hidden=false
  clearTimeout(noticeTimer)
  noticeTimer=setTimeout(()=>$('toast').hidden=true,3400)
}
function save(){
  try{localStorage.setItem(key,JSON.stringify({persons,active}));writable=true}
  catch{writable=false}
  if(!writable) toast('浏览器未能保存，关闭前请在「切换学生」中备份。')
}
const sceneArt=`<svg aria-hidden="true" class="mountains" viewBox="0 0 450 345" fill="none">
  <g stroke="var(--light)" stroke-width=".8" opacity=".31">
    <circle cx="225" cy="136" r="123" stroke-dasharray="1 6"/><circle cx="225" cy="136" r="113"/>
    <path d="M53 73H98M62 78H89M333 114H418M353 120H395M39 139H67M361 65h31"/>
    <path fill="#20374c" d="M0 161L22 144 53 160 93 138 147 177 206 188 278 149 305 160 358 137 386 144 432 107 450 117V350H0Z"/>
    <path fill="#101b2d" d="M0 127L42 145 77 170 103 174 158 208 204 215 254 207 267 190 298 181 334 157 369 164 411 134 450 153V350H0Z"/>
    <path fill="#112034" d="M0 181L22 174 79 193 123 186 162 211 217 236 307 206 365 187 402 177 450 146V350H0Z"/>
    <path d="M0 199H44M13 205H93M349 205H450M370 211H410"/>
  </g>
  <g fill="#ffe9ac"><path d="M95 81Q95 90 102 90Q95 90 95 99Q95 90 88 90Q95 90 95 81M349 40Q349 46 354 46Q349 46 349 52Q349 46 344 46Q349 46 349 40"/>
  <circle cx="137" cy="34" r="1.7"/><circle cx="55" cy="110" r="1.5"/><circle cx="328" cy="119" r="1.4"/><circle cx="380" cy="84" r="2"/></g></svg>`
const art = (b,cl='')=>`<img class="${cl}" src="${b.src}" alt="${b.icon}">`
const avatar=name=>`<i class="avatar">${clean(Array.from(name).at(-1))}</i>`
const popup=$('popup')
function modal(title,body,cl=''){
  popup.innerHTML=`<div class="modal ${cl}"><button class="close" title="关闭" aria-label="关闭" id="close">×</button><h2 id="popupTitle"${cl==='celebrate'?' hidden':''}>${title}</h2>${body}</div>`
  $('close').onclick=()=>popup.close()
  if(!popup.open)popup.showModal()
  popup.scrollTop=0
}
popup.onclick=event=>{
  if(event.target===popup){
    const r=popup.getBoundingClientRect()
    if(event.clientX<r.left||event.clientX>r.right||event.clientY<r.top||event.clientY>r.bottom) popup.close()
  }
}
function filtersOff(){
  $('query').value=$('chapter').value=$('proof').value=''
}
function page(view, id=0){
  $('rankings').hidden=true
  $('album').hidden=false
  $('ranks').setAttribute('aria-pressed',false)
  $('people').hidden=false
  wall=view
  current=id
  document.body.classList.remove('inspect')
  filtersOff()
  render()
  window.scrollTo(0,0)
}
function choose(id,open=true){
  current=id
  document.querySelectorAll('.tile').forEach(btn=>btn.setAttribute('aria-pressed',String(+btn.dataset.id===id)))
  if(!current)return
  level=progress(who(),which()).step
  details()
  if(open&&compact.matches){
    document.body.classList.add('inspect')
    $('focus').focus({preventScroll:true})
  }
}
function render(){
  const person=who(),collection=earnedBy(),q=$('query').value.trim().toLowerCase()
  $('gallery').setAttribute('aria-pressed',!wall)
  $('shelf').setAttribute('aria-pressed',wall)
  $('people').innerHTML=avatar(person.name)+`<span>${clean(person.name)}${person.seed?' · 示例':''}</span><small>▾</small>`
  $('kicker').textContent=wall?'成长纪念册  /  '+(person.seed?'示例学生':'个人记录'):'高三语文　/　文言虚词'
  $('heading').textContent=wall?person.name+'的珍藏':'百枚成长勋章'
  $('deck').textContent=wall?`已经留下 ${collection.length} 个值得记住的瞬间。`:'一次尝试，一句追问，一个想通了的瞬间，都值得被记住。'
  $('wallTools').hidden=!wall
  const base=wall?collection.map(e=>badges[e.id-1]):badges
  items=base.filter(b=>(!$('proof').value||b.source===$('proof').value)&&(!$('chapter').value||+ $('chapter').value===b.section)&&
    [b.name,b.icon,b.words,...b.goals,number(b.id),chapters[b.section].title,stages[b.rarity-1]].join(' ').toLowerCase().includes(q))
  let html=''
  for(const ch of chapters){
    const list=items.filter(b=>b.section===ch.index)
    if(!list.length)continue
    html+=`<section style="${tone(ch)}"><div class="groupHead"><span>${number(ch.index+1,2)}</span><h2>${ch.title}</h2><small>${ch.motto}</small></div><div class="group">`
    for(const b of list){
      const {earned,pinned}=progress(person,b)
      html+=`<button class="tile" data-id="${b.id}" aria-label="${b.name}${earned?'，已收下':pinned?'，目标':''}">
        <span class="index">${number(b.id)}</span>${art(b)}<b>${b.name}</b>
        ${wall?`<span class="date">${day(earned.time)}</span>`:earned?'<span class="pin">✓</span>':pinned?'<span class="pin">◇</span>':''}</button>`
    }
    html+='</div></section>'
  }
  $('grid').innerHTML=html
  $('focus').hidden=!items.length
  if(items.length){
    if(wall)items.sort((a,b)=>a.id-b.id)
    choose(items.some(b=>b.id===current)?current:items[0].id,false)
  }else{
    const isNew=wall&&!collection.length
    $('grid').innerHTML=`<div class="empty">${art(badges[isNew?99:40])}<h2>${isNew?'第一枚，留给你想记住的那一步':'没找到相符的勋章'}</h2>
    <button id="reset" class="lineBtn">${isNew?'去图鉴选一枚':'清空筛选'}</button></div>`
    $('reset').onclick=()=>page(isNew?false:wall)
  }
}
$('grid').onclick=event=>{
  const tile=event.target.closest('.tile')
  if(tile) choose(+tile.dataset.id)
}


function details(){
  const person=who(),b=which(),ch=chapters[b.section],profile=progress(person,b)
  const {earned,step,plan,pinned,hits,total,recommended}=profile
  const hint=pinned?(plan.relaxed?'已放宽目标，也可以换一个方向。':`已约定「${steps[step]}」，目标不会自动提高。`):
    (total?`本章最近 ${total} 次尝试达成 ${hits} 次，建议「${steps[recommended]}」。`:'本章还没有尝试记录，建议先从一小步开始。')
  const currentIndex=items.indexOf(b)
  $('focus').style.cssText=tone(ch)
  $('focus').innerHTML=`<div class="scene">
    ${sceneArt}<div class="stamp"><span>Nº ${number(current)}</span><button class="return" id="back">收起 ×</button><b>${ch.title} ・ ${stages[b.rarity-1]}</b></div>
    ${art(b,'bigMedal')}
    <div class="row"><button id="prev" title="上一枚" class="next"${currentIndex===0?' disabled':''}>‹</button><h2 class="bigName">${b.name}</h2><button id="next" title="下一枚" class="next"${currentIndex===items.length-1?' disabled':''}>›</button></div>
    <blockquote>${b.words}</blockquote>
    </div><div class="detail">
    ${earned?`
    <div class="row"><b>获得于 ${day(earned.time)}</b><span class="meta">${sourceName(b)}</span></div>
    <div class="plaque"><small>给 ${clean(person.name)}</small><p class="note">${clean(earned.note)}</p></div>
    <p class="small" style="margin-top:12px">完成了「${b.goals[step]}」</p>
    <div class="actions"><button id="compare" class="lineBtn">查看三档条件</button><button class="primary" id="share">查看纪念卡</button></div>`
    :`
    <div class="row"><b>${clean(person.name)}的下一步</b><span class="meta">${sourceName(b)}</span></div>
    <div class="steps">${steps.map((label,i)=>`<button data-step="${i}" aria-pressed="${i===level}">${label}</button>`).join('')}</div>
    <p class="goal">${b.goals[level]}</p><div class="small">${hint}</div>
    <div class="actions"><button class="lineBtn" id="plan">${pinned&&step===level?'取消约定':pinned?'调整约定':'约定目标'}</button><button class="primary" id="log">记下这次表现</button></div>`}
    <div class="row endlinks"><button id="tips">怎么核对这枚章？</button><a style="color:inherit;text-decoration:none" download="${number(b.id)}-${b.name}.svg" href="${b.src}">保存图案 ↓</a></div></div>`
  $('focus').scrollTop=0
  $('prev').onclick=()=>move(-1)
  $('next').onclick=()=>move(1)
  $('back').onclick=collapse
  $('tips').onclick=()=>modal('核对「'+b.name+'」',`<p>${ch.note}</p><h3>${sourceName(b)}</h3><p>${b.source==='T'?'学生可以用纸条、圈画、作品或口述来展示。记录能说明这一步的细节，避免给性格下结论。':'按本班本人真正提交且未撤销的记录核对。新句指本人没答过的原文。同一题换选项仍算原题。换局只看本人实际作答过的对局。'}</p><h3>三种目标，达成约好的一种即可</h3>${allSteps(b)}`)
  if(earned){
    $('compare').onclick=()=>modal(b.name,allSteps(b))
    $('share').onclick=()=>celebrate(b,person,earned)
    return
  }
  document.querySelectorAll('[data-step]').forEach(btn=>btn.onclick=()=>{
    level=+btn.dataset.step
    document.querySelectorAll('[data-step]').forEach(other=>other.setAttribute('aria-pressed',other===btn))
    document.querySelector('.goal').textContent=b.goals[level]
  })
  $('plan').onclick=()=>{
    if(pinned&&step===level){
      delete person.plans[b.section]
      save();render();toast('已取消约定，尝试记录仍在。')
      return
    }
    const commit=()=>{
      setGoal(person,b,level)
      save();render();toast('已约定「'+b.name+'」，可在个人珍藏里查看。')
    }
    if(plan) confirmAction('调整这章的目标',`将「${badges[plan.id-1].name}」换为<br>「${b.name} · ${steps[level]}」<br>${b.goals[level]}`,'确认调整',commit)
    else commit()
  }
  $('log').onclick=()=>logTry(person,b,profile)
}
const allSteps=b=>steps.map((s,i)=>`<div class="plaque"><small>${s}</small><div>${b.goals[i]}</div></div>`).join('')
function move(offset){
  const b=items[items.indexOf(which())+offset]
  if(!b)return
  choose(b.id)
  if(!compact.matches){
    const btn=document.querySelector('.tile[aria-pressed="true"]')
    if(btn.getBoundingClientRect().top<75||btn.getBoundingClientRect().bottom>innerHeight)btn.scrollIntoView({block:'center'})
  }
}
function collapse(){
  document.body.classList.remove('inspect')
  document.querySelector('.tile[aria-pressed="true"]')?.focus({preventScroll:true})
}
function confirmAction(title,body,action,callback){
  modal(title,`<p>${body}</p><div class="actions"><button class="lineBtn" id="cancel">返回</button><button class="primary" id="ok">${action}</button></div>`)
  $('cancel').onclick=()=>popup.close()
  $('ok').onclick=()=>{popup.close();callback()}
}
function logTry(person,b,{pinned,plan,step}){
  const different = plan&&(!pinned||step!==level)
  modal('记录「'+b.name+'」',`
    <div class="plaque"><small>${clean(person.name)} · ${sourceName(b)} · ${steps[level]}</small><p>${b.goals[level]}</p></div>
    <h3>你看见了什么？</h3>
    <label>写给学生的一句话，收进个人纪念卡。<textarea id="story" maxlength="100" rows="3" placeholder="${b.source==='A'?'例如，第 4 题你选了「而」表转折，留下了自己的第一份答案。':'例如，上次这句空着，今天你在「而」两边各画出了一条线索。'}"></textarea></label>
    <div class="small">${different?'本次与已有约定不同，请先和学生商量。点「继续尝试」会改用当前目标。':'只记录实际尝试。还没轮到、没有合适的题目，直接关闭即可。'}</div>
    <span id="issue" role="alert" class="error"></span>
    <div class="actions"><button class="lineBtn" id="again">继续尝试</button><button class="primary" id="award">达成，颁发勋章</button></div>`)
  const submit=met=>{
    try{record(person,b,level,met,$('story').value)}
    catch(err){$('issue').textContent=err.message;return}
    save();render()
    if(met) celebrate(b,person,person.events.at(-1))
    else{
      popup.close()
      const plan=person.plans[b.section]
      if(!writable)return
      toast(!plan.relaxed?'这次尝试记下了，下次接着试。':level===0?'先保留这一步，也可以换一个方向。':'下次可以从「'+steps[plan.step]+'」试起。')
    }
  }
  $('again').onclick=()=>submit(false)
  $('award').onclick=()=>submit(true)
}
function celebrate(b,person,event){
  modal(b.name,`<div class="scene" style="${tone(chapters[b.section])}">
    ${sceneArt}<div class="eyebrow">一字成军　·　成长纪念</div>
    ${art(b,'bigMedal')}<h2 class="bigName">${b.name}</h2><blockquote>${b.words}</blockquote></div>
    <div class="row"><b>给 ${clean(person.name)}</b><small>${day(event.time)}</small></div>
    <p class="note">${clean(event.note)}</p>
    <div class="actions"><button class="lineBtn" id="collection">个人珍藏</button><button class="primary" id="card">保存纪念卡 ↓</button></div>`,'celebrate')
  $('collection').onclick=()=>{popup.close();page(true,b.id)}
  $('card').onclick=()=>exportCard(b,person,event)
}


function download(url,name){
  const a=document.createElement('a')
  a.download=name;a.href=url;a.click()
}
async function exportCard(b,person,event){
  const img=new Image()
  img.src=b.src
  await img.decode()
  const canvas=document.createElement('canvas')
  canvas.width=1200;canvas.height=1580
  const ctx=canvas.getContext('2d')
  const ch=chapters[b.section]
  const glow=ctx.createRadialGradient(600,400,40,600,480,800)
  glow.addColorStop(0,ch.dark)
  glow.addColorStop(.78,'#152234')
  glow.addColorStop(1,'#0d182a')
  ctx.fillStyle=glow;ctx.fillRect(0,0,1200,1580)
  ctx.strokeStyle='#f1cb85'
  ctx.lineWidth=3;ctx.strokeRect(38,38,1124,1504)
  ctx.lineWidth=1;ctx.strokeRect(49,49,1102,1482)
  ctx.textAlign='center';ctx.textBaseline='middle'
  const serif='"Songti SC","SimSun",serif'
  function label(s,y,font,fill='#ffdda5'){
    ctx.font=font;ctx.fillStyle=fill
    ctx.fillText(s,600,y,965)
  }
  function lines(s,y,font,leading,fill){
    ctx.font=font
    let str=''
    for(const v of s.replace(/\s+/g,' ')){
      if(ctx.measureText(str+v).width>960){
        label(str,y,font,fill)
        y+=leading;str=''
      }
      str+=v
    }
    label(str,y,font,fill)
  }
  label('一 字 成 军    ·    成 长 纪 念',131,'bold 34px '+serif)
  ctx.drawImage(img,371,186,458,481)
  label(b.name,735,'bold 89px '+serif,'#fff4df')
  lines(b.words,860,'bold 43px '+serif,65,'#ffdda5')
  label('✦     给 '+person.name+'     ✦',1067,'bold 38px '+serif,ch.light)
  lines(event.note,1158,'36px "PingFang SC","Microsoft YaHei",sans-serif',57,'#fffcf2')
  label(day(event.time)+'    ·    '+ch.title+'    /    '+number(b.id),1459,'30px sans-serif','#b6c9d3')
  download(canvas.toDataURL('image/png'),person.name+'-'+b.name+'.png')
}
function showHistory(){
  const person=who(),events=person.events.slice().reverse()
  if(!events.length){modal('尝试记录','<p>在图鉴里选一枚勋章，点「记下这次表现」，这里就会留下第一条记录。</p>');return}
  modal('尝试记录',`<p>只记录实际参与的尝试。误记时可以从最近一条开始撤回。</p><button class="lineBtn" id="undo">撤回最近一次</button>`+events.map(e=>`<div class="plaque">
    <div class="row"><b>${badges[e.id-1].name} · ${e.met?'已获得':'尝试中'}</b><small>${day(e.time)}</small></div>
    <small>${badges[e.id-1].goals[e.step]}</small><p class="note">${clean(e.note)}</p></div>`).join(''))
  $('undo').onclick=()=>confirmAction('撤回最近一条记录',`将撤回「${badges[events[0].id-1].name}」的本次记录${events[0].met?'及对应的勋章':''}。`,'确认撤回',()=>{
    undo(person);save();render();toast('已撤回最近一次记录')
  })
}
function showAims(){
  const plans=Object.values(who().plans)
  modal('已约定的目标', plans.length?plans.map(plan=>{
    const b=badges[plan.id-1]
    return `<button data-jump="${b.id}" class="choice">${art(b)}<div class="name"><b>${b.name}</b><div class="small">${b.goals[plan.step]}</div></div>›</button>`
  }).join(''):'<p>在图鉴里找到想尝试的勋章，选好条件，点「约定目标」就能留在这里。</p>')
  for(const btn of popup.querySelectorAll('[data-jump]'))btn.onclick=()=>{
    popup.close();page(false,+btn.dataset.jump);choose(+btn.dataset.jump)
    document.querySelector('.tile[aria-pressed="true"]').scrollIntoView({block:'center'})
  }
}
function changeStudent(index){
  active=index
  popup.close();save()
  if(!$('rankings').hidden)page(false)
  else if(wall)page(true)
  else render()
}
function selectPerson(){
  modal('切换学生',`<p>点选示例，看同一枚勋章怎样随个人经历改变。示例起点仅用于演示，不会自动获得勋章。</p>`+
    persons.map((person,index)=>`<button class="choice" data-person="${index}" aria-pressed="${active===index}">${avatar(person.name)}<span class="name">${clean(person.name)}</span><small>${person.seed?['示例 · 新开始','示例 · 擅长订正','示例 · 擅长辨析'][index]:'已收藏 '+person.events.filter(e=>e.met).length+' 枚'}</small> ${active===index?'✓':''}</button>`).join('')+
    `<form id="newStudent"><h3>添加一位学生</h3><div class="actions" style="margin:8px 0"><input style="margin:0;flex:1" id="alias" required maxlength="10" aria-label="新学生代号" placeholder="代号或昵称，最多 10 字"><button class="lineBtn" style="flex:none">添加</button></div></form>
    <div class="small">${writable?'本页只存到当前浏览器，不连接游戏。换电脑或移动网页前请备份。':'保存不可用，请在关闭页面前备份。'}同机使用者可以查看，请使用代号。</div>
    <div class="actions"><button class="lineBtn" id="backup">备份全部</button><button class="lineBtn" id="restore">导入备份</button><input id="file" type="file" hidden accept=".json"></div>
    <span class="error" role="alert" id="issue"></span>`)
  for(const btn of popup.querySelectorAll('[data-person]'))btn.onclick=()=>changeStudent(+btn.dataset.person)
  $('newStudent').onsubmit=e=>{
    e.preventDefault()
    const name=$('alias').value.trim()
    if(!name||persons.some(p=>p.name===name)){$('issue').textContent='请用一个尚未使用的代号。';return}
    persons.push(student(name));changeStudent(persons.length-1)
  }
  $('backup').onclick=()=>{
    const url=URL.createObjectURL(new Blob([JSON.stringify({format:'word-army-1',persons})],{type:'application/json'}))
    download(url,'百枚成长勋章-本机备份.json')
    setTimeout(()=>URL.revokeObjectURL(url),5000)
  }
  $('restore').onclick=()=>$('file').click()
  $('file').onchange=async event=>{
    const file=event.target.files[0]
    if(!file)return
    event.target.value=''
    try{
      const data=JSON.parse(await file.text())
      if(data.format!=='word-army-1'||!Array.isArray(data.persons)||data.persons.length<3)throw Error()
      const saved=data.persons.map((entry,i)=>{
        if(typeof entry.name!=='string'||!entry.name.trim()||entry.name.length>10)throw Error()
        const p=i<3?sampleProfiles()[i]:student(entry.name)
        if(i>=3&&entry.hideRank===true)p.hideRank=true
        const loadPlan=(section,plan)=>{
          delete p.plans[section]
          if(!plan)return
          const b=badges[plan.id-1]
          if(!Number.isInteger(plan.id)||b.section!==section||progress(p,b).earned)throw Error()
          setGoal(p,b,plan.step)
          p.plans[section].tries=Number(plan.tries===1)
          if(plan.relaxed)p.plans[section].relaxed=true
        }
        for(const e of entry.events){
          if(!Number.isInteger(e.id)||!Number.isSafeInteger(e.time)||typeof e.met!=='boolean')throw Error()
          loadPlan(badges[e.id-1].section,e.before)
          record(p,badges[e.id-1],e.step,e.met,e.note,e.time)
        }
        p.plans={}
        for(const [s,plan] of Object.entries(entry.plans))loadPlan(+s,plan)
        return p
      })
      confirmAction('载入备份',`包含 ${saved.length} 位学生（含 3 位示例）。将替换本页已有记录，请先确认当前数据已备份。`,'载入并替换',()=>{
        persons=saved;changeStudent(0);page(false)
      })
    }catch{$('issue').textContent='文件无法识别，请选择本页导出的完整 JSON 备份。'}
  }
}


$('help').onclick=()=>modal('把勋章送给具体的努力',`
  <p>这是教师离线试用版。可按本班个人作答核对的有 31 枚，另有 69 枚依据发言、圈画、复盘或合作。两类都由老师核对后颁发，不读取游戏存档。</p>
  <h3>先问学生想记住哪一步</h3>
  <p>从右上角切换或添加学生。选一枚章，用「约定目标」留下这次准备尝试的那一步。三档任选一档完成即可，拿到的是同一枚章。初遇、成长、突破、卓越、传奇代表纪念类型，都可以直接尝试。</p>
  <h3>根据自己的经历调整</h3>
  <p>各章分开看本人最近至多 5 次有效尝试。达成 0 至 2 次从「试一步」开始，3 至 4 次建议「再深入」，5 次建议「换个挑战」。起点可手动调，约好后不自动加码。同一目标连续两次有机会尝试却没完成，自动放宽一档。已到第一档时可换个方向。</p>
  <h3>公平地看见一次尝试</h3>
  <p>没抢到、题目不合适、休息或缺课都跳过。比上次多答对的条件只用范围、难度相当的等长题组。已接近全对可选「山巅留旗」，没有旧错可以试「一枝双花」。不为获章安排故意答错。</p>
  <h3>一件事留一份纪念</h3>
  <p>点「记下这次表现」写一条事实。达成就颁发，还在努力就点「继续尝试」。每份证据只用一次，同一枚章只发一次。每堂课建议只当面讲一件最值得记住的事，其他记录留给学生私下看。</p>
  <h3>把纪念卡留给本人</h3>
  <p>在个人珍藏中查看、保存纪念卡，也可撤回误记。成长榜只统计已记录的表现，不影响勋章和难度。投屏前征得学生同意，可用代号或在「展示设置」中选择不参与。换浏览器或移动文件前，到切换学生面板备份。</p>
  <button class="primary full" id="print">打印教师手册（不含个人记录）</button>`)
popup.addEventListener('click',e=>{if(e.target.id==='print'){popup.close();window.print()}})
$('people').onclick=selectPerson
$('gallery').onclick=()=>page(false)
$('shelf').onclick=()=>page(true,earnedBy()[0]?.id)
$('history').onclick=showHistory
$('aims').onclick=showAims
for(const ch of chapters)$('chapter').add(new Option(number(ch.index+1,2)+'　'+ch.title,String(ch.index)))
for(const id of ['chapter','query','proof'])$(id).addEventListener('input',()=>{current=0;render()})
document.addEventListener('keydown',event=>{
  if(popup.open||!$('rankings').hidden||event.target.matches('input,select,textarea'))return
  if(event.key==='Escape'&&document.body.classList.contains('inspect'))collapse()
  if((!compact.matches||document.body.classList.contains('inspect'))&&items.length){
    if(event.key==='ArrowRight')move(1)
    if(event.key==='ArrowLeft')move(-1)
  }
})
compact.addEventListener('change',()=>document.body.classList.remove('inspect'))
document.addEventListener('click',event=>{
  if(compact.matches&&document.body.classList.contains('inspect')&&event.target.isConnected&&!event.target.closest('#focus,.tile,dialog'))collapse()
})
render()

