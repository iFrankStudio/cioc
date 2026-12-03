import {readFileSync} from 'node:fs';
function audit(r6){
 const key=v=>v.join(),trainKeys=new Set(r6.train.map(key));
 const grid=values=>{const a=[];for(const x of values)for(const y of values)for(const z of values)if(!trainKeys.has(key([x,y,z])))a.push([x,y,z]);return a};
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 const candidates=[];for(let n=3;n<=5;n++)for(let k=0;k<6**n;k++)candidates.push(recipe(n,k));
 function f(r,v){let[a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 const even=grid([-8,-6,-4,-2,0,2,4,6,8]),all=grid(Array.from({length:19},(_,i)=>i-9));
 const rows=[];
 for(const t of r6.rows.filter(x=>x.mode==="independent8"&&x.errors>0)){
  if(!t.n)throw Error("unexpected out of grammar error");
  const truth=recipe(t.n,t.k),picked=candidates[t.picked],obs=[...r6.train,...r6.arms.independent8];
  const survivors=candidates.filter(c=>obs.every(v=>f(c,v)===f(truth,v)));
  const count=grid=>grid.reduce((s,v)=>s+ +(f(picked,v)!==f(truth,v)),0);
  const e=count(even),a=count(all);
  const signatures=new Set();for(const s of survivors)signatures.add(all.map(v=>f(s,v)).join(","));
  rows.push({split:t.split,n:t.n,k:t.k,truth,picked,survivingRecipes:survivors.length,distinctFiniteBehaviors:signatures.size,evenWitnesses:e,allWitnesses:a,evenWitnessFraction:e/even.length,allWitnessFraction:a/all.length,missProbability8Even:Math.pow(1-e/even.length,8)});
 }
 return {evenCount:even.length,allCount:all.length,rows};
}
console.log(JSON.stringify(audit(JSON.parse(readFileSync(new URL('../results/CL1B-C39-R6-GEOMETRIC-TRANSFER.json',import.meta.url),'utf8'))),null,2));
