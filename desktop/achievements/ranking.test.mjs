import test from 'node:test'
import assert from 'node:assert/strict'
import {student,record,undo,setGoal} from './progress.mjs'
import {badges} from './catalog.mjs'
import {boards,rankBoard,rankDemo} from './ranking.mjs'

const now=+new Date(2027,0,1,11)
const date=(offset,hour=9)=>+new Date(2027,0,1+offset,hour)
const by=(id,people,period='today',time=now)=>rankBoard(people,boards.find(b=>b.id===id),period,time)
const log=(p,id,offset,met=true,step=0)=>record(p,badges[id-1],step,met,'私密评语'+p.events.length,date(offset))

test('六个成长榜和十个专项榜均有独立图案、规则和单位',()=>{
  assert.equal(boards.length,16)
  for(const key of ['id','name','icon'])assert.equal(new Set(boards.map(b=>b[key])).size,16)
  for(const b of boards)assert.ok(badges[b.icon-1]&&b.description&&b.rule&&b.unit)
  assert.deepEqual(boards.filter(b=>b.group==='专项').map(b=>b.section),[0,1,2,3,4,5,6,7,8,9])
})

test('上榜意愿、原始索引、示例隔离、并列排名、撤回和私密评语',()=>{
  const people=[student('示例',Array(10).fill('')),student('甲'),student('乙'),student('丙'),student('丁'),student('戊')]
  people[2].hideRank=true
  for(const [i,person] of people.entries()){
    if(i===4)continue
    log(person,81,0)
    if(i!==3)log(person,82,0)
    if(i===2)log(person,83,0)
  }
  const original=structuredClone(people)
  const result=by('section9',people)
  assert.deepEqual(result.map(x=>[x.index,x.rank,x.score]),[[1,1,2],[5,1,2],[3,3,1]])
  assert.ok(!JSON.stringify(result).includes('私密'))
  assert.deepEqual(original,people)
  undo(people[1])
  assert.deepEqual(by('section9',people).map(x=>[x.index,x.rank]),[[5,1],[1,2],[3,2]])
  people[2].hideRank=false
  assert.equal(by('section9',people)[0].index,2)
})

test('个人进步只比较相邻等长自然日，新加入的学生不默认从零开始',()=>{
  const a=student('甲'),b=student('乙')
  log(a,1,-1,false)
  log(a,1,0)
  log(a,2,0)
  log(b,4,0)
  log(a,3,1)
  assert.deepEqual(by('growth',[a,b]).map(x=>[x.index,x.score,x.ids]),[[0,2,[1,2]]])
  // 元旦即本月首日，周一至周五对比前五天。
  log(a,5,-10)
  log(a,6,-9)
  log(a,7,-4)
  log(a,8,-5)
  assert.equal(by('growth',[a],'week')[0].score,1)
  assert.equal(by('growth',[a],'month')[0].score,2)
  assert.deepEqual(by('growth',[a],'week')[0].ids,[7,1,2])
  assert.equal(by('growth',[a],'all')[0].score,2)
  undo(a)
  undo(a)
  assert.deepEqual(by('growth',[a],'week').map(x=>x.score),[1])
  log(a,9,-6)
  assert.deepEqual(by('growth',[a],'week'),[])
})

test('累计进步覆盖跨月的最佳连续两段七天，前段必须有尝试',()=>{
  const a=student('甲')
  log(a,21,-60)
  log(a,22,-59)
  assert.equal(by('growth',[a],'all').length,0)
  log(a,23,-34,false)
  log(a,23,-27)
  log(a,53,-24)
  log(a,51,-22)
  assert.equal(by('growth',[a],'all')[0].score,3)
})

test('跨期重试和是否提前约定独立；重复尝试不多计，同章只点亮一次',()=>{
  const a=student('甲')
  log(a,21,-1)
  log(a,22,-1,false)
  log(a,22,0,false)
  log(a,22,0)
  log(a,23,0)
  setGoal(a,badges[80],1)
  log(a,81,0,true,0)
  setGoal(a,badges[81],1)
  log(a,82,0,true,1)
  assert.deepEqual(by('comeback',[a])[0].ids,[22])
  assert.deepEqual(by('promise',[a])[0].ids,[22,82])
  assert.deepEqual(by('rising',[a])[0].ids,[81])
  assert.equal(by('breadth',[a])[0].score,2)
  assert.equal(by('effort',[a],'all')[0].score,2)
  assert.equal(by('effort',[a])[0].score,1)
})

test('本地日界、周一和月初。只尝试未获章也算努力，不公开该目标',()=>{
  const a=student('甲')
  const monday=+new Date(2026,2,9,8)
  for(const time of [new Date(2026,2,8,23,59),new Date(2026,2,9),new Date(2026,2,9,9)]){
    record(a,badges[18],0,false,String(time),+time)
  }
  assert.equal(by('effort',[a],'today',monday)[0].score,1)
  assert.equal(by('effort',[a],'week',monday)[0].score,1)
  assert.equal(by('effort',[a],'month',monday)[0].score,2)
  assert.deepEqual(by('effort',[a],'all',monday)[0].ids,[])
  assert.deepEqual(by('section2',[a],'all',monday),[])
})

test('演示不混入真实记录，任一周期都有示例，示例无重复获章和未来日期',()=>{
  for(const time of [now,+new Date(2026,2,9),+new Date(2028,1,29,22),+new Date(2027,11,31,15)]){
    const people=rankDemo(time)
    assert.ok(people.length>=8)
    for(const p of people){
      const ids=p.events.filter(e=>e.met).map(e=>e.id)
      assert.equal(new Set(ids).size,ids.length)
      assert.ok(p.events.every((e,i)=>e.time<=time&&(!i||e.time>=p.events[i-1].time)))
    }
    for(const b of boards)for(const period of ['today','week','month','all']){
      const entries=rankBoard(people,b,period,time)
      assert.ok(entries.length>=3,b.name+' '+period)
    }
  }
})
