import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,near=prior.near,excluded=new Set([...train,...near,...prior.wide,...prior.even].map(v=>v.join()));
 const test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)if(!excluded.has([a,x,y].join()))test.push([a,x,y]);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const old=prior.targets.slice(),ids=new Set(old.map(t=>t.n+":"+t.k));
 for(const[split,sets,stride]of[["freshR8",[[3,24,37],[4,32,317],[5,40,6173]],191],["freshR11",[[3,16,101],[4,32,599],[5,48,3157]],197],["freshR12",[[3,16,173],[4,32,983],[5,48,7019]],211]])for(const[n,count,offset]of sets){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*stride+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);old.push({split,n,k});added++}if(added!==count)throw Error("cohort")}
 const fresh=[];for(const[n,count,offset]of[[3,8,13],[4,32,173],[5,56,5831]]){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*199+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);fresh.push({split:"freshR13",n,k});added++}if(added!==count)throw Error("fresh "+n)}
 function shuffle(a,seed){a=a.slice();for(let i=a.length-1;i>0;i--){seed=(Math.imul(seed,1664525)+1013904223)>>>0;let j=seed%(i+1);[a[i],a[j]]=[a[j],a[i]]}return a}
 const modes=["fixed16","fixed64","fixed256","risk","learn","shuffled","learnFrozen"],rows=[],summaries=[];
 for(const seed of [13,29,47])for(const mode of modes){
  let state=Array.from({length:7},()=>[[0,0],[0,0]]),trainRows=[];
  let taskCounter=0,high=0,learningUpdates=0,peakState=28;
  const sequence=[...shuffle(old,seed),...shuffle(fresh,seed+1)];
  for(const t of sequence){
   const phase=taskCounter<old.length?"train":"fresh";
   const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v));
   let obs=init.slice(),used=new Set(),work=0,checks=0,scans=0,probes=0,disc=0,reset=0,cursor=0,status="reject",front=0,pool=[],filterDrops=0,optional=0,features=[],action=0,policyOps=0,observed=0;
   function ev(i,v){const c=candidates[i].length;if(work+c>250000)throw "BUDGET";work+=c;checks++;return f(candidates[i],v)}
   function fill(limit,mandatory=false){let inspected=0;while(front<candidates.length&&pool.length<4&&(inspected<limit||mandatory&&pool.length===0)){let i=front++;inspected++;scans++;if(obs.every(([v,y])=>ev(i,v)===y))pool.push(i)}return inspected}
   function choose(){if(pool.length<2)return -1;for(let k=0;k<near.length;k++){if(used.has(k))continue;let first=ev(pool[0],near[k]);for(let i=1;i<pool.length;i++)if(ev(pool[i],near[k])!==first)return k}return -1}
   try{fill(0,true);
    if(pool.length){
     features=[...new Set(candidates[pool[0]])];if(!features.length)features=[6];
     if(mode==="shuffled")features=features.map(x=>(x+taskCounter%7)%7);
     if(mode==="fixed256")action=1;
     else if(mode==="risk")action=+(candidates[pool[0]].some(d=>d>=4));
     else if(["learn","shuffled","learnFrozen"].includes(mode)){
      if(taskCounter%4===0)action=(Math.floor(taskCounter/4)+seed)%2;
      else{let score=[0,0];for(const feature of features)for(let a=0;a<2;a++){const [n,y]=state[feature][a];score[a]+=Math.floor(1024*(y+1)/(n+8));policyOps+=1}action=+(score[1]-score[0]>16*features.length)}
     }
     high+=action;
    }
    const allowance=mode==="fixed64"?64:action?256:16;
    while(pool.length&&probes<8){
     optional+=fill(allowance);let ix=choose();if(ix>=0)disc++;else{while(cursor<near.length&&used.has(cursor))cursor++;ix=cursor++}
     let v=near[ix],label=target(t,v),old=pool[0];used.add(ix);obs.push([v,label]);probes++;
     let before=pool.length;pool=pool.filter(i=>ev(i,v)===label);filterDrops+=before-pool.length;if(pool[0]!==old){reset++;observed=1}
     if(!pool.length)fill(0,true);
    }
    status=pool.length?"accept":"reject";if(!pool.length&&front!==candidates.length)throw Error("false exhaustion");
   }catch(e){if(e!=="BUDGET")throw e;status="budget"}
   if(["learn","shuffled","learnFrozen"].includes(mode)&&features.length&&status!=="budget"&&(phase==="train"||mode!=="learnFrozen")){
    for(const feature of features){let cell=state[feature][action];cell[0]++;cell[1]+=observed;policyOps+=2;learningUpdates++}
   }
   let errors=null;if(status==="accept"){if(!obs.every(([v,y])=>f(candidates[pool[0]],v)===y))throw Error("invalid");errors=test.reduce((s,v,i)=>s+ +(f(candidates[pool[0]],v)!==truth[i]),0)}
   rows.push({...t,phase,seed,mode,status,errors,work,checks,scans,probes,disc,reset,optional,action,features,observed,policyOps});
   taskCounter++;if(taskCounter===old.length)trainRows=state.map(r=>r.map(c=>c.slice()));
  }
  summaries.push({seed,mode,high,learningUpdates,peakState,trained:trainRows,final:state});
 }
 const aggregate={};for(const r of rows){let a=(aggregate[r.phase]??={})[r.mode]??={correct:0,wrong:0,rejected:0,budget:0,work:0,checks:0,scans:0,probes:0,disc:0,reset:0,optional:0,high:0,policyOps:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.rejected+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of ["work","checks","scans","probes","disc","reset","optional","policyOps"])a[k]+=r[k];a.high+=r.action}
 return{old:old.length,fresh:fresh.length,testCount:test.length,aggregate,summaries,rows};
}
const r=screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8'))); if(process.argv.includes('--rows'))console.log(JSON.stringify(r));else{const {rows,...summary}=r;console.log(JSON.stringify(summary,null,2))}
