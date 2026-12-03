// Exact subset preflight; native VM authoritative.
function study(train){
const grid=[];for(let a=-9;a<=9;a+=2)for(let x=-9;x<=9;x+=2)for(let y=-9;y<=9;y+=2){const v=[a,x,y];if(!train.some(t=>t.join()===v.join()))grid.push(v)}
const test=Array.from({length:64},(_,i)=>grid[(i*137+17)%grid.length]),recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
function f(r,v){let [a,x,y]=v;for(const d of r)a=[a+x,a-x,a+y,a-y,+(a<x),+(x<a)][d];return a}
const targets=[];for(const [n,count,offset] of [[3,12,19],[4,24,83],[5,24,251]])for(let i=0;i<count;i++){const k=(i*137+offset)%6**n;targets.push({n,k})}for(let k=0;k<4;k++)targets.push({n:0,k});
function target({n,k},v){if(n)return f(recipe(n,k),v);const [a,x,y]=v;return [a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x][k]}
function build(mode){
 const g=[],l={},mark=k=>{l[k]=g.length},e=(t,o={})=>g.push({t,...o}),C=(dst,value,next=g.length+1)=>e("Const",{dst,value,next}),R=(dst,address,next=g.length+1)=>e("Read",{dst,address,next}),W=(address,value,next=g.length+1)=>e("Write",{address,value,next}),A=(dst,lhs,rhs,next=g.length+1)=>e("Add",{dst,lhs,rhs,next}),S=(dst,lhs,rhs,next=g.length+1)=>e("Sub",{dst,lhs,rhs,next}),B=(test,nonzero,zero)=>e("Branch",{test,nonzero,zero}),P=(node,target,next=g.length+1)=>e("PatchNext",{node,target,next}),read=(dst,k,next)=>{C(3,k);R(dst,3,next??g.length+1)},write=(reg,k,next)=>{C(3,k);W(3,reg,next??g.length+1)},arith=(d,next)=>e(d>=4?"LessThan":d===1||d===3?"Sub":"Add",{dst:0,lhs:d===5?1:0,rhs:d===5?0:d===2||d===3?2:1,next});
 C(0,3);write(0,29,"reset");mark("reset");C(0,1000);write(0,20,"load_train");
 mark("load_train");read(3,20);R(0,3);C(2,1);A(3,3,2);R(1,3);A(3,3,2);R(2,3);write(2,30,"entry");mark("entry");C(3,0,"site0");
 for(let i=0;i<5;i++){mark("site"+i);read(3,21+i);C(2,1);for(let d=0;d<5;d++){B(3,g.length+1,`s${i}d${d}`);S(3,3,2)}B(3,`s${i}d5`,`s${i}d5`);for(let d=0;d<6;d++){mark(`s${i}d${d}`);read(2,30);arith(d,i<2?"site"+(i+1):i===4?"exit":"tail"+i)}if(i===2||i===3){mark("tail"+i);C(3,0,"exit")}}
 mark("exit");C(3,0,"compare");mark("compare");read(1,20);C(2,3);A(1,1,2);R(2,1);S(3,0,2);B(3,"carry_dispatch","advance");
 mark("advance");read(0,20);C(1,4);A(0,0,1);write(0,20);C(1,1000+4*train.length);S(3,0,1);B(3,"load_train","found");mark("carry_dispatch");C(3,0,"carry2");
 for(let i=4;i>=0;i--){mark("carry"+i);read(0,21+i);C(1,1);A(0,0,1);C(1,6);S(3,0,1);B(3,`store${i}`,`overflow${i}`);mark(`store${i}`);write(0,21+i,"reset");mark(`overflow${i}`);C(0,0);write(0,21+i,i===0?"exhausted":"carry"+(i-1))}
 mark("exhausted");if(mode==="fixed")C(3,0,"no_solution");else{read(0,29);C(1,3);S(3,0,1);B(3,"not3","expand4");mark("not3");C(1,4);S(3,0,1);B(3,"no_solution","expand5");for(let n=4;n<=5;n++){mark("expand"+n);C(0,n);write(0,29);C(0,"tail"+(n-2));C(2,"site"+(n-1));P(0,2);C(0,"carry_dispatch");C(2,"carry"+(n-1));P(0,2,"reset")}}
 mark("no_solution");C(0,-1);write(0,60,"stop");mark("stop");e("Halt");
 mark("found");if(mode==="construct"){C(0,"entry");for(let i=0;i<5;i++){mark("compile"+i);read(1,21+i);C(2,"templates");A(1,1,2);e("CloneNode",{dst:2,source:1,next:g.length+1});P(0,2);C(1,0);A(0,2,1);if(i===2||i===3){read(1,29);C(2,i+1);S(3,1,2);B(3,"compile"+(i+1),"link")}}mark("link");C(2,"exit");P(0,2)}
 C(0,"exit");C(2,"publish");P(0,2);C(0,1);write(0,60,"production");mark("production");read(0,50);read(1,51);read(2,52);write(2,30,"entry");mark("publish");write(0,53);C(0,1);write(0,54,"production");mark("templates");for(let d=0;d<6;d++)arith(d,"exit");
 for(const o of g)for(const [k,v] of Object.entries(o))if(k!=="t"&&typeof v==="string"){if(!(v in l))throw Error(v);o[k]=l[v]}return{g,l};
}
const modes=["fixed","interpret","construct"],arms=Object.fromEntries(modes.map(m=>[m,build(m)])),LIMIT=2000000;
function run(mode,t){
 const {g,l}=arms[mode],code=g.map(o=>({...o})),m=new Map(),r=[0,0,0,0];for(let i=0;i<train.length;i++)[...train[i],target(t,train[i])].forEach((x,j)=>m.set(1000+4*i+j,x));
 let pc=0,steps=0,peak=code.length+m.size+1,clones=0,patches=0,training=0,correct=0,outputs=0,selected=[],expansions=0,status="budget",candidates=0;
 while(steps<LIMIT&&(status==="budget"||status==="accepted"&&outputs<test.length)){
 const o=code[pc];if(!o)throw Error("pc");steps++;if(pc===l.reset)candidates++;let next=o.next;
 switch(o.t){case"Const":r[o.dst]=o.value;break;case"Read":r[o.dst]=m.get(r[o.address])??0;break;case"Write":{const k=r[o.address],v=r[o.value];m.set(k,v);if(k===29&&v>3){expansions++;if(candidates!==(expansions===1?216:1512))throw Error("premature expansion")}if(k===60){if(status!=="budget"||![1,-1].includes(v))throw Error("status");status=v===1?"accepted":"rejected";training=steps;if(v===1){selected=Array.from({length:m.get(29)},(_,i)=>m.get(21+i)??0);if(train.some(x=>f(selected,x)!==target(t,x)))throw Error("bad training");[50,51,52].forEach((k,i)=>m.set(k,test[0][i]));m.set(54,0)}else if(candidates!==(mode==="fixed"?216:9288))throw Error("exhaustion")}if(k===54&&v===1){if(m.get(53)!==f(selected,test[outputs]))throw Error("bad execution");correct+=+(m.get(53)===target(t,test[outputs]));outputs++;if(outputs<test.length){[50,51,52].forEach((k,i)=>m.set(k,test[outputs][i]));m.set(54,0)}}break}
 case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":next=r[o.test]?o.nonzero:o.zero;break;case"CloneNode":{const source=r[o.source];if(source<l.templates||source>=l.templates+6)throw Error("clone");r[o.dst]=code.length;code.push({...code[source]});clones++;break}case"PatchNext":{const node=r[o.node],t=r[o.target];if(!code[node]||!code[t]||!("next"in code[node]))throw Error("patch");code[node].next=t;patches++;break}default:throw Error(o.t)}
 pc=next;peak=Math.max(peak,code.length+m.size+1);if(peak>640||m.size>128)throw Error("capacity");
 }
 if(status==="budget"){training=steps;if(clones!==0)throw Error("partial compile boundary")}else if(clones!==(mode==="construct"&&status==="accepted"?selected.length:0)||patches!==2*expansions+(status==="accepted"?mode==="construct"?selected.length+2:1:0))throw Error("mutation accounting");
 if(status==="accepted"&&outputs!==test.length)throw Error("production cutoff");return{steps,training,production:steps-training,peak,clones,patches,correct,outputs,selected,expansions,status,candidates};
}
const rows=[];for(const t of targets){const row={...t};for(const mode of modes)row[mode]=run(mode,t);const a=row.interpret,b=row.construct;if(a.selected.join()!==b.selected.join()||a.status!==b.status||a.correct!==b.correct||a.candidates!==b.candidates)throw Error("control");rows.push(row)}
const agg={};for(const row of rows)for(const mode of modes){const r=row[mode],s=(agg[row.n]??={})[mode]??={n:0,accepted:0,rejected:0,budget:0,fullyCorrect:0,wrong:0,outputs:0,correct:0,steps:0,training:0,production:0,peak:0,expansions:0,candidates:0,clones:0};s.n++;s[r.status]++;s.fullyCorrect+=+(r.status==="accepted"&&r.correct===r.outputs);s.wrong+=+(r.status==="accepted"&&r.correct!==r.outputs);for(const k of ["outputs","correct","steps","training","production","expansions","candidates","clones"])s[k]+=r[k];s.peak=Math.max(s.peak,r.peak)}
return{train,test,targets,arms,rows,agg};
}
const result=study([[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]]);
console.log(JSON.stringify({agg:result.agg,rows:result.rows},null,2));
