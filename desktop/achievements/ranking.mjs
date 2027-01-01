// 成长榜各自有一条可解释的统计规则，专项榜分别对应十个章节。
export const boards = [
  {
    id:'growth', name:'个人进步榜', icon:51, unit:'枚',
    description:'比上一次多走的一小步，也在这里发光。',
    rule:'从本期首日往前取同样天数。前段有尝试、本期多获章，按多出的枚数排名。',
    allRule:'比较历史上相邻的两段七天。前段有尝试，取后段比前段多获章的最大枚数。'
  },
  {
    id:'effort', name:'持续努力榜', icon:17, unit:'天',
    description:'今天又来试了一次，日历上便多了一束光。',
    rule:'按本期有实际尝试的天数排名。同一天只算一次，暂未达成也算，不要求连续。'
  },
  {
    id:'comeback', name:'越挫越勇榜', icon:20, unit:'枚',
    description:'你愿意再试的那一刻，故事就有了下文。',
    rule:'按本期重试后获得的勋章数排名。此前为同一枚章努力过就算，重试次数不叠加。'
  },
  {
    id:'breadth', name:'多面发展榜', icon:48, unit:'章',
    description:'你身上值得被看见的，远不止一种本领。',
    rule:'按本期获得勋章覆盖的不同章节数排名。同一章节只算一次。'
  },
  {
    id:'rising', name:'新星榜', icon:4, unit:'章',
    description:'第一次走进新领域，值得为你点一颗星。',
    rule:'按本期首次获得勋章的章节数排名。以前已点亮的章节不重复计入。'
  },
  {
    id:'promise', name:'一诺千金榜', icon:98, unit:'个',
    description:'曾经和自己约好的事，你一件件做到了。',
    rule:'按本期兑现的目标数排名。获章前已有同枚、同档约定，含上次尝试后保留的目标。'
  }
].map(board=>({...board, group:'成长', section:null})).concat([
  ['落笔启程','勇敢落笔榜',1,'你留下的第一个判断，就是出发的记号。'],
  ['逆风再起','逆风前行榜',14,'遇到拦路的题，你又找到了一条路。'],
  ['旧题新解','旧题攻克榜',24,'重逢那道旧题时，今天的你有了新办法。'],
  ['举一反三','触类旁通榜',40,'读懂一句，再把方法带去陌生的文章。'],
  ['字里行间','细读寻微榜',41,'这一句里的小线索，被你发现了。'],
  ['超越昨日','自我突破榜',60,'曾经的最好表现，今天又有了新一页。'],
  ['温故知新','温故知新榜',63,'隔了一段时间，你又接上了那条思路。'],
  ['自有章法','巧学善思榜',80,'你在摸索，也在找到适合自己的方法。'],
  ['同窗同行','同窗互助榜',81,'你给过的一句提示，或许正是同伴需要的那一点光。'],
  ['青春留印','青春留印榜',100,'高三这一页，留下了你亲手挑选的瞬间。']
].map(([title,name,icon,description],section)=>({
  id:'section'+(section+1),name,icon,description,group:'专项',section,unit:'枚',
  rule:'按本期获得的「'+title+'」勋章数排名。每枚只记一次，三档同等计数。'
})))

// 只把本地年月日映射到连续日序号，跨越夏令时也不会多算或少算一天。
function rankDay(time){
  const date=new Date(time)
  return Date.UTC(date.getFullYear(),date.getMonth(),date.getDate())/86400000
}

// 只提取计分字段。未达成的尝试可以留下日期，评语与未完成的目标不进入榜单。
function rankHistory(events,now){
  const days=new Set(), attempts=new Set(), received=new Set(), sections=new Set(), awards=[]
  const ordered=events.filter(e=>e.time<=now).sort((a,b)=>a.time-b.time)
  for(const event of ordered){
    const {id,time,met,before,step}=event
    if(!Number.isInteger(id)||id<1||id>100||received.has(id))continue
    const date=rankDay(time)
    if(!Number.isFinite(date))continue
    days.add(date)
    if(!met){attempts.add(id);continue}
    const section=Math.floor((id-1)/10)
    awards.push({id,date,section,first:!sections.has(section),retry:attempts.has(id),
      promised:before?.id===id&&before.step===step})
    received.add(id)
    sections.add(section)
  }
  return {days,awards}
}

