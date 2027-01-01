// 只用学生本人的同章机会。老师核对过的“没轮到”不产生记录。
export function student(name, seed = null) {
  return { name, seed, events: [], plans: {} }
}

export function progress(person, badge) {
  const {id,section} = badge
  const earned = person.events.find(event => event.id === id && event.met)
  const history = person.events.filter(event => event.section === section)
  const sample = person.seed === null ? [] : Array.from(person.seed[section], x => x === '1')
  const attempts = [...sample, ...history.map(event => event.met)].slice(-5)
  const hits = attempts.filter(Boolean).length
  const recommended = hits === 5 ? 2 : hits >= 3 ? 1 : 0
  const plan = person.plans[section]
  const pinned = plan?.id === id
  const step = earned?.step ?? (pinned ? plan.step : recommended)
  return {earned, plan, pinned, recommended, step, hits, total:attempts.length}
}

export function setGoal(person, {id,section}, step) {
  if (!Number.isInteger(step) || step<0 || step>2) throw Error('请选择这次要试的一步')
  const prev = person.plans[section]
  if (prev?.id !== id || prev.step !== step) person.plans[section] = {id,step,tries:0}
}

// 达成与继续尝试都留存当时约定的条件，撤回时恢复上一份约定。
export function record(person, badge, step, met, note, time = Date.now()) {
  const {id,section} = badge
  note = note.trim()
  if (!note || note.length>100) throw Error('请用 1 至 100 个字写下这次的具体表现')
  if (progress(person,badge).earned) throw Error('这枚勋章已收藏')
  if (person.events.some(e=>e.note === note)) throw Error('这条记录已经用过了，请换一份新的证据')
  const before = person.plans[section] ?? null
  setGoal(person, badge, step)
  const plan = person.plans[section]
  person.events.push({id, section, step, met, note, time, before})
  if (met) {
    if (before && before.id !== id) person.plans[section] = before
    else delete person.plans[section]
  } else if (plan.tries + 1 >= 2) {
    person.plans[section] = {id,step:Math.max(0,step-1),tries:0,relaxed:true}
  } else person.plans[section] = {id,step,tries:plan.tries+1}
}

export function undo(person) {
  const last = person.events.pop()
  if (!last) return
  const plan = person.plans[last.section]
  if (plan && plan.id!==last.id) return
  if (last.before) person.plans[last.section] = last.before
  else delete person.plans[last.section]
}
