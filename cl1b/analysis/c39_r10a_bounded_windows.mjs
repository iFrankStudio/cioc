import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,near=prior.near,excluded=new Set([...train,...near,...prior.wide,...prior.even].map(v=>v.join()));
 const test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)if(!excluded.has([a,x,y].join()))test.push([a,x,y]);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const modes=[{id:"fixed8",scan:0,look:0},{id:"local64x8",scan:64,look:8},{id:"local256x8",scan:256,look:8},{id:"local256x32",scan:256,look:32},{id:"local256x64",scan:256,look:64},{id:"local1024x64",scan:1024,look:64}];
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>t.n+":"+t.k));for(const[n,count,offset]of[[3,24,37],[4,32,317],[5,40,6173]]){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*191+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);targets.push({split:"freshR8",n,k});added++}if(added!==count)throw Error("cohort")}
 const CAP=250000,rows=[],pairs=[];
 for(const t of targets){const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v));
 for(const mode of modes){
  let obs=init.slice(),used=new Set(),work=0,checks=0,scans=0,runnerScans=0,probes=0,disc=0,reset=0,cursor=0,picked=-1,status="reject",runner=-1,searchWork=0,selectionWork=0,verifyWork=0;
  function ev(i,v,phase){const c=candidates[i].length;if(work+c>CAP)throw "BUDGET";work+=c;checks++;if(phase==="search")searchWork+=c;else if(phase==="select")selectionWork+=c;else verifyWork+=c;return f(candidates[i],v)}
  function match(i,phase){return obs.every(([v,y])=>ev(i,v,phase)===y)}
  function next(start){for(let i=start;i<candidates.length;i++){scans++;if(match(i,"search"))return i}return -1}
  try{picked=next(0);runner=picked+1;
   while(picked>=0&&probes<8){let ix=-1,challenger=-1;
    if(mode.scan){for(let n=0;n<mode.scan&&runner<candidates.length;n++,runner++){runnerScans++;if(!match(runner,"select"))continue;
      // Catalog window counts distinct unused inputs; rotating start follows paid probe count.
      let checked=0;for(let j=0;j<near.length&&checked<mode.look;j++){let k=(j+probes*mode.look)%near.length;if(used.has(k))continue;checked++;if(ev(picked,near[k],"select")!==ev(runner,near[k],"select")){ix=k;challenger=runner;break}}
      if(ix>=0){runner++;disc++;break}
    }}
    if(ix<0){while(cursor<near.length&&used.has(cursor))cursor++;ix=cursor++}
    if(ix>=near.length)throw Error("catalog");
    // Record a small native mechanism fixture, selected solely from initial observations;
    // first disagreement is NOT supplied as input to native comparison.
    if(mode.id==="local256x8"&&probes===0&&challenger>=0)pairs.push({n:t.n,k:t.k,split:t.split,left:candidates[picked],right:candidates[challenger],expectedIndex:ix});
    const v=near[ix],label=target(t,v);used.add(ix);obs.push([v,label]);probes++;
    if(ev(picked,v,"verify")!==label){reset++;picked=next(picked+1);runner=picked+1}
   }
   status=picked<0?"reject":"accept";
  }catch(e){if(e!=="BUDGET")throw e;status="budget"}
  let errors=null;if(status==="accept"){if(!obs.every(([v,y])=>f(candidates[picked],v)===y))throw Error("invalid");errors=test.reduce((s,v,i)=>s+ +(f(candidates[picked],v)!==truth[i]),0)}
  if(work!==searchWork+selectionWork+verifyWork)throw Error("accounting");
  rows.push({...t,mode:mode.id,status,errors,work,checks,scans,runnerScans,probes,disc,reset,searchWork,selectionWork,verifyWork});
 }}
 const agg={};for(const r of rows){let a=(agg[r.split]??={})[r.mode]??={correct:0,wrong:0,rejected:0,budget:0,work:0,checks:0,scans:0,runnerScans:0,probes:0,disc:0,reset:0,searchWork:0,selectionWork:0,verifyWork:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.rejected+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of ["work","checks","scans","runnerScans","probes","disc","reset","searchWork","selectionWork","verifyWork"])a[k]+=r[k]}
 return{testCount:test.length,targets:targets.length,canonical:candidates.length,cap:CAP,aggregate:agg,pairs,rows};
}
console.log(JSON.stringify(screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8'))),null,2));
