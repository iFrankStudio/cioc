import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,key=v=>v.join(),excluded=new Set(train.map(key));
 function grid(lo,hi,step=1){const a=[];for(let x=lo;x<=hi;x+=step)for(let y=lo;y<=hi;y+=step)for(let z=lo;z<=hi;z+=step)if(!excluded.has(key([x,y,z])))a.push([x,y,z]);return a}
 // Fixed deterministic permutation based only on integer index, not target.
 function order(g,seed){let a=g.slice(),s=seed>>>0;for(let i=a.length-1;i>0;i--){s=(Math.imul(s,1664525)+1013904223)>>>0;let j=s%(i+1);[a[i],a[j]]=[a[j],a[i]]}return a}
 const near=order(grid(-3,3),0xC39007).slice(0,64),wide=order(grid(-8,8),0xC39008).slice(0,8),even=prior.arms.independent8;
 const probeKeys=new Set([...near,...wide,...even].map(key));
 const test=grid(-9,9).filter(v=>!probeKeys.has(key(v)));
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const candidates=[];for(let n=3;n<=5;n++)for(let k=0;k<6**n;k++)candidates.push(recipe(n,k));
 function f(r,v){let[a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>`${t.n}:${t.k}`));
 for(const [n,count,offset]of[[3,32,113],[4,48,701],[5,64,4601]]){let added=0;for(let i=0;added<count&&i<6**n;i++){let k=(i*173+offset)%6**n,id=`${n}:${k}`;if(ids.has(id))continue;ids.add(id);targets.push({split:"new",n,k});added++}if(added!==count)throw Error("target count")}
 for(let k=16;k<24;k++)targets.push({split:"new",n:0,k});
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y)][t.k]}
 const modes=["none","even8","wide8","near8","semantic256","semantic1024"],CAP=250000,rows=[];
 for(const t of targets){
  const truth=test.map(v=>target(t,v)),init=train.map(v=>[v,target(t,v)]);
  for(const mode of modes){
   let work=0,searchWork=0,selectionWork=0,verifyWork=0,scans=0,runnerScans=0,probes=0,falsified=0,discriminating=0,obs=init.slice(),picked=-1,cursor=0,runnerCursor=-1,used=new Set(),status="reject";
   const evalp=(i,v,phase)=>{let c=candidates[i].length;if(work+c>CAP)throw "BUDGET";work+=c;if(phase==="search")searchWork+=c;else if(phase==="select")selectionWork+=c;else verifyWork+=c;return f(candidates[i],v)};
   const match=(i,phase)=>obs.every(([v,y])=>evalp(i,v,phase)===y);
   const next=start=>{for(let i=start;i<candidates.length;i++){scans++;if(match(i,"search"))return i}return -1};
   const pool=mode==="even8"?even:mode==="wide8"?wide:near;
   try{
    picked=next(0);runnerCursor=picked+1;
    while(picked>=0&&mode!=="none"&&probes<8){
     let ix=-1;
     if(mode.startsWith("semantic")){
      let cap=Number(mode.slice(8));
      // Do not revisit runners already refuted or identical on every remaining
      // catalog point. A matched runner with a known separating point is used
      // once, then becomes ineligible if that observation refutes it.
      for(let inspected=0;runnerCursor<candidates.length&&inspected<cap;inspected++,runnerCursor++){
       const i=runnerCursor;runnerScans++;
       if(!match(i,"select"))continue;
       for(let j=0;j<pool.length;j++){if(used.has(j))continue;if(evalp(picked,pool[j],"select")!==evalp(i,pool[j],"select")){ix=j;break}}
       if(ix>=0){discriminating++;runnerCursor++;break}
      }
     }
     if(ix<0){while(cursor<pool.length&&used.has(cursor))cursor++;if(cursor<pool.length)ix=cursor++}
     if(ix<0)break;
     used.add(ix);const v=pool[ix],label=target(t,v);probes++;obs.push([v,label]);
     if(evalp(picked,v,"verify")!==label){falsified++;picked=next(picked+1);runnerCursor=picked+1}
    }
    status=picked<0?"reject":"accept";
   }catch(e){if(e!=="BUDGET")throw e;status="budget"}
   let errors=null;if(status==="accept"){errors=0;for(let i=0;i<test.length;i++)errors+=+(f(candidates[picked],test[i])!==truth[i]);if(!obs.every(([v,y])=>f(candidates[picked],v)===y))throw Error("inconsistent accept")}
   if(work!==searchWork+selectionWork+verifyWork||work>CAP)throw Error("cost");
   rows.push({...t,mode,status,picked,errors,work,searchWork,selectionWork,verifyWork,scans,runnerScans,probes,falsified,discriminating});
  }
 }
 const aggregate={};for(const r of rows){const a=(aggregate[r.split]??={})[r.mode]??={correct:0,wrong:0,reject:0,budget:0,inWrong:0,outWrong:0,work:0,searchWork:0,selectionWork:0,verifyWork:0,scans:0,runnerScans:0,probes:0,falsified:0,discriminating:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.status==="reject");a.budget+=+(r.status==="budget");a.inWrong+=+(r.n>0&&r.errors>0);a.outWrong+=+(r.n===0&&r.errors>0);for(const k of ["work","searchWork","selectionWork","verifyWork","scans","runnerScans","probes","falsified","discriminating"])a[k]+=r[k]}
 return {cap:CAP,train,near,wide,even,testCount:test.length,targets,aggregate,rows};
}
console.log(JSON.stringify(screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R6-GEOMETRIC-TRANSFER.json',import.meta.url),'utf8'))),null,2));
