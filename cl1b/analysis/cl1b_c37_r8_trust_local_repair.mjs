#!/usr/bin/env node
// C37-R8: isolate trust and local repair after induction. Preinstalled base model.
// Abstract paid operations, exact external oracle and one-bit external feedback.
const assert=(x,m)=>{if(!x)throw Error(m)};
const modes=["unguarded","feedback_repair","repair_off","periodic_repair","risk_repair","gate_reject","gate_repair","oracle_direct"];
const regimes=["clean","persistent","transient","switch","global","rare"];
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
  rows.push({k,x,y,expected:base(x,y)+delta,delta});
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
  trace.push({t:done,k:r.k,action,checked,credit,bank:bank.length,cooldown});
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
   wrong++;postMiss++;record(r,"wrong",checked);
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
const scenarios=[];
for(const seed of [10973,11087,11213,11329,11443,11579])for(const reg of regimes)for(const initial of [80,500])for(const price of [6,12,24])for(const cap of [2,4])scenarios.push(scenario(seed,reg,initial,price,cap));
const rows=scenarios.map(s=>({seed:s.seed,reg:s.reg,initial:s.initial,price:s.price,cap:s.cap,arms:Object.fromEntries(modes.map(m=>[m,run(s,m)]))}));
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),skip:rs.reduce((n,r)=>n+r.arms[m].skip,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].done===256).length,strict:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===256&&r.arms[m].credit>=r.initial).length,safe95:rs.filter(r=>!r.arms[m].dead&&r.arms[m].wrong===0&&r.arms[m].correct>=244&&r.arms[m].credit>=r.initial).length,net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),queries:rs.reduce((n,r)=>n+r.arms[m].queries,0),repairQueries:rs.reduce((n,r)=>n+r.arms[m].repairQueries,0),edits:rs.reduce((n,r)=>n+r.arms[m].edits,0),evictions:rs.reduce((n,r)=>n+r.arms[m].evictions,0),peak:Math.max(...rs.map(r=>r.arms[m].peak))}]))}
const high=rows.filter(r=>r.initial===500&&r.price===6),paired=rows.filter(r=>modes.every(m=>!r.arms[m].dead));
const summary={worlds:rows.length*modes.length,pairedScenarios:rows.length,offersPerArm:rows.length*256,all:agg(rows),highCheap:agg(high),allArmComplete:paired.length,groups:Object.fromEntries(regimes.map(k=>[k,agg(high.filter(r=>r.reg===k))])),price:Object.fromEntries([6,12,24].map(p=>[p,agg(rows.filter(r=>r.price===p))])),capacity:Object.fromEntries([2,4].map(c=>[c,agg(high.filter(r=>r.cap===c))]))};
const report={tier:"NON_NATIVE_TRUST_LOCAL_REPAIR",summary,rows,scenarios};

console.log(JSON.stringify(report,null,2));