function rankGrowth({days,awards},today,length){
  let best=null
  // 累计时只需比较后七天内至少获得过一枚章的区间，无须逐天扫描长期空档。
  const ends=new Set()
  if(length)ends.add(today)
  else for(const award of awards){
    for(let end=award.date;end<award.date+7&&end<=today;end++)ends.add(end)
  }
  const span=length||7
  for(const end of ends){
    const start=end-span+1
    let earlier=false
    for(let d=start-span;d<start;d++){
      if(days.has(d)){earlier=true;break}
    }
    if(!earlier)continue
    const ids=[]
    let prev=0
    for(const a of awards){
      if(a.date>end)break
      if(a.date>=start)ids.push(a.id)
      else if(a.date>=start-span)prev++
    }
    const score=ids.length-prev
    if(score>0&&score>=(best?.score??0)){
      const detail=(length?'前段 ':'最佳两周 ')+prev+' 枚 → '+ids.length+' 枚'
      best={score,detail,ids}
    }
  }
  return best
}

function rankResult(history,board,today,length){
  if(board.id==='growth')return rankGrowth(history,today,length)
  const start=length?today-length+1:-Infinity
  const earned=history.awards.filter(e=>e.date>=start)
  let selected=earned, detail='', score
  switch(board.id){
    case 'effort':
      score=[...history.days].filter(d=>d>=start).length
      detail='留下了 '+score+' 天的努力足迹'
      break
    case 'comeback':
      selected=earned.filter(e=>e.retry)
      detail='重新尝试，终于做到了'
      break
    case 'breadth':
      score=new Set(earned.map(e=>e.section)).size
      detail='在 '+score+' 个不同方向获得勋章'
      break
    case 'rising':
      selected=earned.filter(e=>e.first)
      detail='首次点亮 '+selected.length+' 个成长方向'
      break
    case 'promise':
      selected=earned.filter(e=>e.promised)
      detail='完成了 '+selected.length+' 个约定目标'
      break
    default:
      selected=earned.filter(e=>e.section===board.section)
      detail='收获 '+selected.length+' 枚本章勋章'
  }
  return {score:score??selected.length,detail,ids:selected.map(e=>e.id)}
}

export function rankBoard(persons,board,period,now=Date.now()){
  const date=new Date(now), today=rankDay(now)
  const length={today:1,week:(date.getDay()+6)%7+1,month:date.getDate(),all:0}[period]
  if(!Number.isInteger(length))throw Error('未知的统计周期')
  const results=[]
  persons.forEach((person,index)=>{
    if(person.seed!=null||person.hideRank===true)return
    const result=rankResult(rankHistory(person.events,now),board,today,length)
    if(result?.score>0)results.push({index,...result})
  })
  results.sort((a,b)=>b.score-a.score)
  results.forEach((entry,i)=>{
    entry.rank=i>0&&entry.score===results[i-1].score?results[i-1].rank:i+1
  })
  return results
}

// 独立的虚构班级，不修改本机学生、不依赖当前选中的个人示例。
export function rankDemo(now=Date.now()){
  const today=new Date(now)
  const names=['小满','闻溪','知夏','南星','晚晴','一川','月白','昭宁','向阳','阿澄',
    '远山','清和','小雨','江月','十安','书言','初禾','临风','夏至','秋实']
  return names.map((name,i)=>{
    const main=i%10
    const events=[], counts=Array(10).fill(0)
    const time=(age,hour)=>Math.min(+now,new Date(today.getFullYear(),today.getMonth(),today.getDate()-age,hour).getTime())
    const add=(section,age,hour=9,mode='direct')=>{
      const id=section*10+1+(counts[section]++ +i*3)%10
      const step=i%3
      const before=mode==='direct'?null:{id,step,tries:mode==='retry'?1:0}
      if(mode==='retry'){
        events.push({id,section,time:time(age+1,16),met:false,step,before:null})
      }
      events.push({id,section,time:time(age,hour),met:true,step,before})
    }
    // 每人各有较熟悉的方向，也有才开始尝试的新章。
    for(let n=0;n<4+i%5;n++){
      add((main+2+n%4)%10,58-6*n-i%4,9,n%3===0?'planned':'direct')
    }
    if(i%4!==3)add(main,9+i%3)
    if(i%4===2)add((main+1)%10,7)
    if(i%5!==4)add((main+2)%10,6,11,i%2?'planned':'retry')
    if(i%4<2)add(main,5)
    if(i%3!==1)add((main+3)%10,4,14,'retry')
    if(i%5<3)add((main+2)%10,3,9,'planned')
    if(i%3!==0)add((main+1)%10,2)
    if(i%4===1)add(main,1)
    if(i%4===2)add((main+3)%10,1)
    add(main,0,9,i%4<2?'retry':i%4===2?'planned':'direct')
    if(i<10)add(main,0,12,i%3===0?'planned':'direct')
    if(i%2===0||i>=10)add((main+7)%10,0,15,i%5===0?'retry':'direct')
    events.sort((a,b)=>a.time-b.time)
    return {name,seed:null,events,plans:{}}
  })
}
