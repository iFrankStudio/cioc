#!/usr/bin/env node
// C37-R0: discover a two-node arithmetic DAG from metered examples.
// Abstract operation model; MUL is not a native CL-0 instruction.
const assert=(x,m)=>{if(!x)throw Error(m)};
const modes=["interp","packed","construct","construct_off"];
const ops=[(a,b)=>a+b,(a,b)=>a-b,(a,b)=>a*b];
function rng(seed){let z=seed;return n=>{z=(Math.imul(z,1664525)+1013904223)>>>0;return Math.floor(z/4294967296*n)}}
function* candidates(){
 for(let o=0;o<3;o++)for(let x=0;x<3;x++)for(let y=0;y<3;y++)
 for(let p=0;p<3;p++)for(let u=0;u<4;u++)for(let v=0;v<4;v++)
 if(u===3||v===3)yield [o,x,y,p,u,v];
}
function targetEval(g,x){const r=[...x];r.push(ops[g[0]](r[g[1]],r[g[2]]));return ops[g[3]](r[g[4]],r[g[5]])}
function world(seed,horizon,tariff,initial){
 const rnd=rng(seed),all=[...candidates()],epochs=[];
 for(let e=0;e<4;e++){
  const g=all[rnd(all.length)],seen=new Set();
  const input=()=>{let x,k;do{x=Array.from({length:3},()=>rnd(25)-12);k=x.join(",")}while(seen.has(k));seen.add(k);return x};
  const train=Array.from({length:4},input),verify=Array.from({length:4},input),requests=Array.from({length:horizon},input);
  epochs.push({g,train,verify,requests});
 }
 return {seed,horizon,tariff,initial,epochs};
}
const STOP=Symbol("credit");
function run(s,mode){
 let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,completed=0,peak=0,attempts=0,learned=0,installs=0,dead=false;
 const ledger={},epochs=[],base=40,regs=5;let sample=[],recipe=[],graph=[];
 const pay=(k,n=1)=>{assert(n>=0&&Number.isInteger(n),"charge");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};
 const space=()=>{const used=base+regs+sample.length*4+recipe.length+graph.length*4;peak=Math.max(peak,used);assert(used<=88,"capacity")};
 const release=()=>{pay("release",sample.length*4+recipe.length+graph.length*4);sample=[];recipe=[];graph=[]};
 function evaluate(g,x,kind){
  const r=[...x];pay("input",3);
  for(let i=0;i<2;i++){
   const j=i*3, node=kind==="direct"?g[i]:g.slice(j,j+3);
   // Packed is an optimistic single descriptor read plus indirect selection.
   // Direct has explicit executable operand wiring, one dispatch per node.
   if(kind==="interp")pay("decode",3);
   if(kind==="packed")pay("decode",1);
   pay("dispatch");pay("alu");r.push(ops[node[0]](r[node[1]],r[node[2]]));
  }
  return r[4];
 }
 try{
 for(const e of s.epochs){
  release();let before=paid;const a0=attempts;
  // Environment target accessed solely via paid observations or external output validation.
  for(const x of [...e.train,...e.verify]){pay("observe",6);pay("sample_write",4);sample.push({x,y:targetEval(e.g,x)});space();}
  let found=false;
  for(const g of candidates()){
   attempts++;pay("enumerate",7);recipe=g;space();
   let valid=true;
   for(const v of sample){pay("sample_read",4);const out=evaluate(recipe,v.x,"packed");pay("compare");if(out!==v.y){valid=false;break;}}
   if(valid){found=true;break;}
  }
  assert(found,"target in grammar");learned++;
  pay("release",sample.length*4);sample=[];
  if(mode.startsWith("construct")){
   // Two task-specific nodes with opcode/operand fields, allocated in reusable
   // slots. No free compiler pass or free copy. No native deletion implied.
   for(let j=0;j<6;j+=3){pay("recipe_read",3);pay("emit",s.tariff);pay("field_write",4);graph.push(recipe.slice(j,j+3));space();}
   pay("activate");installs++;
   // Verify actual installed graph against fresh paid observations, matched
   // by all arms using their actual production engine.
  }
  function engine(x){return mode==="construct"?evaluate(graph,x,"direct"):evaluate(recipe,x,mode==="interp"?"interp":"packed")}
  // Independent post-install probe set: deterministic fixed points, not used
  // for selection. Refuse production if any check fails.
  let safe=true;
  for(const x of [[-13,2,7],[3,-14,5],[2,4,-15]]){pay("observe",6);const expected=targetEval(e.g,x);const value=engine(x);pay("compare");if(value!==expected)safe=false;}
  const setup=paid-before;let good=0,bad=0;
  for(const x of e.requests){
   pay("policy");if(!safe){pay("abstain");continue;}
   const y=engine(x);pay("publish");pay("feedback");
   if(y===targetEval(e.g,x)){correct++;good++;credit+=20;earned+=20;}else{wrong++;bad++;}
   completed++;
  }
  epochs.push({setup,attempts:attempts-a0,good,bad,safe,paid:paid-before,credit});
 }
 release();
 }catch(err){if(err!==STOP)throw err;dead=true}
 assert(credit===s.initial+earned-paid&&credit>=0,"ledger");
 assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,"sum");
 return {paid,credit,earned,correct,wrong,completed,peak,attempts,learned,installs,dead,ledger,epochs};
}
const scenarios=[];
for(const seed of [4201,4337,4481,4597,4723,4861,4999,5119])for(const h of [4,32,256])for(const tariff of [1,8])for(const initial of [8000,100000])scenarios.push(world(seed,h,tariff,initial));
const rows=scenarios.map(s=>{const arms=Object.fromEntries(modes.map(m=>[m,run(s,m)]));const ref=arms.packed,con=arms.construct,off=arms.construct_off;
 for(let i=0;i<Math.min(ref.epochs.length,con.epochs.length,off.epochs.length);i++){assert(ref.epochs[i].attempts===con.epochs[i].attempts&&ref.epochs[i].attempts===off.epochs[i].attempts,"shared search");assert(ref.epochs[i].safe===con.epochs[i].safe&&ref.epochs[i].safe===off.epochs[i].safe,"matched verification");}
 return {seed:s.seed,h:s.horizon,tariff:s.tariff,initial:s.initial,arms};
});
function agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===r.h*4).length,learned:rs.reduce((n,r)=>n+r.arms[m].learned,0),attempts:rs.reduce((n,r)=>n+r.arms[m].attempts,0),net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),peak:Math.max(...rs.map(r=>r.arms[m].peak))}]))}
const full=rows.filter(r=>modes.every(m=>!r.arms[m].dead&&r.arms[m].correct===4*r.h));
const summary={worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.reduce((n,r)=>n+r.h*4,0),all:agg(rows),full:full.length,fullAgg:agg(full),wins:{construct:full.filter(r=>r.arms.construct.paid<r.arms.packed.paid).length,packed:full.filter(r=>r.arms.construct.paid>r.arms.packed.paid).length,tie:full.filter(r=>r.arms.construct.paid===r.arms.packed.paid).length},groups:Object.fromEntries([4,32,256].map(h=>[h,agg(full.filter(r=>r.h===h))])),credit:Object.fromEntries([8000,100000].map(c=>[c,agg(rows.filter(r=>r.initial===c))]))};
const report={tier:"NON_NATIVE_TASK_DAG_DISCOVERY",summary,rows,scenarios};

console.log(JSON.stringify(report,null,2));
