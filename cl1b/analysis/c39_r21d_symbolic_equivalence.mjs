import {readFileSync} from 'node:fs';
function screen(data){
 const [prior,r21,r20b,r20c]=data,train=r20c.train,key=v=>v.join(),candidates=[],cases=[],seen=new Set();
 for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);if(p.every((b,i)=>!i||!((p[i-1]===0&&b===1)||(p[i-1]===1&&b===0)||(p[i-1]===2&&b<4&&b!==2)||(p[i-1]===3&&b<4&&b!==3))))candidates.push(p)}
 for(const[d,arm,cohort]of[[r21,0,"R21b"],[r20b,1,"R20b transfer"],[r20c,1,"R20c transfer"]])for(const z of d.rows.filter(z=>z.arm===arm)){let p=d.recipes[z.i];if(seen.has(key(p)))continue;seen.add(key(p));cases.push({p,cohort,z})}
 function f(p,v){let[a,x,y]=v;for(let d of p)a=d===0?a+x:d===1?a-x:d===2?a+y:d===3?a-y:d===4?+(a<x):+(x<a);return a}
 function target(p,v){let[a,x,y]=v;switch(p[0]){case 6:return a+x*y;case 7:return Math.abs(a+x+y)%2;case 8:return a*x-y;case 9:return a===y?x:a;default:return f(p,v)}}
 const columns=[];for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)columns.push([x,y]);columns.sort((a,b)=>Math.max(...a.map(Math.abs))-Math.max(...b.map(Math.abs))||a[0]-b[0]||a[1]-b[1]);
 // A leaf is [a,x,y,c]; a branch is {t:[A,X,Y,b], yes,no}, test A*a+X*x+Y*y<=b.
 // Canonical positive first coefficient, integer gcd reduction; branch complement exact.
 function symbolic(p,charge){
  const leaf=c=>[0,0,0,c];
  const size=n=>Array.isArray(n)?5:5+size(n.yes)+size(n.no);
  const eq=(a,b)=>{charge(size(a)+size(b));return JSON.stringify(a)===JSON.stringify(b)};
  function node(t,yes,no){charge(1);return eq(yes,no)?yes:{t,yes,no}}
  function gcd(a,b){a=Math.abs(a);b=Math.abs(b);while(b){charge(1);[a,b]=[b,a%b]}return a}
  function compare(v,d,known){let c=[v[0],v[1]-1,v[2]],b=-1-v[3];charge(5);if(d===5){c=c.map(x=>-x);b=v[3]-1;charge(4)}
   let g=gcd(gcd(c[0],c[1]),c[2]);if(!g)return leaf(+(0<=b));
   c=c.map(x=>x/g);b=Math.floor(b/g);charge(4);let invert=c.find(x=>x!==0)<0;if(invert){c=c.map(x=>-x);b=-b-1;charge(4)}
   let t=[...c,b],k=t.join();charge(4);let y=leaf(+!invert),n=leaf(+invert);if(known.has(k)){charge(1);return known.get(k)?y:n}return node(t,y,n)
  }
  function apply(n,d,known){charge(1);if(Array.isArray(n)){if(d>=4)return compare(n,d,known);let v=n.slice();v[d<2?1:2]+=d%2?-1:1;charge(4);return v}
   let k=n.t.join();charge(4);if(known.has(k))return apply(known.get(k)?n.yes:n.no,d,known);
   known.set(k,true);let y=apply(n.yes,d,known);known.set(k,false);let z=apply(n.no,d,known);known.delete(k);return node(n.t,y,z)}
  let n=[1,0,0,0];for(let d of p)n=apply(n,d,new Map());return{n,words:size(n)}
 }
 function evalSym(n,v){while(!Array.isArray(n)){let t=n.t;n=t[0]*v[0]+t[1]*v[1]+t[2]*v[2]<=t[3]?n.yes:n.no}return n[0]*v[0]+n[1]*v[1]+n[2]*v[2]+n[3]}
 const modes=["baseline","symbolic","symbolicCache"],rows=[],stats={};
 // Independent exhaustive semantic verifier for every actually skipped pair,
 // cached only in observer (never read by decision algorithm).
 const audited=new Set();
 function verify(p,q,n){let k=key(p)+"|"+key(q);if(audited.has(k))return;audited.add(k);for(let a=-9;a<=9;a++)for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++){let v=[a,x,y],s=f(p,v);if(s!==f(q,v)||s!==evalSym(n,v))throw Error("false equivalence "+k)}}
 for(let i=0;i<cases.length;i++){let {p,cohort,z}=cases[i];if(z.status==="reject"||z.status===-1)continue;
  const inc=z.selected,obs=[...train,...z.probes],labels=obs.map(v=>target(p,v)),start=Math.max(0,(z.emitted??z.scans)-1);
  function run(mode){let work=0,scans=0,checks=0,profileWork=0,queryWork=0,symbolWork=0,cacheWork=0,skip=0,compared=0,queries=[],rivals=[],contradiction=false,exhausted=false,peakWords=0,cacheHits=0;
   const charge=n=>{symbolWork+=n;work+=n},cacheCharge=n=>{cacheWork+=n;work+=n},pw=n=>{profileWork+=n;work+=n};
   let model=null,incSig=null;const cache=new Map(); // 16-entry bounded column-profile LRU, per incumbent.
   function profile(q,x,y){let b=0,j=0;for(;j<q.length;j++){let d=q[j];pw(1);if(d>=4)break;b=f([d],[b,x,y]);pw(1)}if(j===q.length)return{lin:true,b};let tail=q.slice(j+1),c=q[j];pw(2+2*tail.length);return{lin:false,cut:x-b+ +(c===5),lo:f(tail,[+(c===4),x,y]),hi:f(tail,[+(c===5),x,y])}}
   function left(x,y){if(mode!=="symbolicCache")return profile(inc,x,y);let k=x*19+y;cacheCharge(1);if(cache.has(k)){let v=cache.get(k);cache.delete(k);cache.set(k,v);cacheCharge(2);cacheHits++;return v}let v=profile(inc,x,y);if(cache.size===16){cache.delete(cache.keys().next().value);cacheCharge(1)}cache.set(k,v);cacheCharge(5);peakWords=Math.max(peakWords,(model?.words??0)+cache.size*5);return v}
   function witness(q){for(let[x,y]of columns){pw(1);let a=left(x,y),b=profile(q,x,y),cuts=[-9,10];for(let v of[a,b]){pw(2);if(!v.lin&&v.cut>-9&&v.cut<10)cuts.push(v.cut)}cuts.sort((a,b)=>a-b);for(let j=0;j+1<cuts.length;j++){let lo=cuts[j],hi=cuts[j+1];if(lo===hi)continue;for(let v=lo;v<hi&&v<lo+(a.lin===b.lin?1:2);v++){let av=a.lin?v+a.b:v<a.cut?a.lo:a.hi,bv=b.lin?v+b.b:v<b.cut?b.lo:b.hi;pw(3);if(av!==bv)return[v,x,y]}}}return null}
   let j=start;for(;j<candidates.length&&queries.length<8&&!contradiction;j++){let q=candidates[j];scans++;work++;if(key(q)===key(inc))continue;let okay=true;for(let k=0;k<obs.length;k++){checks++;work+=q.length+1;if(f(q,obs[k])!==labels[k]){okay=false;break}}if(!okay)continue;for(let v of queries){checks++;work+=q.length+1;if(f(q,v)!==f(inc,v)){okay=false;break}}if(!okay)continue;
    compared++;
    if(mode!=="baseline"){if(!model){model=symbolic(inc,charge);incSig=JSON.stringify(model.n);charge(model.words)}let m=symbolic(q,charge);charge(m.words+model.words);peakWords=Math.max(peakWords,model.words+m.words+cache.size*5);if(JSON.stringify(m.n)===incSig){skip++;verify(inc,q,model.n);continue}}
    let v=witness(q);if(v){if(f(inc,v)===f(q,v)||[...obs,...queries].some(w=>key(w)===key(v)))throw Error("witness");rivals.push({id:j,recipe:q,v});queries.push(v);work+=inc.length+1;queryWork+=inc.length+1;contradiction=f(inc,v)!==target(p,v)}
   }
   exhausted=j===candidates.length;return{mode,work,scans,checks,profileWork,queryWork,symbolWork,cacheWork,skip,compared,cacheHits,peakWords,queries,rivals,contradiction,exhausted}
  }
  const arms=modes.map(run),old=prior.rows.find(r=>r.i===i).arms.find(a=>a.mode==="rivalForward");
  if(JSON.stringify([arms[0].work,arms[0].scans,arms[0].queries,arms[0].rivals,arms[0].contradiction])!==JSON.stringify([old.work,old.scans,old.queries,old.rivals,old.contradiction]))throw Error("baseline drift "+i);
  for(const a of arms.slice(1))if(JSON.stringify([a.scans,a.queries,a.rivals,a.contradiction,a.exhausted])!==JSON.stringify([arms[0].scans,arms[0].queries,arms[0].rivals,arms[0].contradiction,arms[0].exhausted]))throw Error("trajectory drift "+i);
  for(const a of arms){let s=stats[a.mode]??={work:0,scans:0,checks:0,profileWork:0,queryWork:0,symbolWork:0,cacheWork:0,skip:0,compared:0,cacheHits:0,peakWords:0,queries:0,contradictions:0};for(let k of Object.keys(s).filter(k=>!["peakWords","queries","contradictions"].includes(k)))s[k]+=a[k];s.peakWords=Math.max(s.peakWords,a.peakWords);s.queries+=a.queries.length;s.contradictions+=+a.contradiction}
  rows.push({i,p,cohort,inc,arms});
 }
 return{cases:cases.length,accepted:rows.length,distinctVerifiedPairs:audited.size,stats,rows}
}
const paths=["../results/CL1B-C39-R21C-RIVAL-AUDIT.json","../results/CL1B-C39-R21B-SUBSET-PREFLIGHT.json","../results/CL1B-C39-R20B-SUBSET-PREFLIGHT.json","../results/CL1B-C39-R20C-SUBSET-PREFLIGHT.json"];
console.log(JSON.stringify(screen(paths.map(p=>JSON.parse(readFileSync(new URL(p,import.meta.url),'utf8')))),null,2));
