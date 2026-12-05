// Source-pinned R25g subset fork, no external packages.
import {readNativeFixtureSource} from "./read_native_fixture_source.mjs";
const study=function study(src){
const parse=s=>[...s.matchAll(/Op::(\w+)(?: \{ ([^}]+) \})?,(?: \/\/ \d+)?/g)].map(m=>({t:m[1],...Object.fromEntries((m[2]||"").split(", ").filter(Boolean).map(s=>{let[k,v]=s.split(": ");return[k,Number.isNaN(+v)?v:+v]}))}));
const graph=parse(src.split('"experience_arbitrary_recovery_sham"=>vec![')[1].split("],")[0]),buyer=parse(src.split("fn buyer(intercept:i64,reward:i64)->Vec<Op>{")[1].split("fn set(")[0]);
if(graph.length!==471||graph[466].nonzero!==467||graph[466].zero!==467||graph[469].next!==470)throw Error("source contract");
const schedules=["spread","grouped","burst","stride2","stride3","reverse","reverse2","alternating","sparse_burst","shift_asc_sparse","shift_sparse_repeat","shift_reverse_repeat"];
function key(s,i,w){const n=Math.floor((w-1)/2)+1;switch(s){case"spread":return 4+i%w;case"grouped":return 4+Math.floor(i/(84/w));case"burst":return 4+(Math.floor(i/4)*5+i%2)%w;case"stride2":return 4+2*(i%n);case"stride3":return 4+3*(i%(Math.floor((w-1)/3)+1));case"reverse":return 3+w-i%w;case"reverse2":return 4+2*(n-1-i%n);case"alternating":return 4+(Math.floor(i/w)%2===0?i%w:w-1-i%w);case"sparse_burst":return 4+2*(Math.floor(i/3)%n);case"shift_asc_sparse":return i<42?4+i%w:4+2*((i-42)%n);case"shift_sparse_repeat":return i<42?4+2*(i%n):4+2*(Math.floor((i-42)/3)%n);case"shift_reverse_repeat":return i<28?3+w-i%w:i<56?4+Math.floor((i-28)/4)%w:4+2*((i-56)%n);default:throw Error(s)}}
function scenario(reg,w,price,schedule,a){
 const b=3-a,xs=Array.from({length:84},(_,i)=>key(schedule,i,w));
 function phase(s){const i=s.receipt,t=reg==="slow"||reg==="alias"?Math.floor(i/42)%3:reg==="fast"?Math.floor(i/8)%3:reg==="irregular"?[5,17,23,47,56,73].filter(k=>i>=k).length%3:0;const m=s.m;m.set(50,reg==="local"&&i>=42?7:-1);m.set(52,[0,5,-3][t]);m.set(53,[a,-a,a+1][t]);m.set(54,[0,2,-2][t]);m.set(55,+(reg==="alias"&&i>=42));m.set(51,xs[i])}
 function target(s,x){const m=s.m;return b+m.get(52)+m.get(53)*x+m.get(54)*x*(x-1)/2+(x===m.get(50)?7:0)+(m.get(55)&&x>=9?11:0)}
 const s={m:new Map([10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55].map(k=>[k,0])),p:[{r:[0,0,0,0],pc:0,credit:100000},{r:[0,0,0,0],pc:0,credit:300000}],receipt:0,steps:0,own:0,probes:0,sales:0,reject:0,rebuild:0,attempt:0,anchor:0,peak:0,olderShift:-1,newerShift:-1};phase(s);
 const clone=s=>({...s,m:new Map(s.m),p:s.p.map(p=>({...p,r:[...p.r]}))});
 function opportunity(s){return s.steps%2===0&&s.p[0].pc===466}
 function step(s,skip=false){const i=s.steps%2,q=s.p[i],r=q.r,o=(i?buyer:graph)[q.pc],m=s.m;if(!o||--q.credit<0||++s.steps>600000)throw Error("execution");if(!i)s.own++;let n=o.next;switch(o.t){
 case"Const":r[o.dst]=o.value==="price"?price:o.value==="103+width"?103+w:o.value==="intercept"?b:o.value==="reward"?480:o.value;break;
 case"Read":r[o.dst]=m.get(r[o.address])??0;break;
 case"Write":{const k=r[o.address],v=r[o.value];m.set(k,v);if(!i&&q.pc===203){s.olderShift=s.newerShift;s.newerShift=s.receipt;}if(!i&&k===13&&v!==target(s,xs[s.receipt]))throw Error("bad receipt");if(!i&&k===14&&v===1){s.receipt++;if(s.receipt<84){m.set(14,0);phase(s)}}if(i&&k===11&&v===0&&m.get(10)===2)s.reject++;if(!i&&k===77&&v===1)s.attempt++;if(!i&&k===30&&v===1)s.rebuild++;if(!i&&k===75&&v===1)s.anchor++;break;}
 case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":n=skip?469:r[o.test]?o.nonzero:o.zero;break;case"SenseOwnCredits":r[o.dst]=q.credit;break;
 case"TransferCompute":if(!i&&q.pc===441&&m.get(16)!==0)throw Error("anchor");q.credit-=r[o.amount];s.p[r[o.recipient]-1].credit+=r[o.amount];if(i)s.sales++;else s.probes++;break;default:throw Error(o.t)}
 q.pc=n;s.peak=Math.max(s.peak,m.size+graph.length+buyer.length+2);if(s.peak>640||s.p[0].credit+s.p[1].credit!==400000-s.steps)throw Error("budget");
 }
 const out=[];let ordinal=0;
 while(s.receipt<84){
  if(opportunity(s)){
   ordinal++;
   if((ordinal===1||ordinal===2)&&s.receipt<=68){
    const before=clone(s),fit=clone(s),skip=clone(s),r=s.p[0].r,previous=s.m.get(221)??0,local=s.m.get(220)??0;
    const row={reg,w,price,schedule,a,ordinal,receipt:s.receipt,credit:r[1],prior:previous,local,priorLoss:r[1]<previous,localLoss:r[1]<local,span:s.receipt-s.olderShift,gap:s.receipt-s.newerShift,spacing:s.m.get(51)-s.m.get(203),horizons:{}};
    step(fit);step(skip,true);
    for(const h of [1,4,8,16]){
     while(fit.receipt<before.receipt+h)step(fit);while(skip.receipt<before.receipt+h)step(skip);
     const d={net:fit.p[0].credit-skip.p[0].credit,own:fit.own-skip.own,probes:fit.probes-skip.probes,sales:fit.sales-skip.sales,anchor:fit.anchor-skip.anchor,rebuild:fit.rebuild-skip.rebuild,reject:fit.reject-skip.reject};
     if(d.net!==480*d.sales-price*d.probes-d.own||d.sales!==0)throw Error("matched economics");
     row.horizons[h]=d;
    }
    out.push(row);
   }
  }
  step(s);
 }
 return {rows:out,net:s.p[0].credit-100000};
}
const rows=[];let baseNet=0,n=0;
for(const reg of ["affine","slow","fast","irregular","local","alias"])for(const w of [7,28])for(const price of [6,100])for(const schedule of schedules)for(const a of [-2,2]){const r=scenario(reg,w,price,schedule,a);rows.push(...r.rows);baseNet+=r.net;n++}
if(baseNet!==2913216||n!==576)throw Error("baseline replay mismatch "+baseNet);
function summarize(rs){const out={n:rs.length};for(const h of [1,4,8,16]){const s={net:0,own:0,probes:0,reject:0,win:0,tie:0,loss:0};for(const r of rs){const v=r.horizons[h];for(const k of ["net","own","probes","reject"])s[k]+=v[k];s[v.net>0?"win":v.net===0?"tie":"loss"]++;}out[h]=s;}return out;}
const agg=summarize(rows),byPrior=Object.fromEntries([false,true].map(v=>[String(v),summarize(rows.filter(r=>r.priorLoss===v))])),byLocal=Object.fromEntries([false,true].map(v=>[String(v),summarize(rows.filter(r=>r.localLoss===v))])),byOrdinal=Object.fromEntries([1,2].map(v=>[v,summarize(rows.filter(r=>r.ordinal===v))])),bySchedule=Object.fromEntries(schedules.map(v=>[v,summarize(rows.filter(r=>r.schedule===v))]));
return{n,baseNet,agg,byPrior,byLocal,byOrdinal,bySchedule,rows};
};
const src=readNativeFixtureSource(new URL("../../cl0/crates/world/tests/cl1b_c38_r25g_native_recovery.rs",import.meta.url));

