#!/usr/bin/env node
// C37-R8: isolate trust and local repair after induction. Preinstalled base model.
// Abstract paid operations, exact external oracle and one-bit external feedback.
const assert=(x,m)=>{if(!x)throw Error(m)};
const modes=["feedback_repair","global_probe","structured","robust","robust_exact","robust_off","robust_cooldown","robust_sparse","robust_sparse_off","oracle_direct"];
const regimes=["clean","persistent","global","regional","global_local","rare","quadrant","regional_local","alias","diagonal","moving_boundary"];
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
  delta=extra(reg,t,k,delta,keys);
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
   return base(a,b)+extra(reg,t,j,d,keys);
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

function extra(reg,t,k,d,keys){
 if(t<64||t>=192)return d;
 const x=k%4,y=Math.floor(k/4),q=(x>=2?1:0)+(y>=2?2:0);
 if(reg==="quadrant")return (t<128?[0,5,-3,8]:[4,-2,7,0])[q];
 if(reg==="regional_local")return (x>=2?5:0)+(keys.slice(0,2).includes(k)?3:0);
 if(reg==="diagonal")return x>=y?5:-3;
 if(reg==="moving_boundary")return x>=(t<128?1:3)?5:0;
 if(reg==="alias")return (x+y)%2===0?(x>=2?5:0):(x>=2?-7:4);
 return d;
}
function structure(s,mode){
 const off=mode==="structured_off",trigger=mode==="structured_trigger",full=mode==="structured_full";
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,done=0,dead=false,queries=0,peak=40,edits=0,attempts=0,installs=0,falseInstalls=0,failed=0,evictions=0,kind=0,values=[0],lastKey=-1,lastT=-100;
 const bank=[],samples=[],candidate=[],ledger={},types=[0,0,0,0];
 const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,"cost");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const space=()=>{const n=40+1+values.length+(trigger?2:0)+bank.length*3+samples.length*2+candidate.length;peak=Math.max(peak,n);assert(n<=96,"storage "+n)};
 function evalBase(k){pay("input",2);pay("alu",4);return base(k%4-2,Math.floor(k/4)-2)}
 function q(k){return (k%4>=2?1:0)+(k>=8?2:0)}
 function which(type,k){if(type===0)return 0;if(type===1)return k%4>=2?1:0;if(type===2)return k>=8?1:0;return q(k)}
 function residual(k){pay("kind_read");pay("dispatch");if(kind!==0)pay("region_test",kind===3?3:1);pay("model_read");return values[which(kind,k)]}
 function observe(r,k){pay("query",s.price);queries++;const b=evalBase(k);pay("alu");return r.oracle[k]-b}
 function locate(k){pay("cache_policy");for(let i=0;i<bank.length;i++){pay("key_read");pay("compare");if(bank[i].key===k)return i}return -1}
 function local(k,d,i){pay("compare");if(i>=0){if(d===0){pay("release",3);bank.splice(i,1)}else{pay("cache_write");bank[i].d=d}edits++;return}
 if(d===0)return;if(bank.length===s.cap){pay("release",3);bank.shift();evictions++}pay("cache_write",3);bank.push({k,d});edits++;space()}
 function clearTemp(){pay("release",samples.length*2+candidate.length);samples.length=0;candidate.length=0}
 function sample(r,k){for(const a of samples){pay("sample_key_read");pay("compare");if(a.k===k){pay("sample_read");return a.d}}
 const d=observe(r,k);pay("sample_write",2);samples.push({k,d});space();return d}
 function diagnose(r,d){
 attempts++;pay("sample_write",2);samples.push({k:r.k,d});space();
 const a=[];for(const k of [0,2,8,10]){pay("anchor_key");a.push(sample(r,k));pay("candidate_write");candidate.push(a.at(-1));space()}
 // Choose the smallest representation compatible with 4 anchor observations.
 pay("compare",3);let type;
 if(a.every(v=>v===a[0]))type=0;
 else{pay("compare",2);if(a[0]===a[2]&&a[1]===a[3])type=1;else{pay("compare",2);type=a[0]===a[1]&&a[2]===a[3]?2:3}}
 // Reuse four slots as the compact proposed model, charge rewriting.
 const v=type===0?[a[0]]:type===1?a.slice(0,2):type===2?[a[0],a[2]]:a.slice();
 pay("candidate_read",4);pay("candidate_write",v.length);pay("release",4-v.length);candidate.splice(0,4,...v);
 function predict(k){pay("dispatch");if(type!==0)pay("region_test",type===3?3:1);pay("candidate_read");return candidate[which(type,k)]}
 pay("compare");let ok=predict(r.k)===d;
 if(ok)for(const k of full?Array.from({length:16},(_,i)=>i):[5,7,13,15]){pay("probe_key");const expected=sample(r,k);pay("compare");if(predict(k)!==expected){ok=false;break}}
 if(!ok){failed++;clearTemp();return false}
 // Observer evaluates proposed rule on every key at this instant, never
 // provides its score to the learner.
 if(Array.from({length:16},(_,k)=>r.oracle[k]-base(k%4-2,Math.floor(k/4)-2)!==candidate[which(type,k)]).some(Boolean))falseInstalls++;
 pay("kind_write");pay("release",values.length);pay("model_write",candidate.length);installs++;types[type]++;
 // Suppress only value/type change; still pay attempted replacement and clear exceptions.
 if(!off){kind=type;values=candidate.slice();space()}
 pay("release",bank.length*3);bank.length=0;clearTemp();return true;
 }
 try{
 pay("model_init",2+(trigger?2:0));space();
 for(let t=0;t<s.rows.length;t++){
 const r=s.rows[t];pay("policy");const b=evalBase(r.k),d0=residual(r.k);pay("alu");let pred=b+d0;
 const idx=locate(r.k);if(idx>=0){pay("cache_read");pay("alu");pred+=bank[idx].d}
 pay("publish_feedback",3);done++;
 if(pred===r.expected){correct++;credit+=20;earned+=20;continue}
 wrong++;pay("wrong_penalty",Math.min(s.penalty,credit));
 const d=observe(r,r.k);
 let doProbe=true;
 if(trigger){pay("trigger_read",2);pay("alu");pay("compare",2);doProbe=lastKey!==r.k&&t-lastT<=16;pay("trigger_write",2);lastKey=r.k;lastT=t;}
 // Trigger only when residual differs from structured prediction; stale local
 // exceptions can be removed without re-learning the broader structure.
 pay("compare");if(d!==d0&&doProbe&&diagnose(r,d))continue;
 pay("alu");local(r.k,d-d0,idx);
 }
 pay("release",1+values.length+(trigger?2:0)+bank.length*3);
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");
 return {credit,paid,correct,wrong,skip:0,done,dead,queries,peak,edits,attempts,installs,falseInstalls,failed,evictions,types,ledger};
}

