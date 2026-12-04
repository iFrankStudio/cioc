import {readFileSync} from 'node:fs';
function screen(prior){
 const train=prior.train,key=v=>v.join(),blocked=new Set(train.map(key));
 function shuffle(a,seed){a=a.slice();for(let i=a.length-1;i>0;i--){seed=(Math.imul(seed,1664525)+1013904223)>>>0;let j=seed%(i+1);[a[i],a[j]]=[a[j],a[i]]}return a}
 const columns=shuffle(Array.from({length:81},(_,i)=>[Math.floor(i/9)-4,i%9-4]),0xC3916),catalog=columns.flatMap(([x,y])=>Array.from({length:9},(_,i)=>[i-4,x,y])).filter(v=>!blocked.has(key(v)));
 const excluded=new Set([...train,...catalog,...prior.near,...prior.wide,...prior.even].map(key)),test=[];for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++){let v=[a,x,y];if(!excluded.has(key(v)))test.push(v)}
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const normal=p=>p.every((b,i)=>{if(!i)return true;let a=p[i-1];return !((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))});
 const candidates=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);if(normal(p))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a,a+x===0?y:a+x,a-x===1?x+y:a-y,a===y?0:1,x*y===0?a+1:a-1,Math.abs(a+x-y),a+y<2?x:a-y,x===y?x:a,Math.max(a+x,y),a+x*y>0?1:0,a===x+y?1:0,a+Math.abs(x),a<y?x:a,x*y-a,a%3,a+x===y?0:a,Math.min(a+x,a-y),a+x>y?x:y,a===0?x*y:a+x,a+2*y-x,Math.abs(a+y),a-x===y?1:-1,x*y+a*a,a<0?y:x,a%2?x:y][t.k]}
 const targets=prior.targets.slice(),ids=new Set(targets.map(t=>t.n+":"+t.k));
 for(const[split,sets,stride]of[["freshR8",[[3,24,37],[4,32,317],[5,40,6173]],191],["freshR11",[[3,16,101],[4,32,599],[5,48,3157]],197],["freshR12",[[3,16,173],[4,32,983],[5,48,7019]],211],["freshR13",[[3,8,13],[4,32,173],[5,56,5831]],199],["freshR14",[[3,8,97],[4,32,441],[5,56,1939]],193],["freshR15",[[3,8,149],[4,32,881],[5,56,4139]],223],["freshR16",[[3,8,57],[4,32,673],[5,56,4931]],227],["freshR19",[[3,8,191],[4,32,223],[5,56,6521]],229]])for(const[n,nwant,offset]of sets){let added=0;for(let i=0;i<6**n&&added<nwant;i++){let k=(i*stride+offset)%6**n,id=n+":"+k;if(ids.has(id))continue;ids.add(id);targets.push({split,n,k});added++}if(added!==nwant)throw Error("cohort "+split)}
 for(let k=24;k<40;k++)targets.push({split:k<32?"freshR16":"freshR19",n:0,k});
 const modes=["brute","structure","reuse","lazyReuse"],rows=[];
 // All modes share a 250k unit proxy cap covering search, witness, and model
 // management. Charge each modeled operation before it takes effect.
 for(const t of targets){const init=train.map(v=>[v,target(t,v)]),truth=test.map(v=>target(t,v));for(const mode of modes){
  let obs=init.slice(),used=new Set(),front=0,pool=[],cursor=0,probes=0,disc=0,status="reject",work=0,search=0,wit=0,build=0,manage=0,models=new Map(),hits=0,builds=0,evictions=0,peak=0,pairs=0,columnsSeen=0,history=[];
  function charge(n,phase){if(work+n>250000)throw "BUDGET";work+=n;if(phase==="search")search+=n;else if(phase==="wit")wit+=n;else if(phase==="build")build+=n;else manage+=n}
  function ev(i,v){charge(candidates[i].length+1,"search");return f(candidates[i],v)}
  function fill(limit,mandatory=false){let n=0;while(front<candidates.length&&pool.length<4&&(n<limit||mandatory&&pool.length===0)){charge(1,"search");let i=front++;n++;if(obs.every(([v,y])=>ev(i,v)===y))pool.push(i)}}
  function getModel(i){charge(1,"manage");if(models.has(i)){hits++;return models.get(i)}
   let p=candidates[i],split=p.length,cx=0,cy=0,kind=6;for(let j=0;j<p.length;j++){let d=p[j];charge(2,"build");if(d>=4){split=j;kind=d;break}if(d===0)cx++;if(d===1)cx--;if(d===2)cy++;if(d===3)cy--}
   let m={cx,cy,kind,split};charge(4,"build"); // four stored fields
   if(models.size>=4||!pool.includes(i))throw Error("model capacity");models.set(i,m);builds++;peak=Math.max(peak,models.size);return m;
  }
  function invalidate(){for(const i of models.keys()){charge(1,"manage");if(!pool.includes(i)){charge(4,"manage");models.delete(i);evictions++}}}
  function profile(i,x,y,reuse){let p=candidates[i],j=0,b=0,kind=6;
   if(reuse){let m=getModel(i);j=m.split;kind=m.kind;b=m.cx*x+m.cy*y;
    // No multiplication primitive: price repeated signed additions plus coefficient
    // and metadata accesses. This is an explicit proxy, not CIL instruction count.
    charge(5+Math.abs(m.cx)+Math.abs(m.cy),"wit");
   }else{for(;j<p.length;j++){charge(1,"wit");let d=p[j];if(d>=4){kind=d;break}charge(1,"wit");b=f([d],[b,x,y])}}
   if(kind===6)return{linear:true,b};
   charge(1+(kind===5?1:0)+2*(p.length-j-1),"wit");let tail=p.slice(j+1);return{linear:false,cut:x-b+(kind===5?1:0),lo:f(tail,[kind===4?1:0,x,y]),hi:f(tail,[kind===4?0:1,x,y])};
  }
  function eligible(v){charge(1,"wit");return !blocked.has(key(v))&&!used.has(key(v))}
  function direct(i,j,v){charge(candidates[i].length+candidates[j].length+1,"wit");return f(candidates[i],v)!==f(candidates[j],v)}
  function value(p,a){charge(1,"wit");return p.linear?a+p.b:a<p.cut?p.lo:p.hi}
  function witness(i,j){let sticky=false;for(const[x,y]of columns){charge(1,"wit");columnsSeen++;let start=-4;
    if(mode==="brute"){for(let a=-4;a<=4;a++){let v=[a,x,y];if(eligible(v)&&direct(i,j,v))return v}continue}
    if(mode==="lazyReuse"&&!sticky){for(;start<=4;start++){let v=[start,x,y];if(!eligible(v))continue;if(direct(i,j,v))return v;start++;sticky=true;break}if(start>4)continue}
    let p=profile(i,x,y,mode!=="structure"),q=profile(j,x,y,mode!=="structure"),cuts=[start,5];for(const z of[p,q]){charge(2,"wit");if(!z.linear&&z.cut>start&&z.cut<5)cuts.push(z.cut)}if(cuts.length===4){charge(1,"wit");if(cuts[2]>cuts[3])[cuts[2],cuts[3]]=[cuts[3],cuts[2]]}
    let ends=[start,...cuts.slice(2),5];for(let k=0;k+1<ends.length;k++){charge(1,"wit");let checked=0;for(let a=ends[k];a<ends[k+1];a++){let v=[a,x,y];if(!eligible(v))continue;charge(1,"wit");if(value(p,a)!==value(q,a))return v;if(p.linear===q.linear||++checked===2)break}}
   }return null}
  try{fill(0,true);while(pool.length&&probes<8){fill(256);let v=null;for(let j=1;j<pool.length;j++){pairs++;v=witness(pool[0],pool[j]);if(v){disc++;break}}if(!v){while(used.has(key(catalog[cursor])))cursor++;v=catalog[cursor++]}const label=target(t,v);used.add(key(v));obs.push([v,label]);probes++;history.push(v);pool=pool.filter(i=>ev(i,v)===label);if(mode==="reuse"||mode==="lazyReuse")invalidate();if(!pool.length)fill(0,true)}status=pool.length?"accept":"reject";if(!pool.length&&front!==candidates.length)throw Error("exhaustion");
  }catch(e){if(e!=="BUDGET")throw e;status="budget"}
  let errors=null;if(status==="accept"){const p=candidates[pool[0]];if(!obs.every(([v,y])=>f(p,v)===y))throw Error("invalid");errors=test.reduce((s,v,i)=>s+ +(f(p,v)!==truth[i]),0)}
  if(work!==search+wit+build+manage)throw Error("accounting");rows.push({...t,mode,status,errors,work,search,wit,build,manage,builds,hits,evictions,peak,pairs,columnsSeen,probes,disc,history,selected:pool[0]??-1});
 }let rs=rows.slice(-4).filter(r=>r.status!=="budget");if(rs.length>1)for(const r of rs.slice(1))if(JSON.stringify([r.history,r.selected,r.status,r.errors])!==JSON.stringify([rs[0].history,rs[0].selected,rs[0].status,rs[0].errors]))throw Error("trajectory")}
 const stats={};for(const r of rows){let a=(stats[r.split==="freshR19"?"fresh":"prior"]??={})[r.mode]??={correct:0,wrong:0,reject:0,budget:0,work:0,search:0,wit:0,build:0,manage:0,builds:0,hits:0,evictions:0,peak:0,pairs:0,columnsSeen:0,probes:0,disc:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.status==="reject");a.budget+=+(r.status==="budget");for(const k of Object.keys(a).filter(k=>!["correct","wrong","reject","budget","peak"].includes(k)))a[k]+=r[k];a.peak=Math.max(a.peak,r.peak)}
 return{targets:targets.length,testCount:test.length,catalogCount:catalog.length,stats,rows}
}
const r=screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R7-BOUNDED-SEMANTIC-SEARCH.json',import.meta.url),'utf8')));if(process.argv.includes('--rows'))console.log(JSON.stringify(r));else{const {rows,...summary}=r;console.log(JSON.stringify(summary,null,2))}
