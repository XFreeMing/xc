import test from 'node:test'
import assert from 'node:assert/strict'
import {badges, chapters, stages} from './catalog.mjs'
import {motifs, emblem} from './art/frame.mjs'
import {student, progress, setGoal, record, undo} from './progress.mjs'

test('每章十枚，图案、名称、文案及目标分别唯一',()=>{
  assert.equal(badges.length,100)
  assert.equal(chapters.length,10)
  for(const ch of chapters)assert.equal(badges.filter(b=>b.section===ch.index).length,10)
  for(const key of ['name','icon','words'])assert.equal(new Set(badges.map(b=>b[key])).size,100)
  assert.equal(new Set(Object.values(motifs)).size,100)
  assert.equal(new Set(badges.flatMap(b=>b.goals)).size,300)
  assert.equal(badges.filter(b=>b.source==='A').length,31)
  for(const b of badges){
    assert.ok(motifs[b.id]&&stages[b.rarity-1])
    assert.doesNotMatch(emblem(b),/undefined|NaN/)
    assert.ok(b.goals.every(goal=>goal.trim().length))
  }
})
test('最近五次单独计算，预先约定不自动变难',()=>{
  const p=student('甲')
  const goal=badges[7]
  const next=()=>progress(p,badges[8]).step
  setGoal(p,goal,0)
  assert.equal(next(),0)
  for(let i=0;i<5;i++){
    record(p,badges[i],next(),true,'本人的尝试'+i)
    assert.equal(next(),[0,0,1,1,2][i])
  }
  assert.equal(progress(p,goal).step,0)
  assert.equal(progress(p,badges[10]).step,0)
  assert.equal(progress(student('乙'),goal).total,0)
  record(p,goal,0,false,'还想再试')
  assert.equal(next(),1)
  assert.equal(progress(p,goal).total,5)
})
test('连续两次未达成放宽一档，撤回后回到原目标，最低档不会继续降',()=>{
  const p=student('甲')
  const b=badges[23]
  setGoal(p,b,2)
  const recordStep=(index,met=false)=>record(p,b,progress(p,b).step,met,'记录'+index)
  for(let i=0;i<6;i++){
    recordStep(i)
    assert.equal(progress(p,b).step,[2,1,1,0,0,0][i])
  }
  recordStep(6,true)
  assert.equal(progress(p,b).earned.note,'记录6')
  assert.throws(()=>recordStep(7,true))
  undo(p)
  assert.equal(progress(p,b).earned,undefined)
  assert.equal(progress(p,b).step,0)
  for(let i=0;i<5;i++)undo(p)
  assert.equal(progress(p,b).step,2)
  assert.equal(progress(p,b).plan.tries,1)
})
test('同一份证据不重复，另一枚达成不冲掉已约定的目标',()=>{
  const p=student('甲')
  setGoal(p,badges[2],1)
  assert.throws(()=>record(p,badges[2],1,true,'  '))
  record(p,badges[3],0,true,'先写下猜想')
  assert.throws(()=>record(p,badges[4],1,true,' 先写下猜想 '))
  assert.equal(progress(p,badges[2]).step,1)
  assert.equal(progress(p,badges[2]).pinned,true)
})