function robust(s,mode){
 const sparse=mode.startsWith("robust_sparse"),exact=mode==="robust_exact",off=mode==="robust_off"||mode==="robust_sparse_off",cool=mode==="robust_cooldown"||sparse;
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,done=0,dead=false,queries=0,peak=40,attempts=0,installs=0,broadBad=0,compositeBad=0,failed=0,exceptions=0,evictions=0,kind=0,values=[0],last=-100,lastKey=-1,blockedUntil=0;
 const bank=[],samples=[],candidate=[],proposed=[],ledger={},types=[0,0,0,0];
 const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,"cost");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const space=()=>{const n=40+1+values.length+(cool?3:0)+bank.length*3+samples.length*2+candidate.length+proposed.length*3;peak=Math.max(peak,n);assert(n<=112,"storage "+n)};
 function evalBase(k){pay("input",2);pay("alu",4);return base(k%4-2,Math.floor(k/4)-2)}
 function which(type,k){return type===0?0:type===1?(k%4>=2?1:0):type===2?(k>=8?1:0):(k%4>=2?1:0)+(k>=8?2:0)}
 function evalResidual(type,vals,k){pay("kind_read");if(!sparse)pay("dispatch");if(type!==0)pay("region_test",type===3?3:1);pay("model_read");return vals[which(type,k)]}
 function observe(r,k,b){pay("query",s.price);queries++;if(b===undefined)b=evalBase(k);pay("alu");return r.oracle[k]-b}
 function locate(k){pay("cache_policy");for(let i=0;i<bank.length;i++){pay("key_read");pay("compare");if(bank[i].k===k)return i}return -1}
 function local(k,d,i){pay("compare");if(i>=0){if(d===0){pay("release",3);bank.splice(i,1)}else{pay("cache_write");bank[i].d=d}return}
 if(d===0)return;if(bank.length===s.cap){pay("release",3);bank.shift();evictions++}pay("cache_write",3);bank.push({k,d});space()}
 function clearTemp(){pay("release",samples.length*2+candidate.length+proposed.length*3);samples.length=0;candidate.length=0;proposed.length=0}
 function sample(r,k){for(const a of samples){pay("sample_key_read");pay("compare");if(a.k===k){pay("sample_read");return a.d}}
 const d=observe(r,k);pay("sample_write",2);samples.push({k,d});space();return d}
 function diagnose(r,d,t){
 attempts++;pay("sample_write",2);samples.push({k:r.k,d});space();
 // Rotate the within-quadrant order by an authored deterministic function
 // of offer counter and triggering key; not a free random oracle.
 pay("rotation",3);const rotation=(t+r.k)%4;
 function key(g,j){pay("probe_key",4);const z=(j+rotation)%4;return (g%2)*2+Math.floor(g/2)*8+(z%2)+Math.floor(z/2)*4}
 for(let g=0;g<4;g++){
  const a=sample(r,key(g,0)),b=sample(r,key(g,1));pay("compare");
  let v=a;
  if(a!==b){const c=sample(r,key(g,2));pay("compare",2);if(c===a)v=a;else if(c===b)v=b;else{failed++;clearTemp();return false}}
  pay("candidate_write");candidate.push(v);space();
 }
 pay("compare",3);let type;
 if(candidate.every(v=>v===candidate[0]))type=0;
 else{pay("compare",2);if(candidate[0]===candidate[2]&&candidate[1]===candidate[3])type=1;else{pay("compare",2);type=candidate[0]===candidate[1]&&candidate[2]===candidate[3]?2:3}}
 const v=type===0?[candidate[0]]:type===1?candidate.slice(0,2):type===2?[candidate[0],candidate[2]]:candidate.slice();
 pay("candidate_read",4);pay("candidate_write",v.length);pay("release",4-v.length);candidate.splice(0,4,...v);
 // Fourth coordinate is always held out of majority fit (unless trigger
 // itself; still an observation not used in fitting).
 for(let g=0;g<4;g++){pay("validation_policy");if(!sparse||g===which(3,r.k)||g===(which(3,r.k)+3)%4)sample(r,key(g,3));}
 let oldMiss=0,newMiss=0;
 for(const a of samples){
  pay("sample_read",2);const old=evalResidual(kind,values,a.k),p=evalResidual(type,candidate,a.k);
  pay("compare",2);if(old!==a.d)oldMiss++;
  if(p!==a.d){
   newMiss++;pay("compare");if(exact||newMiss>s.cap){failed++;clearTemp();return false}
   pay("alu");pay("exception_write",3);proposed.push({k:a.k,d:a.d-p});space();
  }
 }
 // Broad structure must explain at least two previously unexplained
 // observations, beyond what would be achieved by one isolated patch.
 pay("alu");pay("compare",2);
 if(oldMiss-newMiss<2){failed++;clearTemp();return false}
 // Audit complete current domain; never used to choose or reject candidates.
 const broad=k=>candidate[which(type,k)],composite=k=>broad(k)+(proposed.find(e=>e.k===k)?.d??0);
 if(r.oracle.some((y,k)=>y-base(k%4-2,Math.floor(k/4)-2)!==broad(k)))broadBad++;
 if(r.oracle.some((y,k)=>y-base(k%4-2,Math.floor(k/4)-2)!==composite(k)))compositeBad++;
 pay("kind_write");pay("release",values.length+bank.length*3);pay("model_write",candidate.length);pay("exception_write",proposed.length*3);
 installs++;types[type]++;exceptions+=proposed.length;
 if(!off){kind=type;values=candidate.slice();bank.splice(0,bank.length,...proposed.map(x=>({...x})));space()}
 else bank.length=0;
 clearTemp();return true;
 }
 try{
 pay("model_init",2+(cool?3:0));space();
 for(let t=0;t<s.rows.length;t++){
  const r=s.rows[t];pay("policy");const b=evalBase(r.k),d0=evalResidual(kind,values,r.k);pay("alu");let pred=b+d0;
  const idx=locate(r.k);if(idx>=0){pay("cache_read");pay("alu");pred+=bank[idx].d}
  pay("publish_feedback",3);done++;
  if(pred===r.expected){correct++;credit+=20;earned+=20;continue}
  wrong++;pay("wrong_penalty",Math.min(s.penalty,credit));const d=observe(r,r.k,b);
  let probe=true;
  if(cool){pay("trigger_read",3);pay("alu");pay("compare",3);probe=lastKey!==r.k&&t-last<=16&&t>=blockedUntil;pay("trigger_write",2);lastKey=r.k;last=t;}
  pay("compare");
  if(d!==d0&&probe){if(diagnose(r,d,t))continue;if(cool){pay("alu");pay("trigger_write");blockedUntil=t+(sparse?32:16)}}
  pay("alu");local(r.k,d-d0,idx);
 }
 pay("release",1+values.length+bank.length*3+(cool?3:0));
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");assert(done===correct+wrong,"exposure");
 return {credit,paid,correct,wrong,skip:0,done,dead,queries,peak,attempts,installs,broadBad,compositeBad,failed,exceptions,evictions,types,ledger};
}
const scenarios=[];
for(const seed of [13063,13177,13291,13411,13523,13633])for(const reg of regimes)for(const initial of [80,500])for(const price of [6,12,24])for(const cap of [2,4])for(const penalty of [0,8])scenarios.push({...scenario(seed,reg,initial,price,cap),penalty});
const rows=scenarios.map(s=>({seed:s.seed,reg:s.reg,initial:s.initial,price:s.price,cap:s.cap,penalty:s.penalty,arms:Object.fromEntries(modes.map(m=>[m,m.startsWith("robust")?robust(s,m):m==="structured"?structure(s,m):m==="global_probe"?adaptive(s,m):run(s,m)]))}));
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].done===256).length,strict:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===256&&r.arms[m].credit>=r.initial).length,net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),queries:rs.reduce((n,r)=>n+r.arms[m].queries,0),installs:rs.reduce((n,r)=>n+(r.arms[m].installs??0),0),broadBad:rs.reduce((n,r)=>n+(r.arms[m].broadBad??r.arms[m].falseInstalls??0),0),compositeBad:rs.reduce((n,r)=>n+(r.arms[m].compositeBad??r.arms[m].falseInstalls??0),0),attempts:rs.reduce((n,r)=>n+(r.arms[m].attempts??0),0),exceptions:rs.reduce((n,r)=>n+(r.arms[m].exceptions??0),0),peak:Math.max(...rs.map(r=>r.arms[m].peak))}]))}
const high=rows.filter(r=>r.initial===500&&r.price===6&&r.penalty===0);
const summary={worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.length*256,all:agg(rows),high:agg(high),groups:Object.fromEntries(regimes.map(k=>[k,agg(high.filter(r=>r.reg===k))])),price:Object.fromEntries([6,12,24].map(p=>[p,agg(rows.filter(r=>r.price===p))]))};
const report={tier:"NON_NATIVE_ROBUST_RESIDUAL_DECOMPOSITION",summary,rows};

console.log(JSON.stringify(report,null,2));