// Diagnostic feature evaluation; not a closed-loop gate, no guest receives labels.
const rules={always:r=>true,local_loss:r=>r.localLoss,recovered:r=>!r.priorLoss,dense3:r=>r.span<=3,dense4:r=>r.span<=4,dense6:r=>r.span<=6,dense8:r=>r.span<=8,recent1:r=>r.gap<=1,recent2:r=>r.gap<=2,nonadjacent:r=>r.spacing!==1,dense4_or_nonadjacent:r=>r.span<=4||r.spacing!==1};
function evaluate(rs){const out={n:rs.length};for(const [k,f] of Object.entries(rules)){let s={admit:0,block:0,net:0,positive_blocked:0,negative_admitted:0,negative_blocked:0,positive_admitted:0,net4:0,net8:0};for(const r of rs){const d=r.horizons[16].net,admit=f(r);s[admit?"admit":"block"]++;s[`${d>0?"positive":"negative"}_${admit?"admitted":"blocked"}`]++;if(admit){s.net+=d;s.net4+=r.horizons[4].net;s.net8+=r.horizons[8].net}}out[k]=s;}return out}
const result=study(src);const rows=result.rows;
if(result.agg.n!==552||result.agg[16].net!==187024||result.agg[1].net!==-455604)throw Error("baseline mismatch");
if(rows.some(r=>r.span<2||r.gap<1||r.span<=r.gap))throw Error("history feature invariant");
console.log(JSON.stringify({all:evaluate(rows),ordinary:evaluate(rows.filter(r=>!r.schedule.startsWith("shift_"))),composite:evaluate(rows.filter(r=>r.schedule.startsWith("shift_"))),bySpan:Object.fromEntries([...new Set(rows.map(r=>r.span))].sort((a,b)=>a-b).map(v=>[v,{n:rows.filter(r=>r.span===v).length,net:rows.filter(r=>r.span===v).reduce((s,r)=>s+r.horizons[16].net,0)}]))},null,2));

