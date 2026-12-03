function build(base){
 const g=base.trim().split("\n").map(line=>{const t=line.match(/Op::(\w+)/)[1],o={t};for(const m of line.matchAll(/(\w+): (-?\d+)/g))o[m[1]]=Number(m[2]);return o});
 if(g.length!==79)throw Error("base");
 const l={};const mark=k=>l[k]=g.length,e=(t,o={})=>g.push({t,...o}),C=(dst,value,next=g.length+1)=>e("Const",{dst,value,next}),R=(dst,address,next=g.length+1)=>e("Read",{dst,address,next}),W=(address,value,next=g.length+1)=>e("Write",{address,value,next}),A=(dst,lhs,rhs,next=g.length+1)=>e("Add",{dst,lhs,rhs,next}),S=(dst,lhs,rhs,next=g.length+1)=>e("Sub",{dst,lhs,rhs,next}),B=(test,nonzero,zero)=>e("Branch",{test,nonzero,zero}),read=(dst,k,next)=>{C(3,k);R(dst,3,next??g.length+1)},write=(reg,k,next)=>{C(3,k);W(3,reg,next??g.length+1)},jump=next=>C(3,0,next),P=(node,target,next=g.length+1)=>e("PatchNext",{node,target,next}),arith=(d,next)=>e(d>=4?"LessThan":d===1||d===3?"Sub":"Add",{dst:0,lhs:d===5?1:0,rhs:d===5?0:d===2||d===3?2:1,next});
 g[7].next="reset_sample";
 mark("reset_sample");C(0,1000);write(0,20,"load_sample");
 mark("load_sample");read(3,20);R(0,3);C(2,1);A(3,3,2);R(1,3);A(3,3,2);R(2,3);write(2,30,"site0");
 for(let i=0;i<5;i++){mark("site"+i);read(3,10);C(2,i);S(3,3,2);B(3,"dispatch"+i,"compare");mark("dispatch"+i);read(3,100+i);C(2,1);for(let d=0;d<5;d++){B(3,g.length+1,`s${i}d${d}`);S(3,3,2)}B(3,`s${i}d5`,`s${i}d5`);for(let d=0;d<6;d++){mark(`s${i}d${d}`);read(2,30);arith(d,i===4?"compare":"site"+(i+1))}}
 mark("compare");read(1,20);C(2,3);A(1,1,2);R(2,1);S(3,0,2);B(3,8,"advance");
 mark("advance");read(0,20);C(1,4);A(0,0,1);write(0,20);C(1,1128);S(3,0,1);B(3,"load_sample","compile");
 mark("compile");C(0,0);write(0,32);C(0,"entry");write(0,33,"compile_check");
 mark("compile_check");read(0,32);read(1,10);S(3,0,1);B(3,"clone","link");
 mark("clone");C(1,100);A(1,0,1);R(1,1);C(2,"templates");A(1,1,2);e("CloneNode",{dst:2,source:1,next:g.length+1});read(0,33);P(0,2);write(2,33);read(0,32);C(1,1);A(0,0,1);write(0,32,"compile_check");
 mark("link");read(0,33);C(2,"publish");P(0,2);C(0,1);write(0,61,"production");
 mark("production");read(0,50);read(1,51);read(2,52);mark("entry");jump("publish");
 mark("publish");write(0,53);C(0,1);write(0,54,"production");
 mark("templates");for(let d=0;d<6;d++)arith(d,"publish");
 for(const o of g)for(const[k,v]of Object.entries(o))if(k!=="t"&&typeof v==="string"){if(!(v in l))throw Error(v);o[k]=l[v]}return{g,l};
}
function table(canonical){let a=[];for(let row=0;row<7;row++){const allowed=!canonical||row===0||row>=5?[0,1,2,3,4,5]:row===1?[0,2,3,4,5]:row===2?[1,2,3,4,5]:row===3?[2,4,5]:[3,4,5];for(let d=0;d<8;d++)a.push(allowed.find(x=>x>=d)??6)}return a}
function screen(base,train){
 const {g,l}=build(base),CAP=3000000;
 const grid=(lo,hi)=>{let out=[];for(let a=lo;a<=hi;a+=2)for(let x=lo;x<=hi;x+=2)for(let y=lo;y<=hi;y+=2){let v=[a,x,y];if(!train.some(t=>t.join()===v.join()))out.push(v)}return out};
 const poolRaw=grid(-8,8),pool=Array.from({length:8},(_,i)=>poolRaw[(i*137+17)%poolRaw.length]),test=grid(-9,9);
 const recipe=(n,k)=>Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6);
 function f(p,v){let[a,x,y]=v;for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
 function target(t,v){if(t.n)return f(recipe(t.n,t.k),v);let[a,x,y]=v;return[a+x*y,Math.abs(a+x+y)%2,a*a+x-y,a>5?x-y:a+3*x][t.k]}
 const targets=[];for(const[n,c,o]of[[3,12,19],[4,24,83],[5,24,251]])for(let i=0;i<c;i++)targets.push({n,k:(i*137+o)%6**n});for(let k=0;k<4;k++)targets.push({n:0,k});
 function normal(p){for(let i=1;i<p.length;i++){let a=p[i-1],b=p[i];if((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))return false}return true}
 const expected=[[],[]];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++){let p=recipe(n,k);expected[0].push(p);if(normal(p))expected[1].push(p)}
 const rows=[];
 for(const t of targets)for(const canonical of [false,true]){
  const code=g.map(o=>({...o})),r=[0,0,0,0],mem=new Map(table(canonical).map((v,i)=>[200+i,v]));
  for(let i=0;i<train.length;i++)[...train[i],target(t,train[i])].forEach((v,j)=>mem.set(1000+4*i+j,v));
  let pc=0,steps=0,training=0,peak=mem.size+code.length+1,count=0,probes=0,outputs=0,errors=0,clones=0,patches=0,status="search_budget",selected=[];
  const current=()=>Array.from({length:mem.get(10)},(_,i)=>mem.get(100+i));
  const load=(v)=>{v.forEach((v,i)=>mem.set(50+i,v));mem.set(54,0)};
  while(steps<CAP&&(status==="search_budget"||status==="accepted"&&outputs<test.length)){
   let o=code[pc],next=o.next;steps++;
   switch(o.t){
   case"Const":r[o.dst]=o.value;break;case"Read":r[o.dst]=mem.get(r[o.address])??0;break;
   case"Write":{let k=r[o.address],v=r[o.value];mem.set(k,v);
    if(k===60){if(v===-1){status="rejected";training=steps;if(count!==expected[+canonical].length)throw Error("exhaustion")}else{if(current().join()!==expected[+canonical][count].join())throw Error("sequence");count++}}
    if(k===20&&v>=1096&&v<1128){let i=(v-1096)/4;if(i>probes)throw Error("probe order");if(i===probes){[...pool[i],target(t,pool[i])].forEach((x,j)=>mem.set(v+j,x));probes++}}
    if(k===61){status="accepted";training=steps;selected=current();if(probes!==8||clones!==selected.length||patches!==clones+1||![...train,...pool].every(v=>f(selected,v)===target(t,v)))throw Error("accept");load(test[0])}
    if(k===54&&v===1){if(mem.get(53)!==f(selected,test[outputs]))throw Error("output");errors+=+(mem.get(53)!==target(t,test[outputs]));outputs++;if(outputs<test.length)load(test[outputs])}break}
   case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":next=r[o.test]?o.nonzero:o.zero;break;
   case"CloneNode":r[o.dst]=code.length;code.push({...code[r[o.source]]});clones++;break;
   case"PatchNext":code[r[o.node]].next=r[o.target];patches++;break;default:throw Error(o.t)}
   pc=next;peak=Math.max(peak,mem.size+code.length+1);if(mem.size>224||code.length>512||peak>768)throw Error("capacity "+peak);
  }
  if(status==="search_budget")training=steps;else if(status==="accepted"&&outputs<test.length)status="production_budget";
  rows.push({...t,canonical,status,steps,training,peak,count,probes,outputs,errors,clones,patches,selected});
 }
 const agg=[{},{}];for(let a of agg)Object.assign(a,{correct:0,wrong:0,rejected:0,budget:0,steps:0,training:0,count:0,peak:0});for(const r of rows){let a=agg[+r.canonical];a[r.status==="accepted"?r.errors?"wrong":"correct":r.status==="rejected"?"rejected":"budget"]++;for(let k of ["steps","training","count"])a[k]+=r[k];a.peak=Math.max(a.peak,r.peak)}
 return{nodes:g.length,labels:l,agg,rows};
}
const base="Op::Const { dst: 0, value: 0, next: 1 },\nOp::Const { dst: 3, value: 10, next: 2 },\nOp::Write { address: 3, value: 0, next: 3 },\nOp::Const { dst: 3, value: 11, next: 4 },\nOp::Write { address: 3, value: 0, next: 5 },\nOp::Const { dst: 0, value: 1, next: 6 },\nOp::Const { dst: 3, value: 60, next: 7 },\nOp::Write { address: 3, value: 0, next: 8 },\nOp::Const { dst: 3, value: 10, next: 9 },\nOp::Read { dst: 0, address: 3, next: 10 },\nOp::Branch { test: 0, nonzero: 66, zero: 11 },\nOp::Const { dst: 3, value: 10, next: 12 },\nOp::Read { dst: 0, address: 3, next: 13 },\nOp::Const { dst: 1, value: 1, next: 14 },\nOp::Add { dst: 0, lhs: 0, rhs: 1, next: 15 },\nOp::Const { dst: 1, value: 6, next: 16 },\nOp::Sub { dst: 3, lhs: 0, rhs: 1, next: 17 },\nOp::Branch { test: 3, nonzero: 18, zero: 75 },\nOp::Const { dst: 3, value: 10, next: 19 },\nOp::Write { address: 3, value: 0, next: 20 },\nOp::Const { dst: 0, value: 0, next: 21 },\nOp::Const { dst: 3, value: 11, next: 22 },\nOp::Write { address: 3, value: 0, next: 23 },\nOp::Const { dst: 3, value: 11, next: 24 },\nOp::Read { dst: 0, address: 3, next: 25 },\nOp::Const { dst: 1, value: 100, next: 26 },\nOp::Add { dst: 1, lhs: 0, rhs: 1, next: 27 },\nOp::Const { dst: 0, value: -1, next: 28 },\nOp::Write { address: 1, value: 0, next: 29 },\nOp::Const { dst: 3, value: 11, next: 30 },\nOp::Read { dst: 0, address: 3, next: 31 },\nOp::Const { dst: 1, value: 100, next: 32 },\nOp::Add { dst: 1, lhs: 0, rhs: 1, next: 33 },\nOp::Read { dst: 2, address: 1, next: 34 },\nOp::Const { dst: 1, value: 1, next: 35 },\nOp::Add { dst: 2, lhs: 2, rhs: 1, next: 36 },\nOp::Branch { test: 0, nonzero: 38, zero: 37 },\nOp::Const { dst: 0, value: 0, next: 43 },\nOp::Const { dst: 1, value: 99, next: 39 },\nOp::Add { dst: 1, lhs: 0, rhs: 1, next: 40 },\nOp::Read { dst: 0, address: 1, next: 41 },\nOp::Const { dst: 1, value: 1, next: 42 },\nOp::Add { dst: 0, lhs: 0, rhs: 1, next: 43 },\nOp::Add { dst: 0, lhs: 0, rhs: 0, next: 44 },\nOp::Add { dst: 0, lhs: 0, rhs: 0, next: 45 },\nOp::Add { dst: 0, lhs: 0, rhs: 0, next: 46 },\nOp::Add { dst: 0, lhs: 0, rhs: 2, next: 47 },\nOp::Const { dst: 1, value: 200, next: 48 },\nOp::Add { dst: 0, lhs: 0, rhs: 1, next: 49 },\nOp::Read { dst: 2, address: 0, next: 50 },\nOp::Const { dst: 1, value: 6, next: 51 },\nOp::Sub { dst: 3, lhs: 2, rhs: 1, next: 52 },\nOp::Branch { test: 3, nonzero: 53, zero: 72 },\nOp::Const { dst: 3, value: 11, next: 54 },\nOp::Read { dst: 0, address: 3, next: 55 },\nOp::Const { dst: 1, value: 100, next: 56 },\nOp::Add { dst: 1, lhs: 0, rhs: 1, next: 57 },\nOp::Write { address: 1, value: 2, next: 58 },\nOp::Const { dst: 1, value: 1, next: 59 },\nOp::Add { dst: 0, lhs: 0, rhs: 1, next: 60 },\nOp::Const { dst: 3, value: 11, next: 61 },\nOp::Write { address: 3, value: 0, next: 62 },\nOp::Const { dst: 3, value: 10, next: 63 },\nOp::Read { dst: 1, address: 3, next: 64 },\nOp::Sub { dst: 3, lhs: 0, rhs: 1, next: 65 },\nOp::Branch { test: 3, nonzero: 23, zero: 5 },\nOp::Const { dst: 3, value: 11, next: 67 },\nOp::Read { dst: 0, address: 3, next: 68 },\nOp::Const { dst: 1, value: 1, next: 69 },\nOp::Sub { dst: 0, lhs: 0, rhs: 1, next: 70 },\nOp::Const { dst: 3, value: 11, next: 71 },\nOp::Write { address: 3, value: 0, next: 29 },\nOp::Const { dst: 3, value: 11, next: 73 },\nOp::Read { dst: 0, address: 3, next: 74 },\nOp::Branch { test: 0, nonzero: 66, zero: 11 },\nOp::Const { dst: 0, value: -1, next: 76 },\nOp::Const { dst: 3, value: 60, next: 77 },\nOp::Write { address: 3, value: 0, next: 78 },\nOp::Halt,";
const train=[[0,0,0],[1,2,-1],[-2,1,3],[3,-2,1],[-1,-3,-2],[2,0,3],[0,3,-3],[4,1,-2],[-4,2,1],[1,-1,0],[0,-2,2],[2,3,4],[5,-4,2],[-3,-1,4],[3,3,3],[-2,-2,-2],[-3,0,4],[0,1,-2],[-4,0,0],[0,1,2],[-3,0,-4],[1,1,-4],[7,-5,3],[-6,4,-7]];
console.log(JSON.stringify(screen(base,train),null,2));
