#!/usr/bin/env node
// C37-R1: costed canonical enumeration, factorized search, and active elimination.
// Abstract operation model; bitset and MUL are not native CIL instructions.
const assert=(x,m)=>{if(!x)throw Error(m)};
const modes=["raw","canonical","factored","active","factored_construct","factored_fused"];
const ops=[(a,b)=>a+b,(a,b)=>a-b,(a,b)=>a*b];
function* grammar(canonical=false){
 for(let o=0;o<3;o++)for(let x=0;x<3;x++)for(let y=0;y<3;y++){
  if(canonical&&o!==1&&x>y)continue;
  for(let p=0;p<3;p++)for(let u=0;u<4;u++)for(let v=0;v<4;v++){
   if(u!==3&&v!==3)continue;if(canonical&&p!==1&&u>v)continue;
   yield [o,x,y,p,u,v];
  }
 }
}
const raw=[...grammar()],canon=[...grammar(true)];
assert(raw.length===567&&canon.length===315,"grammar");
function val(g,x){const r=[...x,ops[g[0]](x[g[1]],x[g[2]])];return ops[g[3]](r[g[4]],r[g[5]])}
function rng(seed){let z=seed>>>0;return n=>{z=(Math.imul(z,1664525)+1013904223)>>>0;return Math.floor(z/4294967296*n)}}
const checks=[[-13,2,7],[3,-14,5],[2,4,-15]];
const diagnostic=[[2,7,-11],[-5,3,13],[11,-7,2],[0,1,-1],[1,0,2],[-2,1,0],[3,5,7],[-7,-3,11]];
function world(seed,h,initial){
 const t=rng(seed),q=rng(seed^0x9e3779b9),prod=rng(seed^0x85ebca6b),epochs=[];
 for(let e=0;e<4;e++){
  const g=raw[t(raw.length)],seen=new Set([...diagnostic,...checks].map(x=>x.join(",")));
  const point=r=>{let x,k;do{x=Array.from({length:3},()=>r(25)-12);k=x.join(",")}while(seen.has(k));seen.add(k);return x};
  const train=Array.from({length:8},()=>point(q));
  // fixed 256 requests per epoch, sliced only after generation
  const requests=Array.from({length:256},()=>point(prod)).slice(0,h);
  epochs.push({g,train,requests});
 }
 return {seed,h,initial,epochs};
}
const STOP=Symbol("credit");
function run(s,mode){
 const ledger={},base=40,regs=5;
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,peak=0,attempts=0,observations=0,learned=0,dead=false,unsafe=0,installs=0;
 let sample=[],recipe=[],graph=[],cache=[],bits=[],witness=[];const epochs=[];
 const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,"charge");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const size=()=>base+regs+4*sample.length+recipe.length+graph.length*4+cache.length*2+bits.length+witness.length;
 const space=()=>{peak=Math.max(peak,size());assert(size()<=112,"capacity")};
 function clear(){pay("release",size()-base-regs);sample=[];recipe=[];graph=[];cache=[];bits=[];witness=[]}
 function observe(e,x){pay("observe",6);observations++;return val(e.g,x)}
 function keep(e,x){const y=observe(e,x);pay("sample_write",4);sample.push({x,y});space();return y}
 function evalPacked(g,x,decode=1){pay("input",3);const r=[...x];for(let j=0;j<6;j+=3){pay("decode",decode);pay("dispatch");pay("alu");r.push(ops[g[j]](r[g[j+1]],r[g[j+2]]))}return r[4]}
 function rawSearch(list){
  for(const g of list){pay("enumerate",7);attempts++;recipe=g.slice();space();let ok=true;
   for(const v of sample){pay("sample_read",4);const y=evalPacked(g,v.x);pay("compare");if(y!==v.y){ok=false;break}}
   if(ok)return true;
  }return false;
 }
 function factorSearch(){
  let first="";
  for(const g of canon){
   pay("enumerate",4);attempts++;recipe=g.slice();space();
   const key=g.slice(0,3).join(",");pay("group",1);
   if(first!==key){pay("release",cache.length*2);cache=[];first=key}
   let ok=true;
   for(let i=0;i<sample.length;i++){
    const v=sample[i];pay("sample_read",4);pay("cache_test");
    if(i>=cache.length){pay("decode");pay("dispatch");pay("alu");pay("cache_write",2);cache.push(ops[g[0]](v.x[g[1]],v.x[g[2]]));space();}
    pay("cache_read");pay("decode");pay("dispatch");pay("alu");
    const r=[...v.x,cache[i]];const y=ops[g[3]](r[g[4]],r[g[5]]);pay("compare");if(y!==v.y){ok=false;break}
   }
   if(ok){pay("release",cache.length*2);cache=[];return true}
  }return false;
 }
 function activeSearch(e){
  // One 32-bit cell per 32 candidate flags. Descriptors are reconstructed
  // from canonical grammar, not stored as a free candidate table in guest state.
  bits=Array.from({length:Math.ceil(canon.length/32)},()=>0xffffffff);
  pay("bit_init",bits.length);space();
  let alive=canon.length;
  const live=i=>{pay("bit_read");pay("bit_test");return (bits[i>>>5]>>>(i&31))&1};
  const drop=i=>{pay("bit_write",2);bits[i>>>5]&=~(1<<(i&31));alive--};
  let remaining=diagnostic.map((_,i)=>i); // charged mask of 8 candidate probes
  witness=[255];pay("probe_mask_write");space();
  for(let k=0;k<8;k++){
   let chosen=remaining[0];
   // Find at most four live hypotheses; choose a probe maximizing their
   // observed prediction diversity. Charge reconstruction and all comparisons.
   const heads=[];
   for(let i=0;i<canon.length&&heads.length<4;i++){if(live(i)){pay("enumerate",7);heads.push(i);pay("head_write");witness.push(i);space()}}
   if(heads.length===1&&k>=2){recipe=canon[heads[0]].slice();pay("enumerate",7);space();break;}
   let best=-1;
   for(const j of remaining){
    pay("probe_mask_read");const predictions=[];
    for(const i of heads){
     pay("head_read");pay("enumerate",7);const y=evalPacked(canon[i],diagnostic[j]);
     let distinct=true;for(const old of predictions){pay("compare");if(old===y){distinct=false;break}}
     if(distinct){pay("prediction_write");predictions.push(y);witness.push(y);space()}
    }
    pay("compare");if(predictions.length>best){best=predictions.length;chosen=j}
    pay("release",predictions.length);witness.length-=predictions.length;
   }
   pay("release",heads.length);witness.length-=heads.length;
   pay("probe_mask_write");remaining=remaining.filter(j=>j!==chosen);witness[0]&=~(1<<chosen);
   const x=diagnostic[chosen],y=observe(e,x);
   for(let i=0;i<canon.length;i++){if(!live(i))continue;attempts++;pay("enumerate",7);const actual=evalPacked(canon[i],x);pay("compare");if(actual!==y)drop(i)}
   assert(alive>0,"true candidate retained");
  }
  if(!recipe.length){for(let i=0;i<canon.length;i++){if(live(i)){pay("enumerate",7);recipe=canon[i].slice();space();break}}}
  pay("release",bits.length+witness.length);bits=[];witness=[];return recipe.length===6;
 }
 try{
 for(const e of s.epochs){
  clear();const before=paid,ob=observations,a0=attempts;
  let found;
  if(mode==="active")found=activeSearch(e);
  else{
   for(const x of e.train)keep(e,x);
   found=mode==="raw"?rawSearch(raw):mode==="canonical"?rawSearch(canon):factorSearch();
  }
  assert(found,"candidate");learned++;
  pay("release",sample.length*4);sample=[];
  if(mode==="factored_construct"){
   for(let j=0;j<6;j+=3){pay("recipe_read",3);pay("emit",2);pay("field_write",4);graph.push(recipe.slice(j,j+3));space()}
   pay("activate");installs++;
  }
  function engine(x){
   // zero-decode is deliberately optimistic sensitivity, not native claim
   if(mode==="factored_construct"){pay("input",3);const r=[...x];for(const n of graph){pay("dispatch");pay("alu");r.push(ops[n[0]](r[n[1]],r[n[2]]))}return r[4]}
   return evalPacked(recipe,x,mode==="factored_fused"?0:1);
  }
  let safe=true;for(const x of checks){const y=observe(e,x),a=engine(x);pay("compare");if(y!==a)safe=false}
  if(!safe)unsafe++;
  const setup=paid-before;let good=0,bad=0;
  for(const x of e.requests){pay("policy");if(!safe){pay("abstain");continue}const y=engine(x);pay("publish");pay("feedback");if(y===val(e.g,x)){correct++;good++;earned+=20;credit+=20}else{wrong++;bad++}}
  epochs.push({setup,observations:observations-ob,attempts:attempts-a0,good,bad,safe,credit});
 }
 clear();
 }catch(e){if(e!==STOP)throw e;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");
 assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"ledger sum");
 return {paid,earned,credit,correct,wrong,peak,attempts,observations,learned,dead,unsafe,installs,epochs,ledger};
}
const scenarios=[];
for(const seed of [5227,5351,5471,5591,5701,5821,5939,6067])for(const h of [4,32,256])for(const initial of [8000,100000])scenarios.push(world(seed,h,initial));
const rows=scenarios.map(s=>{const arms=Object.fromEntries(modes.map(m=>[m,run(s,m)]));const a=arms.factored;for(const m of ["factored_construct","factored_fused"]){const b=arms[m];for(let i=0;i<Math.min(a.epochs.length,b.epochs.length);i++){assert(a.epochs[i].attempts===b.epochs[i].attempts,"search match");assert(a.epochs[i].safe===b.epochs[i].safe,"verify match")}}return {seed:s.seed,h:s.h,initial:s.initial,arms}});
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===4*r.h).length,netPositive:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===4*r.h&&r.arms[m].credit>=r.initial).length,learned:rs.reduce((n,r)=>n+r.arms[m].learned,0),observations:rs.reduce((n,r)=>n+r.arms[m].observations,0),attempts:rs.reduce((n,r)=>n+r.arms[m].attempts,0),setup:rs.reduce((n,r)=>n+r.arms[m].epochs.reduce((a,e)=>a+e.setup,0),0),net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),peak:Math.max(...rs.map(r=>r.arms[m].peak)),unsafe:rs.reduce((n,r)=>n+r.arms[m].unsafe,0)}]))}
const full=rows.filter(r=>modes.every(m=>!r.arms[m].dead&&r.arms[m].correct===4*r.h));
const summary={worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.reduce((n,r)=>n+4*r.h,0),all:agg(rows),full:full.length,fullAgg:agg(full),high:agg(rows.filter(r=>r.initial===100000)),groups:Object.fromEntries([4,32,256].map(h=>[h,agg(rows.filter(r=>r.h===h&&r.initial===100000))]))};
const report={tier:"NON_NATIVE_COSTED_INDUCTION",summary,rows,scenarios};

console.log(JSON.stringify(report,null,2));
