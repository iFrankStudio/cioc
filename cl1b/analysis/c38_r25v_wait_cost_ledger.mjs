// R25v observer-only replay of source-pinned R25f graph.
import {readFileSync} from "node:fs";
function study(src){
const parse=s=>[...s.matchAll(/Op::(\w+)(?: \{ ([^}]+) \})?,(?: \/\/ \d+)?/g)].map(m=>({t:m[1],...Object.fromEntries((m[2]||"").split(", ").filter(Boolean).map(s=>{let[k,v]=s.split(": ");return[k,Number.isNaN(+v)?v:+v]}))}));
const graph=parse(src.split('"experience_arbitrary_gate"=>vec![')[1].split("],")[0]),buyer=parse(src.split("fn buyer(intercept:i64,reward:i64)->Vec<Op>{")[1].split("fn set(")[0]);
if(graph.length!==464||buyer.length!==72)throw Error("graph contract");
const waits={9:"initial_query_wait",10:"initial_query_wait",24:"initial_query_wait",25:"initial_query_wait",62:"error_query_wait",63:"error_query_wait",156:"verify_wait",157:"verify_wait",443:"anchor_wait",444:"anchor_wait"};
for(const pc of Object.keys(waits))if(!["Read","Branch"].includes(graph[pc].t))throw Error("wait classification");
function key(s,i,w){const n=Math.floor((w-1)/2)+1;switch(s){case"spread":return 4+i%w;case"grouped":return 4+Math.floor(i/(84/w));case"burst":return 4+(Math.floor(i/4)*5+i%2)%w;case"stride2":return 4+2*(i%n);case"stride3":return 4+3*(i%(Math.floor((w-1)/3)+1));case"reverse":return 3+w-i%w;case"reverse2":return 4+2*(n-1-i%n);case"alternating":return 4+(Math.floor(i/w)%2===0?i%w:w-1-i%w);case"sparse_burst":return 4+2*(Math.floor(i/3)%n);case"shift_asc_sparse":return i<42?4+i%w:4+2*((i-42)%n);case"shift_sparse_repeat":return i<42?4+2*(i%n):4+2*(Math.floor((i-42)/3)%n);case"shift_reverse_repeat":return i<28?3+w-i%w:i<56?4+Math.floor((i-28)/4)%w:4+2*((i-56)%n);default:throw Error(s)}}

const schedules=["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"];
function run(reg,w,price,schedule,a){
const b=3-a,xs=Array.from({length:84},(_,i)=>key(schedule,i,w)),m=new Map([10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55].map(k=>[k,0])),p=[{r:[0,0,0,0],pc:0,credit:100000},{r:[0,0,0,0],pc:0,credit:300000}];
let receipt=0,steps=0,probes=0,reject=0,sales=0,own=0,diag=0,peak=0;
const counts={initial_query_wait:0,error_query_wait:0,verify_wait:0,anchor_wait:0,arithmetic:0,model_update:0,history_gate:0,production_other:0};
function phase(){const i=receipt,t=reg==="slow"||reg==="alias"?Math.floor(i/42)%3:reg==="fast"?Math.floor(i/8)%3:reg==="irregular"?[5,17,23,47,56,73].filter(k=>i>=k).length%3:0;m.set(50,reg==="local"&&i>=42?7:-1);m.set(52,[0,5,-3][t]);m.set(53,[a,-a,a+1][t]);m.set(54,[0,2,-2][t]);m.set(55,+(reg==="alias"&&i>=42));m.set(51,xs[i]);}
phase();const target=x=>b+m.get(52)+m.get(53)*x+m.get(54)*x*(x-1)/2+(x===m.get(50)?7:0)+(m.get(55)&&x>=9?11:0);
while(receipt<84){const i=steps%2,q=p[i],r=q.r,o=(i?buyer:graph)[q.pc];if(!o||--q.credit<0||++steps>600000)throw Error("execution");if(!i){own++;const pc=q.pc;counts[waits[pc]??(pc>=205&&pc<=422?"arithmetic":pc>=68&&pc<=140?"model_update":pc>=169&&pc<=204||pc>=456?"history_gate":"production_other")]++;}let n=o.next;
switch(o.t){
case"Const":r[o.dst]=o.value==="price"?price:o.value==="103+width"?103+w:o.value==="intercept"?b:o.value==="reward"?480:o.value;break;
case"Read":r[o.dst]=m.get(r[o.address])??0;break;
case"Write":{const k=r[o.address],v=r[o.value];m.set(k,v);if(!i&&k===13&&v!==target(xs[receipt]))throw Error("wrong receipt");if(!i&&k===14&&v===1){receipt++;if(receipt<84){m.set(14,0);phase()}}if(i&&k===11&&v===0&&m.get(10)===2)reject++;if(!i&&k===75&&v===1)diag++;break;}
case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":n=r[o.test]?o.nonzero:o.zero;break;case"SenseOwnCredits":r[o.dst]=q.credit;break;
case"TransferCompute":if(!i&&q.pc===441&&m.get(16)!==0)throw Error("anchor");q.credit-=r[o.amount];p[r[o.recipient]-1].credit+=r[o.amount];if(i)sales++;else probes++;break;default:throw Error(o.t)}
q.pc=n;peak=Math.max(peak,m.size+graph.length+buyer.length+2);if(peak>704||p[0].credit+p[1].credit!==400000-steps)throw Error("resource");
}
const net=p[0].credit-100000;if(net!==480*sales-price*probes-own||sales!==84||probes!==2+reject+diag||Object.values(counts).reduce((a,b)=>a+b,0)!==own)throw Error("ledger");
return{reg,w,price,schedule,a,net,own,probes,reject,sales,diag,...counts};
}
const rows=[];for(const reg of ["affine","slow","fast","irregular","local","alias"])for(const w of [7,28])for(const price of [6,100])for(const schedule of schedules)for(const a of [-2,2])rows.push(run(reg,w,price,schedule,a));
function sum(rs){const s={n:rs.length};for(const r of rs)for(const k of ["net","own","probes","reject","sales","diag","initial_query_wait","error_query_wait","verify_wait","anchor_wait","arithmetic","model_update","history_gate","production_other"])s[k]=(s[k]??0)+r[k];s.wait=s.initial_query_wait+s.error_query_wait+s.verify_wait+s.anchor_wait;s.wait_share=s.wait/s.own;return s}
const all=sum(rows);if(all.net!==2928498||all.own!==19814818||all.probes!==9072)throw Error("baseline mismatch");
return {all,by_regime:Object.fromEntries(["affine","slow","fast","irregular","local","alias"].map(k=>[k,sum(rows.filter(r=>r.reg===k))])),by_schedule:Object.fromEntries(schedules.map(k=>[k,sum(rows.filter(r=>r.schedule===k))]))};
}
const src=readFileSync(new URL("../../cl0/crates/world/tests/cl1b_c38_r25u_native_attribution.rs",import.meta.url),"utf8");
console.log(JSON.stringify(study(src),null,2));
