import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,near=prior.near,excluded=new Set([...train,...near,...prior.wide,...prior.even].map(v=>v.join()));
 const test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)if(!excluded.has([a,x,y].join()))test.push([a,x,y]);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>t.n+":"+t.k));
 for(const[split,sets,stride]of[["freshR8",[[3,24,37],[4,32,317],[5,40,6173]],191],["freshR11",[[3,16,101],[4,32,599],[5,48,3157]],197],["freshR12",[[3,16,173],[4,32,983],[5,48,7019]],211]])for(const[n,count,offset]of sets){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*stride+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);targets.push({split,n,k});added++}if(added!==count)throw Error("cohort "+split+" "+n+" "+added)}
 const modes=[{id:"fixed8",k:1,fill:0},...[16,32,64,128,256].map(n=>({id:"fixed"+n,k:4,fill:n})),...["risk","feedback","both","placebo"].map(policy=>({id:policy,k:4,policy}))];
 const CAP=250000,rows=[];
 for(const t of targets){const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v));
 for(const mode of modes){
  let obs=init.slice(),used=new Set(),work=0,checks=0,scans=0,probes=0,disc=0,reset=0,cursor=0,status="reject",front=0,pool=[],peak=0,filterDrops=0,effort=0,highRounds=0,lowRounds=0,previousSignal=false,searchWork=0,selectionWork=0,verifyWork=0,policyChecks=0;
  function ev(i,v,phase){const c=candidates[i].length;if(work+c>CAP)throw "BUDGET";work+=c;checks++;if(phase==="search")searchWork+=c;else if(phase==="select")selectionWork+=c;else verifyWork+=c;return f(candidates[i],v)}
  function match(i){return obs.every(([v,y])=>ev(i,v,"search")===y)}
  function fill(limit,mandatory=false){let inspected=0;while(front<candidates.length&&pool.length<mode.k&&(inspected<limit||mandatory&&pool.length===0)){let i=front++;inspected++;scans++;if(match(i)){pool.push(i);peak=Math.max(peak,pool.length)}}}
  function choose(){if(pool.length<2)return -1;for(let k=0;k<near.length;k++){if(used.has(k))continue;let first=ev(pool[0],near[k],"select");for(let i=1;i<pool.length;i++)if(ev(pool[i],near[k],"select")!==first)return k}return -1}
  try{fill(0,true);
   while(pool.length&&probes<8){
    let allowance=mode.fill;
    if(mode.policy){
     let risky=false;if(mode.policy==="risk"||mode.policy==="both"){for(const d of candidates[pool[0]]){policyChecks++;if(d>=4){risky=true;break}}}
     const signal=mode.policy==="placebo"?probes%2===0:mode.policy==="risk"?risky:mode.policy==="feedback"?previousSignal:risky||previousSignal;
     allowance=signal?256:16;if(signal)highRounds++;else lowRounds++;
    }
    let oldFront=front;fill(allowance);effort+=front-oldFront;
    let ix=choose(),active=ix>=0;if(active)disc++;else{while(cursor<near.length&&used.has(cursor))cursor++;ix=cursor++}
    if(ix>=near.length)throw Error("catalog");
    let v=near[ix],label=target(t,v),old=pool[0];used.add(ix);obs.push([v,label]);probes++;
    let before=pool.length;pool=pool.filter(i=>ev(i,v,"verify")===label);filterDrops+=before-pool.length;const changed=pool[0]!==old;if(changed)reset++;previousSignal=changed||(active&&before>pool.length);
    if(!pool.length)fill(0,true);
   }
   status=pool.length?"accept":"reject";if(!pool.length&&front!==candidates.length)throw Error("false exhaustion");
  }catch(e){if(e!=="BUDGET")throw e;status="budget"}
  let errors=null;if(status==="accept"){if(!obs.every(([v,y])=>f(candidates[pool[0]],v)===y))throw Error("invalid");errors=test.reduce((s,v,i)=>s+ +(f(candidates[pool[0]],v)!==truth[i]),0)}
  if(work!==searchWork+selectionWork+verifyWork||scans!==front)throw Error("accounting");
  rows.push({...t,mode:mode.id,status,errors,work,checks,scans,probes,disc,reset,searchWork,selectionWork,verifyWork,peak,filterDrops,effort,highRounds,lowRounds,policyChecks});
 }}
 const aggregate={};for(const r of rows){let a=(aggregate[r.split]??={})[r.mode]??={correct:0,wrong:0,rejected:0,budget:0,work:0,checks:0,scans:0,probes:0,disc:0,reset:0,searchWork:0,selectionWork:0,verifyWork:0,peak:0,filterDrops:0,effort:0,highRounds:0,lowRounds:0,policyChecks:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.rejected+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of Object.keys(a).filter(k=>!["correct","wrong","rejected","budget","peak"].includes(k)))a[k]+=r[k];a.peak=Math.max(a.peak,r.peak)}
 const total={};for(const a of Object.values(aggregate))for(const [m,r]of Object.entries(a)){let x=total[m]??={};for(const[k,v]of Object.entries(r))x[k]=k==="peak"?Math.max(x[k]??0,v):(x[k]??0)+v}
 return{testCount:test.length,targets:targets.length,canonical:candidates.length,cap:CAP,aggregate,total,rows};
}
console.log(JSON.stringify(screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8'))),null,2));
