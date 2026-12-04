import {readFileSync} from 'node:fs';
function screen(data){
 const [r21,r20b,r20c]=data,train=r20c.train,cols=r20c.cols,key=v=>v.join(),recipes=[],seen=new Set(),candidates=[];
 for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);if(p.every((b,i)=>!i||!((p[i-1]===0&&b===1)||(p[i-1]===1&&b===0)||(p[i-1]===2&&b<4&&b!==2)||(p[i-1]===3&&b<4&&b!==3))))candidates.push(p)}
 if(candidates.length!==3739)throw Error("canonical count");
 function f(p,v){let[a,x,y]=v;for(let d of p)a=d===0?a+x:d===1?a-x:d===2?a+y:d===3?a-y:d===4?+(a<x):+(x<a);return a}
 function target(p,v){let[a,x,y]=v;switch(p[0]){case 6:return a+x*y;case 7:return Math.abs(a+x+y)%2;case 8:return a*x-y;case 9:return a===y?x:a;default:return f(p,v)}}
 for(const[d,arm,cohort]of[[r21,0,"R21b"],[r20b,1,"R20b transfer"],[r20c,1,"R20c transfer"]])for(const z of d.rows.filter(z=>z.arm===arm)){let p=d.recipes[z.i];if(seen.has(key(p)))continue;seen.add(key(p));recipes.push({p,cohort,original:z})}
 const columns=[];for(let x=-9;x<=9;x++)for(let y=-9;y<=9;y++)columns.push([x,y]);columns.sort((a,b)=>Math.max(...a.map(Math.abs))-Math.max(...b.map(Math.abs))||a[0]-b[0]||a[1]-b[1]);
 const modes=["fixedNarrow","fixedWide","rival256","rival1024","rivalAll","rivalForward"];
 const rows=[],counts={};
 for(const [i,{p,cohort,original:z}] of recipes.entries()){
  if(z.status==="reject"||z.status===-1){rows.push({i,cohort,p,reject:true});continue}
  if(!z.selected)throw Error("baseline selection");
  let incumbent=z.selected,obs=[...train,...z.probes],labels=obs.map(v=>target(p,v));if(!obs.every((v,j)=>f(incumbent,v)===labels[j]))throw Error("baseline");
  function run(mode){
   let work=0,scans=0,checks=0,profileWork=0,queryWork=0,queries=[],rivals=[],contradiction=false,exhausted=false;
   function profile(q,x,y){let b=0,j=0;for(;j<q.length;j++){let d=q[j];work++;profileWork++;if(d>=4)break;b=f([d],[b,x,y]);work++;profileWork++}if(j===q.length)return{lin:true,b};let tail=q.slice(j+1),c=q[j];work+=2+2*tail.length;profileWork+=2+2*tail.length;return{lin:false,cut:x-b+ +(c===5),lo:f(tail,[+(c===4),x,y]),hi:f(tail,[+(c===5),x,y])}}
   function witness(q){for(let[x,y]of columns){work++;profileWork++;let a=profile(incumbent,x,y),b=profile(q,x,y),cuts=[-9,10];for(let z of[a,b]){work+=2;profileWork+=2;if(!z.lin&&z.cut>-9&&z.cut<10)cuts.push(z.cut)}cuts.sort((a,b)=>a-b);for(let j=0;j+1<cuts.length;j++){let lo=cuts[j],hi=cuts[j+1];if(lo===hi)continue;for(let v=lo;v<hi&&v<lo+(a.lin===b.lin?1:2);v++){let av=a.lin?v+a.b:v<a.cut?a.lo:a.hi,bv=b.lin?v+b.b:v<b.cut?b.lo:b.hi;work+=3;profileWork+=3;if(av!==bv){let pt=[v,x,y];if(f(incumbent,pt)===f(q,pt))throw Error("false witness");return pt}}}}return null}
   function ask(v){if(obs.some(w=>key(w)===key(v))||queries.some(w=>key(w)===key(v)))throw Error("duplicate audit");queries.push(v);work+=incumbent.length+1;queryWork+=incumbent.length+1;contradiction=f(incumbent,v)!==target(p,v)}
   if(mode==="fixedNarrow"||mode==="fixedWide"){for(let v of mode==="fixedNarrow"?r21.narrow:r21.wide){ask(v);if(contradiction)break}}
   else{let start=mode==="rivalForward"?Math.max(0,(z.emitted??z.scans)-1):0,limit=mode==="rival256"?256:mode==="rival1024"?1024:3739;let j=start;
    for(;j<candidates.length&&scans<limit&&queries.length<8&&!contradiction;j++){let q=candidates[j];scans++;work++;if(key(q)===key(incumbent))continue;
     let okay=true;for(let k=0;k<obs.length;k++){checks++;work+=q.length+1;if(f(q,obs[k])!==labels[k]){okay=false;break}}if(!okay)continue;
     for(let v of queries){checks++;work+=q.length+1;if(f(q,v)!==f(incumbent,v)){okay=false;break}}if(!okay)continue;
     let v=witness(q);if(v){rivals.push({id:j,recipe:q,v});ask(v)}}
    exhausted=j===candidates.length;
   }
   return{mode,work,scans,checks,profileWork,queryWork,queries,rivals,contradiction,exhausted};
  }
  let arms=modes.map(run);
  // Independent assessment is the common complement of ALL audit queries of all arms,
  // not used by selection; additionally report entire outer shell outside search domain.
  let blocked=new Set([...train,...cols.flatMap(([x,y])=>Array.from({length:9},(_,j)=>[j-4,x,y])),...r21.narrow,...r21.wide,...arms.flatMap(a=>a.queries)].map(key)),errors=0,outerErrors=0,testCount=0,outerCount=0;
  for(let a=-12;a<=12;a++)for(let x=-12;x<=12;x++)for(let y=-12;y<=12;y++){let v=[a,x,y],outer=Math.max(Math.abs(a),Math.abs(x),Math.abs(y))>9;if(outer){outerCount++;outerErrors+=+(f(incumbent,v)!==target(p,v))}else if(!blocked.has(key(v))){testCount++;errors+=+(f(incumbent,v)!==target(p,v))}}
  let wrong=errors+outerErrors>0;
  rows.push({i,cohort,p,selected:incumbent,baselineErrors:z.errors,errors,outerErrors,testCount,outerCount,wrong,arms});
  for(let a of arms){let s=(counts[cohort]??={})[a.mode]??={acceptCorrect:0,acceptWrong:0,deferCorrect:0,deferWrong:0,work:0,scans:0,checks:0,profileWork:0,queryWork:0,queries:0,exhausted:0};s[a.contradiction?(wrong?"deferWrong":"deferCorrect"):(wrong?"acceptWrong":"acceptCorrect")]++;for(let k of ["work","scans","checks","profileWork","queryWork"])s[k]+=a[k];s.queries+=a.queries.length;s.exhausted+=+a.exhausted}
 }
 return{candidateCount:candidates.length,counts,rows,cohorts:recipes.length}
}
const paths=["../results/CL1B-C39-R21B-SUBSET-PREFLIGHT.json","../results/CL1B-C39-R20B-SUBSET-PREFLIGHT.json","../results/CL1B-C39-R20C-SUBSET-PREFLIGHT.json"];
console.log(JSON.stringify(screen(paths.map(p=>JSON.parse(readFileSync(new URL(p,import.meta.url),'utf8')))),null,2));
