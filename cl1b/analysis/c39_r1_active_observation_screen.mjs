// Observer-only algorithmic screen: not a native CIL actor or credit ledger.
function study(train){
const recipes=Array.from({length:216},(_,i)=>[Math.floor(i/36),Math.floor(i/6)%6,i%6]);
function f(r,v){let [a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break;}}return a;}
const domain=[];for(let a=-4;a<=4;a++)for(let x=-4;x<=4;x++)for(let y=-4;y<=4;y++)domain.push([a,x,y]);
const outside=[];for(let a=-8;a<=8;a++)for(let x=-8;x<=8;x++)for(let y=-8;y<=8;y++)if(Math.max(Math.abs(a),Math.abs(x),Math.abs(y))>4&&!train.some(v=>v.join()=== [a,x,y].join()))outside.push([a,x,y]);
const key=v=>v.join(","), policies=["fixed16","fixed22","passive3","first3","split32_3","splitall3","first16"];
// Candidate query pool is public input space, not answers. Three permutations probe order sensitivity.
const order=(offset)=>Array.from({length:domain.length},(_,i)=>domain[(i*137+offset)%domain.length]);
function run(target,policy,offset){
const actual=typeof target==="number"?(v=>f(recipes[target],v)):target;
let live=recipes.map((_,i)=>i),pool=order(offset),asked=new Set(),queries=0,evalFilter=0,evalSelect=0,scanInputs=0,removed=0,rounds=0;let status="budget",peakCandidates=live.length;
const samples=[];function query(v){const k=key(v);if(asked.has(k))throw Error("duplicate");asked.add(k);queries++;const y=actual(v);samples.push([v,y]);live=live.filter(i=>{evalFilter++;return f(recipes[i],v)===y});if(live.length===0)status="reject";}
const initial=policy==="fixed22"?22:policy==="fixed16"||policy==="first16"?16:3;
for(const v of train.slice(0,initial)){query(v);if(!live.length)break}
pool=pool.filter(v=>!asked.has(key(v)));
if(!policy.startsWith("fixed"))while(live.length&&queries<22){
if(live.length===1){status="single";break}
rounds++;let selected=null;
if(policy==="passive3"){selected=pool.shift();if(!selected){status="pool-empty";break}}
else{let best=-1, tested=0, remain=[];for(let j=0;j<pool.length;j++){const v=pool[j];scanInputs++;const counts=new Map();let first=null,diff=false;for(const i of live){const y=f(recipes[i],v);evalSelect++;if(first===null)first=y;else if(y!==first)diff=true;counts.set(y,(counts.get(y)||0)+1);if((policy.startsWith("first"))&&diff)break;}
if(!diff){removed++;continue}remain.push(v);tested++;
const score=policy.startsWith("first")?1:live.length**2-[...counts.values()].reduce((s,n)=>s+n*n,0);if(score>best){best=score;selected=v}
if(policy.startsWith("first")||policy==="split32_3"&&tested>=32){remain.push(...pool.slice(j+1));break}}
pool=remain;if(!selected){status="consensus";break}
pool=pool.filter(v=>key(v)!==key(selected));}
query(selected);
}
if(!live.length)status="reject";else if(live.length===1)status="single";else if(policy.startsWith("fixed"))status="fixed";
const candidate=live[0];let badIn=0,badOut=0;if(live.length){for(const v of domain)if(!asked.has(key(v))&&f(recipes[candidate],v)!==actual(v))badIn++;for(const v of outside)if(f(recipes[candidate],v)!==actual(v))badOut++;}
if(samples.some(([v,y])=>live.some(i=>f(recipes[i],v)!==y)))throw Error("filter");
return{policy,offset,queries,evalFilter,evalSelect,scanInputs,removed,rounds,live:live.length,peakCandidates,badIn,badOut,status,candidate};}
const rows=[];for(const offset of [17,113,401])for(let t=0;t<216;t++)for(const policy of policies)rows.push({target:t,...run(t,policy,offset)});
const agg={};for(const p of policies){const rs=rows.filter(r=>r.policy===p),s=agg[p]={n:rs.length,queries:0,evalFilter:0,evalSelect:0,scanInputs:0,removed:0,badIn:0,badOut:0,wrongInWorlds:0,wrongOutWorlds:0,status:{},maxQueries:0};for(const r of rs){for(const k of ["queries","evalFilter","evalSelect","scanInputs","removed","badIn","badOut"])s[k]+=r[k];s.wrongInWorlds+=+(r.badIn>0);s.wrongOutWorlds+=+(r.badOut>0);s.status[r.status]=(s.status[r.status]||0)+1;s.maxQueries=Math.max(s.maxQueries,r.queries);}s.evalTotal=s.evalFilter+s.evalSelect;s.avgQueries=s.queries/s.n;s.avgEvals=s.evalTotal/s.n;s.costProxy=Object.fromEntries([6,100,1000,10000].map(p=>[p,3*s.evalTotal+p*s.queries]));}
const faults=[];for(const [name,fault] of [["multiply",([a,x,y])=>a+x*y],["parity",([a,x,y])=>Math.abs(a+x+y)%2],["threshold",([a,x,y])=>a>5?x-y:a+x+y],["domain_alias",([a,x,y])=>a>5?x-y:a+x+x+x],["quartic",([a,x,y])=>a*a+x-y]])for(const p of policies)faults.push({name,...run(fault,p,17)});
return {grammar:216,domain:domain.length,outside:outside.length,train,agg,faults,rows};
}
const result=study([[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4]]);
console.log(JSON.stringify(result,null,2));
