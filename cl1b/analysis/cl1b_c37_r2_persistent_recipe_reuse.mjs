#!/usr/bin/env node
// C37-R2: persistent bounded FIFO memory, observer-only equivalence audit.
const assert=(x,m)=>{if(!x)throw Error(m)},modes=["reset","cache1","cache4","cache4_off"];
const ops=[(a,b)=>a+b,(a,b)=>a-b,(a,b)=>a*b],grammar=[];
for(let o=0;o<3;o++)for(let x=0;x<3;x++)for(let y=0;y<3;y++){
 if(o!==1&&x>y)continue;
 for(let p=0;p<3;p++)for(let u=0;u<4;u++)for(let v=0;v<4;v++){
 if(u!==3&&v!==3||p!==1&&u>v)continue;grammar.push([o,x,y,p,u,v]);}}
assert(grammar.length===315,"grammar");
function val(g,x){const r=[...x,ops[g[0]](x[g[1]],x[g[2]])];return ops[g[3]](r[g[4]],r[g[5]])}
// Polynomial degree in each variable <=4: five grid values per dimension
// suffice for exact equality. Never exposed to the learner.
function sig(g){const a=[];for(let x=-2;x<=2;x++)for(let y=-2;y<=2;y++)for(let z=-2;z<=2;z++)a.push(val(g,[x,y,z]));return a.join(",")}
const sigs=new Map(grammar.map(g=>[g.join(","),sig(g)])),distinct=[...new Map(grammar.map(g=>[sigs.get(g.join(",")),g])).values()];
function rng(seed){let z=seed>>>0;return n=>{z=(Math.imul(z,1664525)+1013904223)>>>0;return Math.floor(z/4294967296*n)}}
const checks=[[-13,2,7],[3,-14,5],[2,4,-15]];
function world(seed,reg,h,initial){
 const rnd=rng(seed),q=rng(seed^0x9e3779b9),prod=rng(seed^0x85ebca6b),epochs=[],pool=distinct.slice(),order=[];
 const pick=a=>a.splice(rnd(a.length),1)[0];
 if(reg==="related"){
  const groups=new Map();for(const g of grammar){const k=g.slice(0,3).join(","),s=sigs.get(g.join(","));if(!groups.has(k))groups.set(k,new Map());groups.get(k).set(s,g)}
  const eligible=[...groups.values()].filter(g=>g.size>=8),used=new Set();
  for(let half=0;half<2;half++){const gs=eligible.filter(g=>[...g.keys()].filter(k=>!used.has(k)).length>=8);assert(gs.length,"pool");const a=[...gs[rnd(gs.length)].entries()].filter(([k])=>!used.has(k));for(let i=0;i<8;i++){const [k,g]=pick(a);used.add(k);order.push(g)}}
 }else if(reg==="novel"){for(let i=0;i<16;i++)order.push(pick(pool))}
 else if(reg==="cycle3"||reg==="cycle6"){const k=reg==="cycle3"?3:6,a=Array.from({length:k},()=>pick(pool));for(let i=0;i<16;i++)order.push(a[i%k])}
 else {const a=Array.from({length:3},()=>pick(pool)),b=Array.from({length:3},()=>pick(pool));for(let i=0;i<16;i++)order.push(i<8?a[i%3]:b[(i-8)%3])}
 const prior=new Set();for(const g of order){const key=sigs.get(g.join(",")),repeat=prior.has(key);prior.add(key);const seen=new Set(checks.map(x=>x.join(",")));const point=r=>{let x,k;do{x=Array.from({length:3},()=>r(25)-12);k=x.join(",")}while(seen.has(k));seen.add(k);return x};const train=Array.from({length:8},()=>point(q)),requests=Array.from({length:128},()=>point(prod)).slice(0,h);epochs.push({g,key,repeat,train,requests})}
 return {seed,reg,h,initial,epochs};
}
const STOP=Symbol("credit");
function run(s,mode){
 const base=47,cap=136,slots=mode==="reset"?0:mode==="cache1"?1:4;
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,peak=0,attempts=0,observations=0,dead=false,hits=0,usedHits=0,falseHits=0,semanticErrors=0,evictions=0,learned=0;
 let sample=[],recipe=[],cache=[],memory=[],head=0;const epochs=[],ledger={};
 const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,"charge");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const size=()=>base+sample.length*4+recipe.length+cache.length*2+memory.length*7;
 const space=()=>{peak=Math.max(peak,size());assert(size()<=cap,"capacity")};
 function clear(){pay("release",size()-base-memory.length*7);sample=[];recipe=[];cache=[]}
 function observe(e,x){pay("observe",6);observations++;return val(e.g,x)}
 function evalPacked(g,x){pay("input",3);const r=[...x];for(let j=0;j<6;j+=3){pay("decode");pay("dispatch");pay("alu");r.push(ops[g[j]](r[g[j+1]],r[g[j+2]]))}return r[4]}
 function matches(g){for(const v of sample){pay("sample_read",4);const y=evalPacked(g,v.x);pay("compare");if(y!==v.y)return false}return true}
 function search(){let first="";for(const g of grammar){
  pay("enumerate",7);attempts++;recipe=g.slice();space();const k=g.slice(0,3).join(",");pay("group");
  if(first!==k){pay("release",cache.length*2);cache=[];first=k}
  let ok=true;for(let i=0;i<sample.length;i++){const v=sample[i];pay("sample_read",4);pay("cache_test");if(i>=cache.length){pay("decode");pay("dispatch");pay("alu");pay("cache_write",2);cache.push(ops[g[0]](v.x[g[1]],v.x[g[2]]));space()}
   pay("cache_read");pay("decode");pay("dispatch");pay("alu");const r=[...v.x,cache[i]],y=ops[g[3]](r[g[4]],r[g[5]]);pay("compare");if(y!==v.y){ok=false;break}}
  if(ok){pay("release",cache.length*2);cache=[];return}}
 throw Error("no candidate")}
 function store(){pay("memory_policy",2);if(memory.length<slots){pay("memory_write",7);memory.push(recipe.slice())}else{pay("memory_evict",7);pay("memory_write",7);memory[head]=recipe.slice();evictions++;pay("memory_policy",2);head=(head+1)%slots}space()}
 try{for(const e of s.epochs){
  clear();const before=paid,oldAttempts=attempts;
  for(const x of e.train){const y=observe(e,x);pay("sample_write",4);sample.push({x,y});space()}
  let hit=false;if(slots){pay("memory_policy");for(let i=0;i<memory.length;i++){pay("memory_read",7);recipe=memory[i].slice();space();if(matches(recipe)){hit=true;hits++;if(sigs.get(recipe.join(","))!==e.key)falseHits++;break}}}
  if(!hit||mode==="cache4_off")search();else usedHits++;
  learned++;pay("release",sample.length*4);sample=[];
  let safe=true;for(const x of checks){const y=observe(e,x),a=evalPacked(recipe,x);pay("compare");if(y!==a)safe=false}
  const semantic=sigs.get(recipe.join(","))===e.key;if(!semantic)semanticErrors++;
  if(slots&&!hit&&safe)store();
  const setup=paid-before;let good=0,bad=0;for(const x of e.requests){pay("policy");if(!safe){pay("abstain");continue}const y=evalPacked(recipe,x);pay("publish");pay("feedback");if(y===val(e.g,x)){correct++;good++;earned+=20;credit+=20}else{wrong++;bad++}}
  epochs.push({repeat:e.repeat,hit,used:hit&&mode!=="cache4_off",semantic,safe,setup,attempts:attempts-oldAttempts,good,bad,credit});
 }clear();pay("memory_release",memory.length*7);memory=[];
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");
 return {paid,earned,credit,correct,wrong,peak,attempts,observations,dead,hits,usedHits,falseHits,semanticErrors,evictions,learned,epochs,ledger};
}
const regimes=["cycle3","cycle6","novel","related","switch"],scenarios=[];
for(const seed of [6203,6337,6451,6571,6701,6823])for(const reg of regimes)for(const h of [16,128])for(const initial of [8000,100000])scenarios.push(world(seed,reg,h,initial));
const rows=scenarios.map(s=>({seed:s.seed,reg:s.reg,h:s.h,initial:s.initial,arms:Object.fromEntries(modes.map(m=>[m,run(s,m)]))}));
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h).length,netPositive:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h&&r.arms[m].credit>=r.initial).length,setup:rs.reduce((n,r)=>n+r.arms[m].epochs.reduce((a,e)=>a+e.setup,0),0),net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),peak:Math.max(...rs.map(r=>r.arms[m].peak)),attempts:rs.reduce((n,r)=>n+r.arms[m].attempts,0),hits:rs.reduce((n,r)=>n+r.arms[m].hits,0),falseHits:rs.reduce((n,r)=>n+r.arms[m].falseHits,0),semanticErrors:rs.reduce((n,r)=>n+r.arms[m].semanticErrors,0),evictions:rs.reduce((n,r)=>n+r.arms[m].evictions,0)}]))}
const high=rows.filter(r=>r.initial===100000),full=rows.filter(r=>modes.every(m=>!r.arms[m].dead&&r.arms[m].correct===16*r.h));
const summary={semanticFamilies:distinct.length,worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.reduce((n,r)=>n+16*r.h,0),all:agg(rows),high:agg(high),full:full.length,fullAgg:agg(full),groups:Object.fromEntries(regimes.map(k=>[k,agg(high.filter(r=>r.reg===k))])),low:agg(rows.filter(r=>r.initial===8000)),highLong:agg(high.filter(r=>r.h===128)),repeatNovel:Object.fromEntries(modes.map(m=>[m,[true,false].map(repeat=>{const e=high.flatMap(r=>r.arms[m].epochs).filter(e=>e.repeat===repeat);return {repeat,n:e.length,setup:e.reduce((n,x)=>n+x.setup,0),hits:e.filter(x=>x.hit).length,attempts:e.reduce((n,x)=>n+x.attempts,0)}})]))};
const report={tier:"NON_NATIVE_PERSISTENT_RECIPE_REUSE",summary,rows,scenarios};

console.log(JSON.stringify(report,null,2));
