import {readFileSync} from 'node:fs';
function screen(data){
 const candidates=[],cases=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);if(p.every((b,i)=>!i||!((p[i-1]===0&&b===1)||(p[i-1]===1&&b===0)||(p[i-1]===2&&b<4&&b!==2)||(p[i-1]===3&&b<4&&b!==3))))candidates.push(p)}
 function f(p,v){let[a,x,y]=v;for(let d of p)a=d===0?a+x:d===1?a-x:d===2?a+y:d===3?a-y:d===4?+(a<x):+(x<a);return a}
 const key=v=>v.join();function target(p,v){let[a,x,y]=v;switch(p[0]){case 6:return a+x*y;case 7:return Math.abs(a+x+y)%2;case 8:return a*x-y;case 9:return a===y?x:a;case 10:return key(v)==="9,1,-4"?123:f([0,2,2,5,4],v);case 11:return key(v)==="9,1,-6"?123:f([2,1,5,4],v);default:return f(p,v)}}
 for(let cohort=0;cohort<data.length;cohort++){let d=data[cohort];for(let z of d.rows.filter(z=>z.arm===2&&z.status===1))cases.push({cohort,p:d.recipes[z.i],z,train:d.train})}
 const modes=[{name:"unchanged"},{name:"forward9",start:"forward",radius:9},{name:"restart9",start:"restart",radius:9},{name:"forward12",start:"forward",radius:12},{name:"restart12",start:"restart",radius:12},{name:"restart9risk",start:"restart",radius:9,risk:true},{name:"restart12risk",start:"restart",radius:12,risk:true}];
 function run(c,m){let {p,z,train}=c,inc=z.selected,obs=[...train,...z.probes,...z.audits],labels=obs.map(v=>target(p,v)),work=0,scans=0,queries=[],revisions=0,bothFail=0,passes=0,remaining=8,complete=false,unresolved=false;let steps={scan:0,eval:0,profile:0,probe:0};
 const pay=(k,n)=>{work+=n;steps[k]+=n},ev=(q,v)=>{pay("eval",q.length+1);return f(q,v)};
 if(!obs.every((v,i)=>f(inc,v)===labels[i]))throw Error("input incumbent");
 function compatible(q){return obs.every((v,i)=>ev(q,v)===labels[i])}
 function profile(q,x,y){let b=0,j=0;for(;j<q.length;j++){let d=q[j];pay("profile",1);if(d>=4)break;b=f([d],[b,x,y]);pay("profile",1)}if(j===q.length)return{lin:true,b};let tail=q.slice(j+1),c=q[j];pay("profile",2+2*tail.length);return{lin:false,cut:x-b+ +(c===5),lo:f(tail,[+(c===4),x,y]),hi:f(tail,[+(c===5),x,y])}}
 function witness(q){let R=m.radius;for(let x=-R;x<=R;x++)for(let y=-R;y<=R;y++){pay("profile",1);let a=profile(inc,x,y),b=profile(q,x,y),cuts=[-R,R+1];for(let v of[a,b]){pay("profile",2);if(!v.lin&&v.cut>-R&&v.cut<R+1)cuts.push(v.cut)}cuts.sort((a,b)=>a-b);for(let j=0;j+1<cuts.length;j++){let lo=cuts[j],hi=cuts[j+1];if(lo===hi)continue;for(let v=lo;v<hi&&v<lo+(a.lin===b.lin?1:2);v++){let av=a.lin?v+a.b:v<a.cut?a.lo:a.hi,bv=b.lin?v+b.b:v<b.cut?b.lo:b.hi;pay("profile",3);if(av!==bv)return[v,x,y]}}}return null}
 // A separate post-repair screen. Restart traverses every canonical candidate
 // once per revision, because earlier pairs may only be equivalent in old domain.
 // Forward resumes archived cursor, no completeness claim.
 if(m.start&&(!m.risk||z.refutations>0)){
 let start=m.start==="forward"?z.emitted:0;
 outer:while(remaining>0&&passes<9){passes++;let restart=false;for(let j=start;j<candidates.length;j++){let q=candidates[j];scans++;pay("scan",1);if(inc&&key(q)===key(inc))continue;if(!compatible(q))continue;
 if(!inc){inc=q;revisions++;restart=true;break}
 let v=witness(q);if(!v)continue;if(f(inc,v)===f(q,v)||obs.some(w=>key(w)===key(v)))throw Error("bad witness");let y=target(p,v);queries.push(v);obs.push(v);labels.push(y);remaining--;pay("probe",inc.length+q.length+2);
 let a=f(inc,v)===y,b=f(q,v)===y;if(!a){if(b){inc=q;revisions++;}else{inc=null;bothFail++}restart=true;break}if(!remaining)break outer;
 }if(!restart){complete=true;break}start=m.start==="restart"?0:0; // if incumbent changes, earlier finite-equivalent rivals must be revisited; both forward variants now restart.
 }
 if(!inc)unresolved=true;
 }
 let inner=0,outer=0;const R=15;if(inc)for(let a=-R;a<=R;a++)for(let x=-R;x<=R;x++)for(let y=-R;y<=R;y++){let v=[a,x,y];if(f(inc,v)!==target(p,v)){if(Math.max(Math.abs(a),Math.abs(x),Math.abs(y))<=12)inner++;else outer++}}
 return{mode:m.name,inc,inner,outer,unresolved,work,steps,scans,queries,revisions,bothFail,passes,complete}
 }
 const rows=[],stats={};for(let c of cases){let arms=modes.map(m=>run(c,m));rows.push({cohort:c.cohort,i:c.z.i,p:c.p,initial:c.z.selected,initialRefutations:c.z.refutations,arms});for(let a of arms){let s=(stats[c.cohort]??={})[a.mode]??={correct:0,wrong:0,unresolved:0,work:0,scans:0,queries:0,revisions:0,bothFail:0,complete:0,inner:0,outer:0};s[a.unresolved?"unresolved":a.inner+a.outer===0?"correct":"wrong"]++;for(let k of ["work","scans","revisions","bothFail","inner","outer"])s[k]+=a[k];s.queries+=a.queries.length;s.complete+=+a.complete}}
 return{cases:cases.length,candidates:candidates.length,stats,rows}
}
const paths=["../results/CL1B-C39-R21G-SUBSET-PREFLIGHT.json","../results/CL1B-C39-R21H-SUBSET-PREFLIGHT.json"];
console.log(JSON.stringify(screen(paths.map(p=>JSON.parse(readFileSync(new URL(p,import.meta.url),'utf8')))),null,2));
