function screen(){
 const train=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
 const key=v=>v.join(), excluded=new Set(train.map(key));
 const grid=values=>{const a=[];for(const x of values)for(const y of values)for(const z of values)if(!excluded.has(key([x,y,z])))a.push([x,y,z]);return a};
 const pool=grid([-8,-6,-4,-2,0,2,4,6,8]);
 const independent=Array.from({length:16},(_,i)=>pool[(i*137+17)%pool.length]);
 const corners=[];for(const a of [-8,8])for(const x of [-8,8])for(const y of [-8,8])corners.push([a,x,y]);
 // Geometry chosen from operator grammar (comparison equality and sign changes),
 // without fitting the three historical residual errors.
 const boundary=[[4,4,-2],[-4,-4,2],[2,4,2],[-2,-4,-2],[0,4,-4],[0,-4,4],[2,0,-2],[-2,0,2]];
 const mix=[corners[0],corners[3],corners[5],corners[6],boundary[0],boundary[1],boundary[4],boundary[5]];
 const arms={none:[],independent8:independent.slice(0,8),corners8:corners,boundary8:boundary,mixed8:mix,independent16:independent};
 for(const [name,points]of Object.entries(arms)){if(new Set(points.map(key)).size!==points.length||points.some(v=>excluded.has(key(v))))throw Error("probe overlap "+name)}
 const probeKeys=new Set(Object.values(arms).flat().map(key));
 const testMap=new Map();
 for(const v of [...grid([-9,-7,-5,-3,-1,1,3,5,7,9]),...grid([-9,-6,-3,-1,0,1,3,6,9])])if(!probeKeys.has(key(v)))testMap.set(key(v),v);
 const test=[...testMap.values()];
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const candidates=[];for(let n=3;n<=5;n++)for(let k=0;k<6**n;k++)candidates.push(recipe(n,k));
 function f(r,v){let[a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 const targets=[], used=new Set();
 function add(split,n,k){let id=n+":"+k;if(used.has(id))return false;used.add(id);targets.push({split,n,k});return true}
 for(const[n,count,offset]of[[3,12,19],[4,24,83],[5,24,251]])for(let i=0;i<count;i++)add("historical",n,(i*137+offset)%6**n);for(let k=0;k<4;k++)add("historical",0,k);
 // Fixed deterministic disjoint indices, not independently authored/blind targets.
 for(const[n,offset]of[[3,71],[4,413],[5,1049]]){let count=0;for(let i=0;count<64&&i<6**n;i++)count+=+add("transfer",n,(i*137+offset)%6**n);if(count!==64)throw Error("target count")}
 for(let k=4;k<16;k++)add("transfer",0,k);
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x,Math.abs(a-x)+y,a===x?y:a-x,x===0?a+y:a-x,y===0?x:a+y,a<0?a+x:a-y,a+x>0?1:-1,Math.max(a,x)-y,Math.min(a,y)+x,a+2*x+3*y,a*x-y,Math.abs(y)%2?a+x:a-y,a===0?x-y:a][t.k]}
 const rows=[];
 for(const t of targets){
  const truth=test.map(v=>target(t,v)),init=train.map(v=>[v,target(t,v)]);
  for(const[mode,points]of Object.entries(arms)){
   let work=0,scans=0,probes=0,falsified=0,obs=init.slice(),picked=-1;
   const ep=(i,v)=>{work+=candidates[i].length;return f(candidates[i],v)};
   const next=start=>{for(let i=start;i<candidates.length;i++){scans++;if(obs.every(([v,y])=>ep(i,v)===y))return i}return -1};
   picked=next(0);
   for(const v of points){if(picked<0)break;let label=target(t,v);probes++;obs.push([v,label]);if(ep(picked,v)!==label){falsified++;picked=next(picked+1)}}
   let errors=null;if(picked>=0){errors=0;for(let i=0;i<test.length;i++)errors+=+(f(candidates[picked],test[i])!==truth[i])}
   rows.push({...t,mode,picked,errors,work,scans,probes,falsified});
  }
 }
 const aggregate={};for(const r of rows){const a=(aggregate[r.split]??={})[r.mode]??={correct:0,wrong:0,reject:0,inWrong:0,outWrong:0,work:0,probes:0,falsified:0,scans:0};a.correct+=+(r.errors===0);a.wrong+=+(r.errors>0);a.reject+=+(r.picked<0);a.inWrong+=+(r.n>0&&r.errors>0);a.outWrong+=+(r.n===0&&r.errors>0);for(const k of ["work","probes","falsified","scans"])a[k]+=r[k]}
 return {train,arms,testCount:test.length,targets,aggregate,rows};
}
console.log(JSON.stringify(screen(),null,2));
