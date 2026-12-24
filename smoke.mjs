import assert from 'node:assert/strict'
const base = process.env.BASE_URL || 'http://127.0.0.1:8787'
const seed = String(Date.now()).slice(-8)
function client(i) {
  let cookie = ''
  return async function send(op, fields={}, expected=200) {
    const res = await fetch(base+'/api/booking', {
      method:'POST', headers:{'Content-Type':'application/json',cookie},
      body: JSON.stringify({op,...(op==='login'?{phone:'79'+seed+i,name:'Тест Клиент',code:'0000'}:{}),...fields})
    })
    const setCookie = res.headers.get('set-cookie')
    if (setCookie && op !== 'logout') cookie = setCookie.split(';')[0]
    const v=await res.json()
    if(expected) assert.equal(res.status,expected,JSON.stringify(v).slice(0,200))
    if (op === 'login' && res.ok) {
      assert.match(setCookie, /HttpOnly/i)
      assert.equal(v.token, null)
    }
    if (op === 'logout' && res.ok) assert.match(setCookie, /Max-Age=0/i)
    return v
  }
}
const clients=[0,1,2,3].map(client)
const [admin,...users]=clients
await admin('login',{code:'1234'},400)
await admin('login',{role:'admin'})
await Promise.all(users.map(send=>send('login')))
const config={title:'Проверка',schedule:{1:{a:9,b:11,cap:1},2:{a:15,b:18,cap:2}}}
const cal=await admin('save',config)
await users[0]('save',{...config,role:'admin'},400)
await admin('save',{schedule:{}},400)
await admin('save',{schedule:{0:{a:11,b:11,cap:1}}},400)
assert.deepEqual(cal.c.schedule,config.schedule)
assert.equal(cal.slots.length,20)
for(const [ms,n,cap] of cal.slots){
 const dt=new Date(ms+10800000)
 const rule=config.schedule[dt.getUTCDay()]
 assert.equal(n,rule.cap)
 assert.equal(cap,rule.cap)
 assert.ok(dt.getUTCHours()>=rule.a && dt.getUTCHours()<rule.b)
}
const slot={c:cal.mine,t:cal.slots.find(t=>t[2]===2)[0]}
await admin('book',slot,400)
await users[0]('book',{...slot,t:slot.t-3600000},400)
const results=await Promise.all(users.map(send=>send('book',slot,0)))
const winners=results.map((r,i)=>r.items?.length?i:-1).filter(i=>i>=0)
assert.equal(winners.length,2)
const loser=users[results.findIndex(r=>r.error)]
const owner=users[winners[0]]
const {id}=results[winners[0]].items[0]
assert.equal((await owner('book',slot)).items.length,1)
assert.ok(Number.isInteger(id) && id > 0)
await loser('cancel',{id})
assert.equal((await owner('')).items.length,1)
const single={schedule:{2:{a:15,b:18,cap:1}}}
await admin('save',single,400)
await admin('save',{schedule:{1:config.schedule[1]}},400)
const afterConflict=await admin('',{c:'own'})
assert.deepEqual(afterConflict.c.schedule,config.schedule)
assert.equal(afterConflict.visits.length,2)
assert.deepEqual((await owner('',{c:cal.mine})).visits,[])
await admin('cancel',{id},400)
assert.equal((await owner('cancel',{id})).items.length,0)
assert.equal((await loser('book',slot)).items.length,1)
const other=client(4)
await other('login',{role:'admin'})
assert.deepEqual((await other('',{c:cal.mine})).visits,[])
const second=await other('save',single)
const next={c:second.mine,t:second.slots.at(-1)[0]}
assert.equal((await loser('book',next)).items.length,2)
await users[winners[1]]('book',next,400)
assert.equal((await admin('logout')).role, null)
assert.equal((await admin('')).role, null)
console.log('OK: login, logout, limits, concurrent writes, cancellation, ownership, multiple calendars, duplicate request')
