import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,near=prior.near,key=v=>v.join(),excluded=new Set([...train,...near,...prior.wide,...prior.even].map(key));
 const test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)if(!excluded.has(key([a,x,y])))test.push([a,x,y]);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 function step(a,x,y,d){switch(d){case 0:return a+x;case 1:return a-x;case 2:return a+y;case 3:return a-y;case 4:return +(a<x);case 5:return +(x<a);default:throw Error("digit")}}
 function f(r,v){let[a,x,y]=v;for(const d of r)a=step(a,x,y,d);return a}
 function normal(r){let out=[],x=0,y=0;const flush=()=>{for(let i=0;i<Math.abs(x);i++)out.push(x>0?0:1);for(let i=0;i<Math.abs(y);i++)out.push(y>0?2:3);x=y=0};for(const d of r){if(d===0)x++;else if(d===1)x--;else if(d===2)y++;else if(d===3)y--;else{flush();out.push(d)}}flush();return out}
 const raw=[];for(let n=3;n<=5;n++)for(let k=0;k<6**n;k++)raw.push(recipe(n,k));
 // Preserve first occurrence in original enumeration: normalize syntax but do not reorder equivalent candidates.
 const canon=[],seen=new Set();for(const p of raw){const q=normal(p),k=key(q);if(!seen.has(k)){seen.add(k);canon.push(q)}}
 // Direct generation as a second implementation of the exact same normal-form family.
 const direct=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){const p=recipe(n,k);if(key(p)===key(normal(p)))direct.push(p)}
 if(direct.length!==canon.length||direct.some(p=>!seen.has(key(p))))throw Error("normal form coverage");
 // Check all 9288 rewrite pairs on a compact signed sample grid, not a proof over machine overflow.
 for(const p of raw){let q=normal(p);for(let a=-2;a<=2;a++)for(let x=-2;x<=2;x++)for(let y=-2;y<=2;y++)if(f(p,[a,x,y])!==f(q,[a,x,y]))throw Error("normal form error")}
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>`${t.n}:${t.k}`));
 for(const[n,count,offset]of[[3,24,37],[4,32,317],[5,40,6173]]){let added=0;for(let i=0;i<6**n&&added<count;i++){let k=(i*191+offset)%6**n,id=`${n}:${k}`;if(ids.has(id))continue;ids.add(id);targets.push({split:"fresh",n,k});added++}if(added!==count)throw Error("cohort")}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const modes=[["raw256",raw,256,false],["raw1024",raw,1024,false],["canon256",canon,256,false],["direct256",direct,256,false],["direct1024",direct,1024,false],["direct256cache",direct,256,true]];
 const CAP=250000,rows=[];
 for(const t of targets){
  const truth=test.map(v=>target(t,v)),init=train.map(v=>[v,target(t,v)]);
  for(const [mode,candidates,cap,cached] of modes){
   let work=0,overhead=0,search=0,selection=0,verification=0,scans=0,runnerScans=0,probes=0,falsified=0,discriminating=0,obs=init.slice(),picked=-1,cursor=0,runnerCursor=-1,used=new Set(),status="reject",hits=0;
   // Four rolling prefix stacks, one per first four initial records.
   // Each stack holds at most five digits and six accumulator values.
   const cache=Array.from({length:4},()=>({digits:[],vals:[]}));
   function evalp(i,v,phase,j=-1){
    const p=candidates[i];let start=0,a=v[0];
    if(cached&&j>=0&&j<4){const c=cache[j];while(start<p.length&&start<c.digits.length){overhead++;if(c.digits[start]!==p[start])break;start++}if(start>0){a=c.vals[start];hits+=start}overhead+=2;const n=p.length-start;if(work+n>CAP)throw "BUDGET";let vals=c.vals.slice(0,start+1);vals[0]=v[0];for(let k=start;k<p.length;k++){a=step(a,v[1],v[2],p[k]);vals[k+1]=a;overhead++}c.digits=p.slice();c.vals=vals;}
    else{if(work+p.length>CAP)throw "BUDGET";for(const d of p)a=step(a,v[1],v[2],d)}
    const n=p.length-start;work+=n;if(phase==="search")search+=n;else if(phase==="select")selection+=n;else verification+=n;return a
   }
   const match=(i,phase)=>obs.every(([v,y],j)=>evalp(i,v,phase,j)===y);
   const next=start=>{for(let i=start;i<candidates.length;i++){scans++;if(match(i,"search"))return i}return -1};
   try{picked=next(0);runnerCursor=picked+1;
    while(picked>=0&&probes<8){let ix=-1;
     for(let inspected=0;runnerCursor<candidates.length&&inspected<cap;inspected++,runnerCursor++){const i=runnerCursor;runnerScans++;if(!match(i,"select"))continue;for(let j=0;j<near.length;j++){if(used.has(j))continue;if(evalp(picked,near[j],"select")!==evalp(i,near[j],"select")){ix=j;break}}if(ix>=0){discriminating++;runnerCursor++;break}}
     if(ix<0){while(cursor<near.length&&used.has(cursor))cursor++;if(cursor<near.length)ix=cursor++}if(ix<0)break;
     used.add(ix);const v=near[ix],label=target(t,v);probes++;obs.push([v,label]);if(evalp(picked,v,"verify")!==label){falsified++;picked=next(picked+1);runnerCursor=picked+1}
    }status=picked<0?"reject":"accept";
   }catch(e){if(e!=="BUDGET")throw e;status="budget"}
   let errors=null;if(status==="accept"){errors=0;for(let i=0;i<test.length;i++)errors+=+(f(candidates[picked],test[i])!==truth[i]);if(!obs.every(([v,y])=>f(candidates[picked],v)===y))throw Error("inconsistent")}
   if(work!==search+selection+verification||work>CAP)throw Error("work");
   rows.push({...t,mode,status,selected:picked>=0?candidates[picked]:null,errors,work,overhead,search,selection,verification,scans,runnerScans,probes,falsified,discriminating,hits});
  }
 }
 const by={};for(const r of rows){let a=(by[r.split]??={})[r.mode]??={correct:0,wrong:0,reject:0,budget:0,work:0,overhead:0,scans:0,runnerScans:0,probes:0,falsified:0,discriminating:0,hits:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of ["work","overhead","scans","runnerScans","probes","falsified","discriminating","hits"])a[k]+=r[k]}
 // Cache exact path identity wherever neither arm is budget censored.
 for(let i=0;i<rows.length;i+=modes.length){const a=rows[i+3],b=rows[i+5];if(a.status!=="budget"&&b.status!=="budget"&&JSON.stringify([a.status,a.selected,a.errors,a.scans,a.runnerScans,a.probes])!==JSON.stringify([b.status,b.selected,b.errors,b.scans,b.runnerScans,b.probes]))throw Error("cache divergence")}
 return{rawSize:raw.length,normalSize:canon.length,cap:CAP,testCount:test.length,targets,aggregate:by,rows};
}
console.log(JSON.stringify(screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8'))),null,2));
