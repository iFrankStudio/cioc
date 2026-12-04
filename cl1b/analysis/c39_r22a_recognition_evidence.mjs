import {readFileSync} from 'node:fs';
function screen(data){
 const train=data.train,grammar=[],key=v=>v.join(),R=9,MAX=16;
 for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);if(p.every((b,i)=>!i||!((p[i-1]===0&&b===1)||(p[i-1]===1&&b===0)||(p[i-1]===2&&b<4&&b!==2)||(p[i-1]===3&&b<4&&b!==3))))grammar.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p)a=d===0?a+x:d===1?a-x:d===2?a+y:d===3?a-y:d===4?+(a<x):+(x<a);return a}
 function truth(id,v){if(id===58)return v[0]===12&&v[1]===1&&v[2]===-4?123:f(data.recipes[20],v);if(id===59)return v[0]===9&&v[1]===1&&v[2]===-4?123:f(data.recipes[20],v);return f(data.recipes[id],v)}
 const streams=[
  {name:"cycle3",ids:[20,29,47,20,29,47,20,29,47,20,29,47]},
  {name:"cycle6",ids:[20,29,47,54,14,37,20,29,47,54,14,37]},
  {name:"novel",ids:[0,4,7,8,11,12,15,16,18,19,22,23]},
  {name:"related",ids:[1,29,37,53,13,47,54,20,29,37,47,54]},
  {name:"switch",ids:[20,20,29,29,47,47,54,54,20,20,47,47]},
  {name:"out-of-grammar aliases",ids:[20,58,20,59,20,58,29,59,20,58,59,20]}
 ];
 const modes=[{name:"cold",slots:0},{name:"cache1",slots:1},{name:"cache4",slots:4},{name:"cache4sham",slots:4,sham:true}],rows=[],stats={};
 // Observer-only verification, never consulted by the policy.
 const verified=new Set();
 function verifyCertificate(p,obs){let k=JSON.stringify([p,obs]);if(verified.has(k))return;verified.add(k);for(let q of grammar){if(!obs.every(([v,y])=>f(q,v)===y))continue;for(let x=-R;x<=R;x++)for(let y=-R;y<=R;y++)for(let a=-R;a<=R;a++){let v=[a,x,y];if(f(q,v)!==f(p,v))throw Error("invalid complete certificate")}}}
 for(let s of streams)for(let mode of modes){
  let bank=[],sum={correct:0,wrong:0,innerWrong:0,outerOnlyWrong:0,unresolved:0,reject:0,work:0,scan:0,eval:0,profile:0,mem:0,labels:0,hits:0,failedReplay:0,proofs:0,peakWords:0};
  for(let i=0;i<s.ids.length;i++){
   let id=s.ids[i],obs=train.map(v=>[v,truth(id,v)]),extra=[],lookup=new Map(obs.map(([v,y])=>[key(v),y])),work=0,cost={scan:0,eval:0,profile:0,mem:0},inc=null,hit=false,failedReplay=0,complete=false,status="unfinished",revisions=0,scanned=0;
   const pay=(k,n)=>{work+=n;cost[k]+=n},ev=(p,v)=>{pay("eval",p.length+1);return f(p,v)};
   function ask(v){let k=key(v);if(lookup.has(k))return lookup.get(k);if(extra.length>=MAX)throw Error("label budget");let y=truth(id,v);extra.push(v);obs.push([v,y]);lookup.set(k,y);return y}
   const compatible=p=>obs.every(([v,y])=>ev(p,v)===y);
   function profile(p,x,y){let b=0,j=0;for(;j<p.length;j++){let d=p[j];pay("profile",1);if(d>=4)break;b=f([d],[b,x,y]);pay("profile",1)}if(j===p.length)return{lin:true,b};let tail=p.slice(j+1),c=p[j];pay("profile",2+2*tail.length);return{lin:false,cut:x-b+ +(c===5),lo:f(tail,[+(c===4),x,y]),hi:f(tail,[+(c===5),x,y])}}
   function witness(p,q){for(let x=-R;x<=R;x++)for(let y=-R;y<=R;y++){pay("profile",1);let a=profile(p,x,y),b=profile(q,x,y),cuts=[-R,R+1];for(let v of[a,b]){pay("profile",2);if(!v.lin&&v.cut>-R&&v.cut<R+1)cuts.push(v.cut)}cuts.sort((a,b)=>a-b);for(let j=0;j+1<cuts.length;j++){let lo=cuts[j],hi=cuts[j+1];if(lo===hi)continue;for(let v=lo;v<hi&&v<lo+(a.lin===b.lin?1:2);v++){let av=a.lin?v+a.b:v<a.cut?a.lo:a.hi,bv=b.lin?v+b.b:v<b.cut?b.lo:b.hi;pay("profile",3);if(av!==bv)return[v,x,y]}}}return null}
   const words=e=>2+e.p.length+3*e.extra.length;
   for(let e of bank){pay("mem",2+e.p.length);if(!compatible(e.p))continue;let okay=true;for(let v of e.extra){pay("mem",3);if(!lookup.has(key(v))&&extra.length>=MAX){okay=false;break}if(ev(e.p,v)!==ask(v)){okay=false;break}}
    if(okay){hit=true;if(!mode.sham){inc=e.p.slice();complete=true;status="accept"}break}failedReplay++;
   }
   if(!complete){
    // Monotone canonical scan: prior compatible rivals either eliminated by actual labels
    // or equivalent to current incumbent within the exact same finite domain.
    let j=0;
    for(;j<grammar.length;j++){let q=grammar[j];scanned++;pay("scan",1);if(!compatible(q))continue;if(!inc){inc=q;continue}let v=witness(inc,q);if(!v)continue;
     if(lookup.has(key(v)))throw Error("known witness");if(extra.length>=MAX)break;
     let y=ask(v),a=ev(inc,v)===y,b=ev(q,v)===y;if(!a){inc=b?q:null;revisions++}
    }
    if(j===grammar.length){complete=true;status=inc?"accept":"reject"}
   }
   if(complete&&inc){
    if(!obs.every(([v,y])=>f(inc,v)===y))throw Error("inconsistent");
    verifyCertificate(inc,obs);
    if(mode.slots){let entry={p:inc.slice(),extra:extra.map(v=>v.slice())}; // certified set includes all actual observations, including failed cache lookups
     let duplicate=bank.findIndex(e=>{pay("mem",2+e.p.length+3*e.extra.length);return key(e.p)===key(entry.p)&&JSON.stringify(e.extra)===JSON.stringify(entry.extra)});
     if(duplicate>=0){pay("mem",words(bank[duplicate]));bank.splice(duplicate,1)}
     if(bank.length===mode.slots){pay("mem",words(bank[bank.length-1]));bank.pop()}
     bank.unshift(entry);pay("mem",words(entry));
    }
   }
   let inner=0,outer=0;if(status==="accept")for(let x=-15;x<=15;x++)for(let y=-15;y<=15;y++)for(let a=-15;a<=15;a++){let v=[a,x,y],err=+(f(inc,v)!==truth(id,v));if(Math.max(Math.abs(a),Math.abs(x),Math.abs(y))<=R)inner+=err;else outer+=err}
   let row={stream:s.name,mode:mode.name,i,id,status,inc,inner,outer,complete,hit,failedReplay,extra,work,cost,scanned,revisions,words:bank.reduce((n,e)=>n+words(e),0)};rows.push(row);
   sum[status==="accept"?(inner+outer===0?"correct":"wrong"):status==="reject"?"reject":"unresolved"]++;
   sum.innerWrong+=+(status==="accept"&&inner>0);sum.outerOnlyWrong+=+(status==="accept"&&inner===0&&outer>0);sum.work+=work;for(let k of Object.keys(cost))sum[k]+=cost[k];sum.labels+=extra.length;sum.hits+=+hit;sum.failedReplay+=failedReplay;sum.proofs+=+(complete&&!!inc);sum.peakWords=Math.max(sum.peakWords,row.words);
  }
  (stats[s.name]??={})[mode.name]=sum;
 }
 return{grammar:grammar.length,streams,modes,stats,rows,verified:verified.size}
}
console.log(JSON.stringify(screen(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R21J-SUBSET-PREFLIGHT.json',import.meta.url),'utf8'))),null,2));
