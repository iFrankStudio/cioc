import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,key=v=>v.join(),blocked=new Set(train.map(key));
 function shuffle(a,seed){a=a.slice();for(let i=a.length-1;i>0;i--){seed=(Math.imul(seed,1664525)+1013904223)>>>0;let j=seed%(i+1);[a[i],a[j]]=[a[j],a[i]]}return a}
 const columns=shuffle(Array.from({length:81},(_,i)=>[Math.floor(i/9)-4,i%9-4]),0xC3916);
 const catalog=columns.flatMap(([x,y])=>Array.from({length:9},(_,i)=>[i-4,x,y])).filter(v=>!blocked.has(key(v)));
 const allBlocked=new Set([...train,...catalog,...prior.near,...prior.wide,...prior.even].map(key));
 const test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++){let v=[a,x,y];if(!allBlocked.has(key(v)))test.push(v)}
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y),a+x*y>0?1:0,a===x+y?1:0,a+Math.abs(x),a<y?x:a,x*y-a,a%3,a+x===y?0:a,Math.min(a+x,a-y)][t.k]}
 // Derive a column profile by evaluating the prefix at a=0, then the
 // suffix at both binary values. Strict comparisons determine the integer cut.
 function profile(p,x,y,c){let j=0,b=0;for(;j<p.length;j++){c.inspect++;let d=p[j];if(d>=4)break;b=f([d],[b,x,y]);c.primitive++}
  if(j===p.length)return{linear:true,b};
  let cut=x-b+(p[j]===5?1:0);c.primitive+=1+(p[j]===5?1:0);
  const tail=p.slice(j+1),lo=f(tail,[p[j]===4?1:0,x,y]),hi=f(tail,[p[j]===4?0:1,x,y]);c.primitive+=2*tail.length;
  return{linear:false,cut,lo,hi};
 }
 function value(p,a,c){c.primitive++;return p.linear?a+p.b:a<p.cut?p.lo:p.hi}
 const count=()=>({primitive:0,inspect:0,eligibility:0,comparisons:0,segments:0,columns:0});
 function witness(left,right,limit,used,structural,c){
  for(let i=0;i<limit;i++){let[x,y]=columns[i];c.columns++;
   if(!structural){for(let a=-4;a<=4;a++){let v=[a,x,y],k=key(v);c.eligibility++;if(blocked.has(k)||used.has(k))continue;c.primitive+=left.length+right.length;c.comparisons++;if(f(left,v)!==f(right,v))return v}continue}
   const p=profile(left,x,y,c),q=profile(right,x,y,c);
   const cuts=[-4,5];for(const z of [p,q]){c.comparisons+=2;if(!z.linear&&z.cut>-4&&z.cut<5)cuts.push(z.cut)}
   // At most two interior cuts. One comparison orders them; equal cuts
   // produce an empty interval. No global sort or constraint solver.
   if(cuts.length===4){c.comparisons++;if(cuts[2]>cuts[3])[cuts[2],cuts[3]]=[cuts[3],cuts[2]]}
   const ends=[-4,...cuts.slice(2),5];
   for(let j=0;j+1<ends.length;j++){c.segments++;let checked=0;for(let a=ends[j];a<ends[j+1];a++){let v=[a,x,y],k=key(v);c.eligibility++;if(blocked.has(k)||used.has(k))continue;c.comparisons++;if(value(p,a,c)!==value(q,a,c))return v;
     // Equal slopes imply equality throughout this interval. Different
     // slopes imply at most one equality; next eligible integer is enough.
     checked++;if(p.linear===q.linear||checked===2)break;
   }}
  }return null;
 }
 const audit=[];for(let i=0;i<384;i++){const a=candidates[(i*137+29)%candidates.length],b=i%4===0?a:candidates[(i*191+7)%candidates.length],used=new Set(catalog.filter((_,j)=>(j+i)%13===0).map(key)),c=count(),d=count();let u=witness(a,b,81,used,false,c),v=witness(a,b,81,used,true,d);if(key(u??[])!==key(v??[]))throw Error("witness mismatch");audit.push({same:i%4===0,found:!!u,brute:c,structure:d})}
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>t.n+":"+t.k));
 for(const[split,sets,stride]of[["freshR8",[[3,24,37],[4,32,317],[5,40,6173]],191],["freshR11",[[3,16,101],[4,32,599],[5,48,3157]],197],["freshR12",[[3,16,173],[4,32,983],[5,48,7019]],211],["freshR13",[[3,8,13],[4,32,173],[5,56,5831]],199],["freshR14",[[3,8,97],[4,32,441],[5,56,1939]],193],["freshR15",[[3,8,149],[4,32,881],[5,56,4139]],223],["freshR16",[[3,8,57],[4,32,673],[5,56,4931]],227]])for(const[n,nwant,offset]of sets){let added=0;for(let i=0;i<6**n&&added<nwant;i++){let k=(i*stride+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);targets.push({split,n,k});added++}if(added!==nwant)throw Error("cohort "+split)}
 for(let k=24;k<32;k++)targets.push({split:"freshR16",n:0,k});
 const modes=[{id:"fixed",limit:0},{id:"brute16",limit:16},{id:"struct16",limit:16,structure:true},{id:"brute81",limit:81},{id:"struct81",limit:81,structure:true}],rows=[];
 const proxy=c=>c.primitive+c.inspect+c.eligibility+c.comparisons+c.segments+c.columns;
 for(const t of targets){const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v));
  for(const mode of modes){
   let obs=init.slice(),used=new Set(),work=0,front=0,pool=[],cursor=0,probes=0,disc=0,scans=0,status="reject",c=count(),pairs=0;
   function ev(i,v){work+=candidates[i].length;if(work>250000)throw "BUDGET";return f(candidates[i],v)}
   function fill(limit,mandatory=false){let n=0;while(front<candidates.length&&pool.length<4&&(n<limit||mandatory&&pool.length===0)){let i=front++;n++;scans++;if(obs.every(([v,y])=>ev(i,v)===y))pool.push(i)}}
   const history=[];
   try{fill(0,true);while(pool.length&&probes<8){fill(mode.limit?256:0);let v=null;if(mode.limit)for(let i=1;i<pool.length;i++){pairs++;v=witness(candidates[pool[0]],candidates[pool[i]],mode.limit,used,!!mode.structure,c);if(v){disc++;break}}
    if(!v){while(used.has(key(catalog[cursor])))cursor++;v=catalog[cursor++]}
    const label=target(t,v);used.add(key(v));obs.push([v,label]);history.push(v);probes++;pool=pool.filter(i=>ev(i,v)===label);if(!pool.length)fill(0,true)
   }status=pool.length?"accept":"reject";if(!pool.length&&front!==candidates.length)throw Error("exhaustion");
   }catch(e){if(e!=="BUDGET")throw e;status="budget"}
   let errors=null;if(status==="accept"){const p=candidates[pool[0]];if(!obs.every(([v,y])=>f(p,v)===y))throw Error("invalid");errors=test.reduce((s,v,i)=>s+ +(f(p,v)!==truth[i]),0)}
   rows.push({...t,mode:mode.id,status,errors,work,selection:c,proxy:proxy(c),scans,probes,disc,pairs,history,selected:pool[0]??-1});
  }
  let r=rows.slice(-5);for(const[i,j]of[[1,2],[3,4]])if(JSON.stringify([r[i].history,r[i].selected,r[i].status,r[i].errors,r[i].work])!==JSON.stringify([r[j].history,r[j].selected,r[j].status,r[j].errors,r[j].work]))throw Error("paired trajectory");
 }
 const agg={};for(const r of rows){let a=(agg[r.split==="freshR16"?"fresh":"prior"]??={})[r.mode]??={correct:0,wrong:0,reject:0,budget:0,work:0,proxy:0,selection:count(),scans:0,probes:0,disc:0,pairs:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of ["work","proxy","scans","probes","disc","pairs"])a[k]+=r[k];for(const k of Object.keys(a.selection))a.selection[k]+=r.selection[k]}
 const auditSummary={pairs:audit.length,found:audit.filter(r=>r.found).length,brute:count(),structure:count()};for(const r of audit)for(const m of ["brute","structure"])for(const k of Object.keys(r[m]))auditSummary[m][k]+=r[m][k];
 return{targets:targets.length,testCount:test.length,catalogCount:catalog.length,aggregate:agg,auditSummary,rows};
}
const r=screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8')));if(process.argv.includes('--rows'))console.log(JSON.stringify(r));else{const {rows,...summary}=r;console.log(JSON.stringify(summary,null,2))}
