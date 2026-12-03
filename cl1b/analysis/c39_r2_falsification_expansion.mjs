// C39-R2 host-only prospective protocol screen; all guest-cost proxies incomplete.
function study(){
 const train=[[0,0,0],[1,2,-1],[-2,1,3]];
 function enumerate(n){return Array.from({length:6**n},(_,i)=>Array.from({length:n},(_,j)=>Math.floor(i/6**(n-j-1))%6));}
 const byLength=[[],enumerate(1),enumerate(2),enumerate(3),enumerate(4),enumerate(5)];
 function f(r,v){let [a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break;}}return a;}
 const grid=[];for(let a=-4;a<=4;a++)for(let x=-4;x<=4;x++)for(let y=-4;y<=4;y++)grid.push([a,x,y]);
 const auditGrid=[];for(let a=-8;a<=8;a+=2)for(let x=-8;x<=8;x+=2)for(let y=-8;y<=8;y+=2)if(Math.max(Math.abs(a),Math.abs(x),Math.abs(y))>4)auditGrid.push([a,x,y]);
 const test=[];for(let a=-9;a<=9;a+=2)for(let x=-9;x<=9;x+=2)for(let y=-9;y<=9;y+=2)test.push([a,x,y]); // disjoint odd-coordinate cube
 const key=v=>v.join(",");
 const offsets=[17,113,401];
 const policies=["no_audit","inner_audit","outer_audit","mixed_audit","mixed_expand"];
 const targets=[];
 for(let i=0;i<216;i++)targets.push({kind:"length3",id:i,fn:v=>f(byLength[3][i],v)});
 for(let i=0;i<96;i++){let j=(i*137+83)%1296;targets.push({kind:"length4",id:j,fn:v=>f(byLength[4][j],v)});}
 for(let i=0;i<96;i++){let j=(i*137+251)%7776;targets.push({kind:"length5",id:j,fn:v=>f(byLength[5][j],v)});}
 for(const axis of [0,1,2])for(const sign of [-1,1])for(const threshold of [4,6,8])for(const id of [0,43,86,129])targets.push({kind:"piecewise",id:`${axis}:${sign}:${threshold}:${id}`,fn:v=>sign*v[axis]>threshold?v[0]+v[1]*v[2]+1:f(byLength[3][id],v)});
 for(const id of [0,1,2,3])targets.push({kind:"out_of_grammar",id,fn:[([a,x,y])=>a+x*y,([a,x,y])=>Math.abs(a+x+y)%2,([a,x,y])=>a*a+x-y,([a,x,y])=>Math.max(a,x)+y][id]});
 function shuffle(xs,seed){let a=xs.slice(),s=seed>>>0;for(let i=a.length-1;i>0;i--){s=(Math.imul(s,1664525)+1013904223)>>>0;let j=s%(i+1);[a[i],a[j]]=[a[j],a[i]];}return a;}
 function run(target,policy,offset){
  const pool=shuffle(grid,offset),inner=shuffle(grid,offset+3109),outer=shuffle(auditGrid,offset+6197);
  let live=byLength[3].slice(),samples=[],asked=new Set(),queries=0,auditQueries=0,selectOps=0,filterOps=0,scanInputs=0,expansions=0,limit=3,rejectedAt=0,initialReject=false,postAuditReject=false;
  const predict=(r,v,stage)=>{if(stage==="select")selectOps+=r.length;else filterOps+=r.length;return f(r,v);};
  function query(v,audit=false){if(asked.has(key(v)))throw Error("duplicate query");asked.add(key(v));queries++;if(audit)auditQueries++;let y=target.fn(v);samples.push([v,y]);live=live.filter(r=>predict(r,v,"filter")===y);if(!live.length){if(!rejectedAt)rejectedAt=queries;if(audit)postAuditReject=true;} }
  function expand(){while(!live.length&&limit<5&&policy==="mixed_expand"){limit++;expansions++;live=byLength[limit].filter(r=>samples.every(([v,y])=>predict(r,v,"filter")===y));}}
  function disambiguate(max){const remaining=pool.filter(v=>!asked.has(key(v)));while(live.length>1&&queries<max){let chosen=-1;for(let j=0;j<remaining.length;j++){const v=remaining[j];scanInputs++;let y=predict(live[0],v,"select");let different=false;for(let i=1;i<live.length;i++)if(predict(live[i],v,"select")!==y){different=true;break;}if(different){chosen=j;break;}}if(chosen<0)break;const v=remaining[chosen];remaining.splice(0,chosen+1);query(v);if(!live.length)break;}}
  for(const v of train){query(v);if(!live.length)break;}
  if(live.length)disambiguate(12);initialReject=!live.length;
  // Fixed observation budget: up to six independent probes even after singleton/consensus.
  // Expand only on actual inconsistency and retain all samples. Each expansion is followed by fresh probes.
  expand();
  if(policy!=="no_audit"){
    for(let stage=0;stage<3&&live.length;stage++){
      const startLimit=limit;let n=0;
      for(let k=0;k<6&&queries<30;k++){
        const list=policy==="inner_audit"?inner:policy==="outer_audit"?outer:k%2===0?outer:inner;
        const v=list.find(v=>!asked.has(key(v)));if(!v)break;query(v,true);n++;
        if(!live.length){expand();break;}
      }
      if(limit===startLimit||!live.length||!n)break;
      disambiguate(Math.min(queries+6,24));expand();
    }
  }
  const candidate=live[0];let errors=0;if(candidate)for(const v of test)errors+=+(f(candidate,v)!==target.fn(v));
  if(candidate&&samples.some(([v,y])=>f(candidate,v)!==y))throw Error("inconsistent accepted candidate");
  return {queries,auditQueries,selectOps,filterOps,scanInputs,expansions,limit,rejectedAt,initialReject,postAuditReject,accepted:!!candidate,errors,candidates:live.length};
 }
 const rows=[];for(const target of targets)for(const offset of offsets)for(const policy of policies)rows.push({kind:target.kind,id:target.id,offset,policy,...run(target,policy,offset)});
 const agg={};for(const r of rows){const s=(agg[r.kind]??={})[r.policy]??={n:0,queries:0,auditQueries:0,selectOps:0,filterOps:0,scanInputs:0,expansions:0,initialReject:0,postAuditReject:0,accepted:0,correct:0,wrong:0,reject:0,errors:0,acceptedL4:0,acceptedL5:0};s.n++;for(const k of ["queries","auditQueries","selectOps","filterOps","scanInputs","expansions","errors"])s[k]+=r[k];s.initialReject+=+r.initialReject;s.postAuditReject+=+r.postAuditReject;s.accepted+=+r.accepted;s.correct+=+(r.accepted&&r.errors===0);s.wrong+=+(r.accepted&&r.errors>0);s.reject+=+!r.accepted;s.acceptedL4+=+(r.accepted&&r.limit===4);s.acceptedL5+=+(r.accepted&&r.limit===5);}
 for(const a of Object.values(agg))for(const s of Object.values(a)){if(s.correct+s.wrong+s.reject!==s.n)throw Error("account");s.avgQueries=s.queries/s.n;s.avgPrimitiveOps=(s.selectOps+s.filterOps)/s.n;}
 return {targetCounts:Object.fromEntries([...new Set(targets.map(t=>t.kind))].map(k=>[k,targets.filter(t=>t.kind===k).length])),runs:rows.length,testCount:test.length,agg,rows};
}
console.log(JSON.stringify(study(),null,2));
