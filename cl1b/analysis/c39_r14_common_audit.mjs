import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,near=prior.near,key=v=>v.join(),excluded=new Set([...train,...near,...prior.wide,...prior.even].map(key));
 function shuffle(a,seed){a=a.slice();for(let i=a.length-1;i>0;i--){seed=(Math.imul(seed,1664525)+1013904223)>>>0;let j=seed%(i+1);[a[i],a[j]]=[a[j],a[i]]}return a}
 const grid=(lo,hi)=>{let out=[];for(let a=lo;a<=hi;a++)for(let x=lo;x<=hi;x++)for(let y=lo;y<=hi;y++){let v=[a,x,y];if(!excluded.has(key(v)))out.push(v)}return out};
 const audit=shuffle(grid(-4,4),0xC3914).slice(0,128);for(const v of audit)excluded.add(key(v));const test=grid(-9,9);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const old=prior.targets.slice(),ids=new Set(old.map(t=>t.n+":"+t.k)),fresh=[];
 for(const[split,sets,stride]of[["freshR8",[[3,24,37],[4,32,317],[5,40,6173]],191],["freshR11",[[3,16,101],[4,32,599],[5,48,3157]],197],["freshR12",[[3,16,173],[4,32,983],[5,48,7019]],211],["freshR13",[[3,8,13],[4,32,173],[5,56,5831]],199],["freshR14",[[3,8,97],[4,32,441],[5,56,1939]],193]])for(const[n,count,offset]of sets){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*stride+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);(split==="freshR14"?fresh:old).push({split,n,k});added++}if(added!==count)throw Error("cohort "+split)}
 const outcomes=[];
 for(const t of [...old,...fresh]){
  const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v)),auditTruth=audit.map(v=>target(t,v));
  let mask=-1;const arms=[];
  for(const allowance of [16,64,256]){
   let obs=init.slice(),used=new Set(),work=0,front=0,pool=[],cursor=0,probes=0,status="reject";
   function ev(i,v){const c=candidates[i].length;if(work+c>250000)throw "BUDGET";work+=c;return f(candidates[i],v)}
   function fill(limit,mandatory=false){let n=0;while(front<candidates.length&&pool.length<4&&(n<limit||mandatory&&pool.length===0)){let i=front++;n++;if(obs.every(([v,y])=>ev(i,v)===y))pool.push(i)}}
   function choose(){if(pool.length<2)return -1;for(let k=0;k<near.length;k++){if(used.has(k))continue;let first=ev(pool[0],near[k]);for(let i=1;i<pool.length;i++)if(ev(pool[i],near[k])!==first)return k}return -1}
   try{fill(0,true);let m=pool.length?candidates[pool[0]].reduce((s,d)=>s|(1<<d),0):-1;if(allowance===16)mask=m;else if(mask!==m)throw Error("context differs");
    while(pool.length&&probes<8){fill(allowance);let ix=choose();if(ix<0){while(used.has(cursor))cursor++;ix=cursor++}const v=near[ix],label=target(t,v);used.add(ix);obs.push([v,label]);probes++;pool=pool.filter(i=>ev(i,v)===label);if(!pool.length)fill(0,true)}
    status=pool.length?"accept":"reject";if(!pool.length&&front!==candidates.length)throw Error("exhaustion");
   }catch(e){if(e!=="BUDGET")throw e;status="budget"}
   let errors=null,auditErrors=null,auditWork=0;if(status==="accept"){const p=candidates[pool[0]];if(!obs.every(([v,y])=>f(p,v)===y))throw Error("inconsistent");errors=test.reduce((s,v,i)=>s+ +(f(p,v)!==truth[i]),0);auditErrors=audit.reduce((s,v,i)=>s+ +(f(p,v)!==auditTruth[i]),0);auditWork=p.length*audit.length}
   arms.push({allowance,status,work,auditWork,auditErrors,errors,probes});
  }
  outcomes.push({...t,mask,arms});
 }
 // Train randomized one-action samples only; all paired outcomes exist solely in experimental evaluator.
 // Loss units: any audit failure 1000, 1 unit per 1000 primitive operations. No assessment access in policy.
 const loss=r=>1000*+(r.auditErrors>0||r.status==="budget")+Math.floor((r.work+r.auditWork)/1000);
 const by={},states=[];
 function record(phase,mode,r){let a=(by[phase]??={})[mode]??={correct:0,wrong:0,reject:0,budget:0,auditWrong:0,auditMiss:0,work:0,auditWork:0,labels:0,high:0,loss:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.status==="reject");a.budget+=+(r.status==="budget");a.auditWrong+=+(r.auditErrors>0);a.auditMiss+=+(r.errors>0&&r.auditErrors===0);a.work+=r.work;a.auditWork+=r.auditWork;a.labels+=r.status==="accept"?128:0;a.high+=+(r.allowance===256);a.loss+=loss(r)}
 for(const seed of [13,29,47]){
  const calibration=shuffle(outcomes.slice(0,old.length),seed),transfer=shuffle(outcomes.slice(old.length),seed+1);
  // Each cell stores [count, sumLoss]; prior smoothing toward action-global mean.
  const state=Array.from({length:65},()=>[[0,0],[0,0]]),placebo=Array.from({length:65},()=>[[0,0],[0,0]]);
  const update=(s,m,a,l)=>{for(const k of [64,m]){s[k][a][0]++;s[k][a][1]+=l}};
  const choose=(s,m,global=false)=>{const mean=a=>{const [n,y]=s[64][a];return n?y/n:0};const score=a=>{if(global)return mean(a);const[n,y]=s[m][a];return(y+8*mean(a))/(n+8)};return +(score(1)<score(0))};
  for(let i=0;i<calibration.length;i++){const r=calibration[i],a=(i+seed)%2,chosen=r.arms[a*2];record("calibration","randomized",chosen);if(r.mask<0)continue;update(state,r.mask,a,loss(chosen));update(placebo,(r.mask+i)%64,a,loss(chosen))}
  const picks=transfer.map(r=>r.mask<0?0:choose(state,r.mask)),perm=shuffle(picks,seed+100);
  for(let i=0;i<transfer.length;i++){const r=transfer[i],m=r.mask;
   for(const [mode,ix] of [["fixed16",0],["fixed64",1],["fixed256",2],["risk",m>=0&&(m&48)?2:0],["learnMask",picks[i]*2],["learnGlobal",m<0?0:choose(state,m,true)*2],["rotatedMask",m<0?0:choose(placebo,(m+old.length+i)%64)*2],["matchedShuffle",perm[i]*2]])record("fresh",mode,r.arms[ix]);
  }
  states.push({seed,state,placebo,picks:picks.reduce((a,b)=>a+b,0)});
 }
 const pairStats={bothCorrect:0,highOnlyCorrect:0,lowOnlyCorrect:0,bothWrong:0,other:0};for(const r of outcomes.slice(old.length)){let a=r.arms[0],b=r.arms[2];if(a.status!=="accept"||b.status!=="accept")pairStats.other++;else if(!a.errors&&!b.errors)pairStats.bothCorrect++;else if(!b.errors)pairStats.highOnlyCorrect++;else if(!a.errors)pairStats.lowOnlyCorrect++;else pairStats.bothWrong++}
 return{old:old.length,fresh:fresh.length,audit,testCount:test.length,aggregate:by,pairStats,states,outcomes};
}
const r=screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8')));if(process.argv.includes('--rows'))console.log(JSON.stringify(r));else{const {outcomes,...summary}=r;console.log(JSON.stringify(summary,null,2))}
