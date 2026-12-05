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
 const s={m:new Map([10,11,12,13,14,15,16,17,18,19,50,51,52,53,54,55].map(k=>[k,0])),p:[{r:[0,0,0,0],pc:0,credit:100000},{r:[0,0,0,0],pc:0,credit:300000}],receipt:0,steps:0,own:0,probes:0,sales:0,reject:0,rebuild:0,attempt:0,anchor:0,peak:0,learned:new Map(),clean:0,uniqueClean:0,changedClean:0,uniqueChanged:0,generation:0,firstClean:new Set(),firstChanged:new Set(),repairSeen:false,fitEpisode:0,episodeOpen:false,episodeCost:0,episodeStart:0};phase(s);
 const clone=s=>({...s,m:new Map(s.m),p:s.p.map(p=>({...p,r:[...p.r]})),learned:new Map(s.learned),firstClean:new Set(s.firstClean),firstChanged:new Set(s.firstChanged)});
 function opportunity(s){return s.steps%2===0&&s.p[0].pc===466}
 function step(s,skip=false){const i=s.steps%2,q=s.p[i],r=q.r,o=(i?buyer:graph)[q.pc],m=s.m;if(!o||--q.credit<0||++s.steps>600000)throw Error("execution");if(!i)s.own++;if(!i&&q.pc===205&&!s.episodeOpen){s.episodeOpen=true;s.episodeStart=q.credit+1;}let n=o.next;switch(o.t){
 case"Const":r[o.dst]=o.value==="price"?price:o.value==="103+width"?103+w:o.value==="intercept"?b:o.value==="reward"?480:o.value;break;
 case"Read":r[o.dst]=m.get(r[o.address])??0;break;
 case"Write":{const k=r[o.address],v=r[o.value],old=m.get(k);m.set(k,v);if(!i&&q.pc===89){s.generation++;s.learned.clear();s.firstClean.clear();s.firstChanged.clear();}if(!i&&(q.pc===117||q.pc===131)&&k>=104&&k<=103+w){s.learned.set(k-100,old!==v);}if(!i&&q.pc===147){s.learned.delete(k-100);}if(i&&k===11&&v===0&&m.get(10)===2){s.repairSeen=true;}if(!i&&k===14&&v===1){const key=xs[s.receipt];if(!s.repairSeen&&s.generation>0){s.clean++;if(!s.firstClean.has(key)){s.uniqueClean++;s.firstClean.add(key);}if(s.learned.get(key)===true){s.changedClean++;if(!s.firstChanged.has(key)){s.uniqueChanged++;s.firstChanged.add(key);}}}s.repairSeen=false;if(s.episodeOpen){s.episodeCost+=s.episodeStart-q.credit;s.fitEpisode++;s.episodeOpen=false;}}if(!i&&k===13&&v!==target(s,xs[s.receipt]))throw Error("bad receipt");if(!i&&k===14&&v===1){s.receipt++;if(s.receipt<84){m.set(14,0);phase(s)}}if(i&&k===11&&v===0&&m.get(10)===2)s.reject++;if(!i&&k===77&&v===1)s.attempt++;if(!i&&k===30&&v===1)s.rebuild++;if(!i&&k===75&&v===1)s.anchor++;break;}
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
    const row={reg,w,price,schedule,a,ordinal,receipt:s.receipt,credit:r[1],prior:previous,local,priorLoss:r[1]<previous,localLoss:r[1]<local,horizons:{}};
    step(fit);step(skip,true);
    for(const h of [1,4,8,16]){
     while(fit.receipt<before.receipt+h)step(fit);while(skip.receipt<before.receipt+h)step(skip);
     const d={net:fit.p[0].credit-skip.p[0].credit,own:fit.own-skip.own,probes:fit.probes-skip.probes,sales:fit.sales-skip.sales,anchor:fit.anchor-skip.anchor,rebuild:fit.rebuild-skip.rebuild,reject:fit.reject-skip.reject};
     if(d.net!==480*d.sales-price*d.probes-d.own||d.sales!==0)throw Error("matched economics");
     row.horizons[h]=d;d.fitClean=fit.clean-before.clean;d.fitUniqueClean=fit.uniqueClean-before.uniqueClean;d.fitChangedClean=fit.changedClean-before.changedClean;d.fitUniqueChanged=fit.uniqueChanged-before.uniqueChanged;d.skipClean=skip.clean-before.clean;d.skipChangedClean=skip.changedClean-before.changedClean;d.fitEpisodeCost=fit.episodeCost-before.episodeCost;d.skipEpisodeCost=skip.episodeCost-before.episodeCost;d.fitEpisodes=fit.fitEpisode-before.fitEpisode;d.skipEpisodes=skip.fitEpisode-before.fitEpisode;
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
function screen(rows){
 const rules={
 all:()=>true,clean4:r=>r.horizons[4].fitClean>=2,changed4:r=>r.horizons[4].fitChangedClean>=2,unique4:r=>r.horizons[4].fitUniqueChanged>=2,changed8:r=>r.horizons[8].fitChangedClean>=3,unique8:r=>r.horizons[8].fitUniqueChanged>=3,
 clean8:r=>r.horizons[8].fitClean>=4
 };
 const out={n:rows.length};for(const [k,f] of Object.entries(rules)){const s={positiveSignal:0,winWithSignal:0,lossWithSignal:0,winWithout:0,lossWithout:0,netWith:0,netWithout:0,net4With:0};for(const r of rows){const d=r.horizons[16].net;if(f(r)){s.positiveSignal++;s[d>0?"winWithSignal":"lossWithSignal"]++;s.netWith+=d;s.net4With+=r.horizons[4].net;}else{s[d>0?"winWithout":"lossWithout"]++;s.netWithout+=d;}}out[k]=s;}return out;
}
const result=study(src);if(result.agg.n!==552||result.agg[16].net!==187024||result.agg[1].net!==-455604)throw Error("baseline mismatch");console.log(JSON.stringify({all:screen(result.rows),ordinary:screen(result.rows.filter(r=>!r.schedule.startsWith("shift_"))),composite:screen(result.rows.filter(r=>r.schedule.startsWith("shift_"))),horizons:result.agg,rows:result.rows},null,2));
