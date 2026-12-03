function screen(){
 const train=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
 const excluded=new Set(train.map(v=>v.join()));
 const grid=(lo,hi,step)=>{let out=[];for(let a=lo;a<=hi;a+=step)for(let x=lo;x<=hi;x+=step)for(let y=lo;y<=hi;y+=step)if(!excluded.has([a,x,y].join()))out.push([a,x,y]);return out};
 const pool=grid(-8,8,2),test=grid(-9,9,2),candidates=[];
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 for(let n=3;n<=5;n++)for(let k=0;k<6**n;k++)candidates.push(recipe(n,k));
 function f(r,v){let[a,x,y]=v;for(const d of r){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 const targets=[];for(const[n,count,offset]of[[3,12,19],[4,24,83],[5,24,251]])for(let i=0;i<count;i++)targets.push({n,k:(i*137+offset)%6**n});for(let k=0;k<4;k++)targets.push({n:0,k});
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x][t.k]}
 const rows=[];
 for(const t of targets)for(const mode of["none","independent4","independent8","disagree4","disagree8"]){
 let work=0,scans=0,probes=0,falsified=0,cursor=0,runnerCursor=0,picked=-1,status="reject",used=new Set(),obs=train.map(v=>[v,target(t,v)]),limit=Number(mode.slice(-1))||0;
 const evalp=(i,v)=>{work+=candidates[i].length;return f(candidates[i],v)};
 const match=i=>{scans++;return obs.every(([v,y])=>evalp(i,v)===y)};
 const next=start=>{for(let i=start;i<candidates.length;i++)if(match(i))return i;return -1};
 const order=Array.from({length:pool.length},(_,i)=>(i*137+17)%pool.length);
 if(new Set(order).size!==pool.length)throw Error("non-permutation");
 const unused=()=>{while(used.has(order[cursor])&&cursor<order.length)cursor++;return cursor<order.length?order[cursor++]:-1};
 picked=next(0);
 while(picked>=0&&probes<limit){
 let ix=-1;
 if(mode.startsWith("disagree")){const other=next(picked+1);if(other>=0){let seen=0;for(let j=0;j<order.length&&seen<16;j++){let k=order[(runnerCursor+j)%order.length];if(used.has(k))continue;seen++;if(evalp(picked,pool[k])!==evalp(other,pool[k])){ix=k;runnerCursor=(runnerCursor+j+1)%order.length;break}}}}
 if(ix<0)ix=unused();if(ix<0)break;
 used.add(ix);const v=pool[ix],label=target(t,v);probes++;obs.push([v,label]);
 if(evalp(picked,v)!==label){falsified++;picked=next(picked+1)}
 }
 let errors=null;if(picked>=0){status="accept";errors=test.reduce((s,v)=>s+ +(f(candidates[picked],v)!==target(t,v)),0)}
 rows.push({...t,mode,status,errors,work,scans,probes,falsified,picked});
 }
 const aggregate={};for(const r of rows){const a=(aggregate[r.mode]??={accepted:0,wrong:0,rejected:0,correct:0,inGrammarCorrect:0,outGrammarWrong:0,work:0,probes:0,falsified:0});a.accepted+=+(r.status==="accept");a.rejected+=+(r.status==="reject");a.wrong+=+(r.errors>0);a.correct+=+(r.errors===0);a.inGrammarCorrect+=+(r.n>0&&r.errors===0);a.outGrammarWrong+=+(r.n===0&&r.errors>0);for(const k of["work","probes","falsified"])a[k]+=r[k]}
 return{pool:pool.length,test:test.length,aggregate,rows};
}
console.log(JSON.stringify(screen(),null,2));
