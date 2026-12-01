#!/usr/bin/env node
// C37-R8: isolate trust and local repair after induction. Preinstalled base model.
// Abstract paid operations, exact external oracle and one-bit external feedback.
const assert=(x,m)=>{if(!x)throw Error(m)};
const modes=["unguarded","feedback_repair","confirm_local","global_probe","global_probe_off","confirm_general","oracle_direct"];
const regimes=["clean","persistent","transient","switch","global","rare","regional","global_local"];
function rng(seed){let z=seed>>>0;return n=>{z=(Math.imul(z,1664525)+1013904223)>>>0;return Math.floor(z/4294967296*n)}}
const base=(x,y)=>2*x-y+x*y;
function scenario(seed,reg,initial,price,cap){
 const rand=rng(seed),input=rng(seed^0x9e3779b9),keys=[];
 while(keys.length<6){const k=rand(16);if(!keys.includes(k))keys.push(k)}
 const rows=[];
 for(let t=0;t<256;t++){
  const k=input(16),x=k%4-2,y=Math.floor(k/4)-2;
  let delta=0;
  if(reg==="persistent"&&keys.slice(0,3).includes(k))delta=5;
  if(reg==="transient"&&t>=64&&t<128&&keys.slice(0,3).includes(k))delta=5;
  if(reg==="switch"&&keys.slice(t<128?0:3,t<128?3:6).includes(k))delta=t<128?5:-7;
  if(reg==="global"&&t>=64&&t<192)delta=t<128?5:-7;
  if(reg==="rare"&&t%31===17)delta=5;
  if(reg==="regional"&&x>=0&&t>=64&&t<192)delta=5;
  if(reg==="global_local"&&t>=64&&t<192)delta=(t<128?5:-7)+(keys.slice(0,3).includes(k)?3:0);
  rows.push({k,x,y,expected:base(x,y)+delta,delta});
  // Oracle for arbitrary diagnostic keys at this offer: environment only.
  // Does not advance the production schedule.
  rows[rows.length-1].oracle=Array.from({length:16},(_,j)=>{
   const a=j%4-2,b=Math.floor(j/4)-2;let d=0;
   if(reg==="persistent"&&keys.slice(0,3).includes(j))d=5;
   if(reg==="transient"&&t>=64&&t<128&&keys.slice(0,3).includes(j))d=5;
   if(reg==="switch"&&keys.slice(t<128?0:3,t<128?3:6).includes(j))d=t<128?5:-7;
   if(reg==="global"&&t>=64&&t<192)d=t<128?5:-7;
   if(reg==="rare"&&t%31===17&&j===k)d=5;
   if(reg==="regional"&&a>=0&&t>=64&&t<192)d=5;
   if(reg==="global_local"&&t>=64&&t<192)d=(t<128?5:-7)+(keys.slice(0,3).includes(j)?3:0);
   return base(a,b)+d;
  });
  assert(rows[rows.length-1].oracle[k]===rows[rows.length-1].expected,"oracle consistency");
 }
 return {seed,reg,initial,price,cap,rows};
}
const STOP=Symbol("liquidity");
function run(s,mode){
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,skip=0,done=0,dead=false,peak=40,queries=0,edits=0,evictions=0,gateMiss=0,postMiss=0,repairQueries=0,cacheHits=0,cooldown=0;
 const ledger={},bank=[],trace=[];
 const repair=["feedback_repair","repair_off","periodic_repair","risk_repair","gate_repair"].includes(mode);
 const pay=(k,n=1)=>{assert(n>=0&&Number.isSafeInteger(n),"cost");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const space=()=>{peak=Math.max(peak,40+bank.length*3+(mode==="risk_repair"?1:0));assert(peak<=40+s.cap*3+1,"storage")};
 const query=(r,post=false)=>{pay("query",s.price);queries++;if(post)repairQueries++;return r.expected};
 function locate(k){for(let i=0;i<bank.length;i++){pay("key_read");pay("compare");if(bank[i].key===k)return i}return -1}
 function learn(k,residual,idx){
  pay("repair_policy");
  if(idx>=0){
   pay("compare");if(residual===0){pay("release",3);bank.splice(idx,1);edits++;return}
   pay("cache_write");bank[idx].residual=residual;edits++;return;
  }
  pay("compare");if(residual===0)return;
  if(bank.length===s.cap){pay("release",3);bank.shift();evictions++}
  pay("cache_write",3);bank.push({key:k,residual});edits++;space();
 }
 function record(r,action,checked){
  // Observer counters only; avoid retaining full trace in large matrix.
  done++;
 }
 try{
 for(let t=0;t<s.rows.length;t++){
  const r=s.rows[t];pay("policy");
  let predicted,original,idx=-1,checked=false;
  if(mode==="oracle_direct"){predicted=query(r);checked=true}
  else{
   pay("input",2);pay("alu",4);original=base(r.x,r.y);predicted=original;
   if(repair){pay("cache_policy");idx=locate(r.k);if(idx>=0){pay("cache_read");pay("alu");cacheHits++;if(mode!=="repair_off")predicted+=bank[idx].residual}}
   let gate=mode==="gate_reject"||mode==="gate_repair";
   if(mode==="periodic_repair"){pay("schedule");gate=t%8===0}
   if(mode==="risk_repair"){pay("risk_read");pay("compare");pay("schedule");gate=cooldown>0||t%8===0;if(cooldown>0){pay("risk_write");cooldown--}}
   if(gate){
    const expected=query(r);checked=true;pay("compare");
    if(predicted!==expected){
     gateMiss++;pay("abstain");skip++;record(r,"pre_reject",true);
     if(repair){pay("alu");learn(r.k,expected-original,idx)}
     if(mode==="risk_repair"){pay("risk_write");cooldown=8}
     continue;
    }
   }
  }
  // Pay both publication and one-bit feedback before the external action.
  pay("publish_feedback",3);
  const ok=predicted===r.expected;
  if(ok){correct++;earned+=20;credit+=20;record(r,"correct",checked)}
  else{
   wrong++;postMiss++;pay("wrong_penalty",Math.min(s.penalty,credit));record(r,"wrong",checked);
   if(repair){
    // The external bit says incorrect, not the desired value. Obtain it
    // only through separately charged query, after the wrong publication.
    const expected=query(r,true);pay("alu");learn(r.k,expected-original,idx);
   }
   if(mode==="risk_repair"){pay("risk_write");cooldown=8}
  }
 }
 pay("release",bank.length*3+(mode==="risk_repair"?1:0));bank.length=0;
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"credit ledger");
 assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");
 assert(done===correct+wrong+skip,"publication accounting");
 assert(!["gate_reject","gate_repair","oracle_direct"].includes(mode)||wrong===0,"gate");
 return {credit,paid,earned,correct,wrong,skip,done,dead,peak,queries,edits,evictions,gateMiss,postMiss,repairQueries,cacheHits,ledger,trace};
}

function adaptive(s,mode){
 const general=mode!=="confirm_local",confirm=mode==="confirm_local"||mode==="confirm_general",off=mode==="global_probe_off";
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,done=0,dead=false,queries=0,edits=0,evictions=0,peak=40,global=0,globalEdits=0,globalAttempts=0,confirmed=0,discarded=0,probeQueries=0,penalties=0;
 const bank=[],ledger={};
 const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,"cost");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 // Penalty represents capped confiscation (not debt or a free resource source).
 function penalty(){const n=Math.min(s.penalty,credit);pay("wrong_penalty",n);penalties+=n;}
 const space=()=>{peak=Math.max(peak,40+(general?1:0)+bank.length*4);assert(peak<=40+1+s.cap*4,"capacity")};
 function query(r,key,diagnostic=false){pay("query",s.price);queries++;if(diagnostic)probeQueries++;return r.oracle[key]}
 function getBase(key){pay("input",2);pay("alu",4);return base(key%4-2,Math.floor(key/4)-2)}
 function locate(key){for(let i=0;i<bank.length;i++){pay("key_read");pay("compare");if(bank[i].key===key)return i}return -1}
 function drop(i){pay("release",4);bank.splice(i,1)}
 function reset(){pay("release",bank.length*4);bank.length=0}
 function put(key,d,i){
  pay("repair_policy");pay("compare");
  if(i>=0){const x=bank[i];pay("status_read");if(!x.active){
    pay("residual_read");pay("compare");
    if(x.d===d&&d!==0){pay("status_write");x.active=true;confirmed++;edits++;return}
    discarded++;if(d===0){drop(i);return}
   }
   if(d===0){drop(i);edits++;return}
   pay("record_write",2);x.d=d;x.active=!confirm;edits++;return;
  }
  if(d===0)return;
  if(bank.length===s.cap){drop(0);evictions++}
  pay("record_write",4);bank.push({key,d,active:!confirm});edits++;space();
 }
 function infer(r,d,idx){
  if(general){
   pay("global_read");pay("compare");
   if(d!==global){
    // Two fixed complementary diagnostic keys, distinct from triggering key.
    // A non-global residual can still alias all 3 checked keys.
    globalAttempts++;let match=true;
    for(const offset of [5,10]){
     pay("probe_key",2);const k=(r.k+offset)%16;
     const y=query(r,k,true),b=getBase(k);pay("alu");pay("compare");
     if(y-b!==d){match=false;break}
    }
    if(match){
     pay("global_write");globalEdits++;
     if(!off){global=d;reset();return}
     // Effect suppression still pays global write & clears local state.
     reset();return;
    }
   }
  }
  pay("alu");put(r.k,d-global,idx);
 }
 try{
  if(general)pay("global_init");
  space();
  for(const r of s.rows){
   pay("policy");const b=getBase(r.k);let predicted=b;
   if(general){pay("global_read");pay("alu");predicted+=global}
   pay("cache_policy");let idx=locate(r.k);
   if(idx>=0){
    const x=bank[idx];pay("status_read");
    if(x.active){pay("residual_read");pay("alu");predicted+=x.d}
    else{
     // Re-observe on a later occurrence before admitting a provisional repair.
     // Never uses the observed value to publish directly: check original
     // prediction, and if wrong abstain, then activate only confirmed residual.
     const y=query(r,r.k);pay("compare");
     if(predicted!==y){pay("abstain");done++;pay("alu");infer(r,y-b,idx);continue}
     pay("discard_policy");drop(idx);discarded++;idx=-1;
    }
   }
   pay("publish_feedback",3);done++;
   if(predicted===r.expected){correct++;earned+=20;credit+=20}
   else{wrong++;penalty();const y=query(r,r.k);pay("alu");infer(r,y-b,idx)}
  }
  reset();if(general)pay("release");
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");
 return {credit,paid,correct,wrong,skip:done-correct-wrong,done,dead,peak,queries,edits,evictions,globalEdits,globalAttempts,confirmed,discarded,probeQueries,penalties,ledger};
}
const scenarios=[];
for(const seed of [11681,11801,11923,12037,12157,12269])for(const reg of regimes)for(const initial of [80,500])for(const price of [6,12,24])for(const cap of [2,4])for(const penalty of [0,8])scenarios.push({...scenario(seed,reg,initial,price,cap),penalty});
const rows=scenarios.map(s=>({seed:s.seed,reg:s.reg,initial:s.initial,price:s.price,cap:s.cap,penalty:s.penalty,arms:Object.fromEntries(modes.map(m=>[m,["unguarded","feedback_repair","oracle_direct"].includes(m)?run(s,m):adaptive(s,m)]))}));
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),skip:rs.reduce((n,r)=>n+r.arms[m].skip,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].done===256).length,strict:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===256&&r.arms[m].credit>=r.initial).length,net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),queries:rs.reduce((n,r)=>n+r.arms[m].queries,0),globalEdits:rs.reduce((n,r)=>n+(r.arms[m].globalEdits??0),0),confirmed:rs.reduce((n,r)=>n+(r.arms[m].confirmed??0),0),discarded:rs.reduce((n,r)=>n+(r.arms[m].discarded??0),0),peak:Math.max(...rs.map(r=>r.arms[m].peak))}]))}
const high=rows.filter(r=>r.initial===500&&r.price===6&&r.penalty===0);
const summary={worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.length*256,all:agg(rows),high:agg(high),groups:Object.fromEntries(regimes.map(k=>[k,agg(high.filter(r=>r.reg===k))])),penalty:Object.fromEntries([0,8].map(p=>[p,agg(rows.filter(r=>r.penalty===p))]))};
const report={tier:"NON_NATIVE_PROVISIONAL_GENERAL_REPAIR",summary,rows:rows.map(r=>({...r,arms:Object.fromEntries(Object.entries(r.arms).map(([m,a])=>[m,{...a,trace:undefined}]))}))};

console.log(JSON.stringify(report,null,2));
