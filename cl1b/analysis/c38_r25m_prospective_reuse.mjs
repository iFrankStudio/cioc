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
 const out=[];let ordinal=0,previousEpisode=null;
 while(s.receipt<84){
  if(previousEpisode&&previousEpisode.mature===null&&s.receipt>=previousEpisode.receipt+4){if(s.receipt!==previousEpisode.receipt+4)throw Error('missed maturity');previousEpisode.mature={changed:s.generation>previousEpisode.generation?s.changedClean-previousEpisode.changedClean:0,clean:s.generation>previousEpisode.generation?s.clean-previousEpisode.clean:0,rebuild:s.generation>previousEpisode.generation};}
  if(opportunity(s)){
   ordinal++;
   if(s.receipt<=68){
    const before=clone(s),fit=clone(s),skip=clone(s),r=s.p[0].r,previous=s.m.get(221)??0,local=s.m.get(220)??0;
    const row={reg,w,price,schedule,a,ordinal,receipt:s.receipt,credit:r[1],prior:previous,local,priorLoss:r[1]<previous,localLoss:r[1]<local,past:previousEpisode?{elapsed:s.receipt-previousEpisode.receipt,mature:previousEpisode.mature!==null,changed:previousEpisode.mature?.changed??null,clean:previousEpisode.mature?.clean??null,rebuild:previousEpisode.mature?.rebuild??null}:null,horizons:{}};
    step(fit);step(skip,true);
    for(const h of [1,4,8,16]){
     while(fit.receipt<before.receipt+h)step(fit);while(skip.receipt<before.receipt+h)step(skip);
     const d={net:fit.p[0].credit-skip.p[0].credit,own:fit.own-skip.own,probes:fit.probes-skip.probes,sales:fit.sales-skip.sales,anchor:fit.anchor-skip.anchor,rebuild:fit.rebuild-skip.rebuild,reject:fit.reject-skip.reject};
     if(d.net!==480*d.sales-price*d.probes-d.own||d.sales!==0)throw Error("matched economics");
     row.horizons[h]=d;d.fitClean=fit.clean-before.clean;d.fitUniqueClean=fit.uniqueClean-before.uniqueClean;d.fitChangedClean=fit.changedClean-before.changedClean;d.fitUniqueChanged=fit.uniqueChanged-before.uniqueChanged;d.skipClean=skip.clean-before.clean;d.skipChangedClean=skip.changedClean-before.changedClean;d.fitEpisodeCost=fit.episodeCost-before.episodeCost;d.skipEpisodeCost=skip.episodeCost-before.episodeCost;d.fitEpisodes=fit.fitEpisode-before.fitEpisode;d.skipEpisodes=skip.fitEpisode-before.fitEpisode;
    }
    out.push(row);
   }
   previousEpisode={receipt:s.receipt,generation:s.generation,changedClean:s.changedClean,clean:s.clean,mature:null};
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
function report(result){
 const rows=result.rows;
 const orig=rows.filter(r=>r.ordinal<=2);
 if(orig.length!==552||orig.reduce((s,r)=>s+r.horizons[16].net,0)!==187024||orig.reduce((s,r)=>s+r.horizons[1].net,0)!==-455604)throw Error("original fork mismatch");
 if(rows.some(r=>r.past&&(r.past.mature!==(r.past.elapsed>=4)||r.past.mature&&(r.past.changed<0||r.past.changed>r.past.clean||r.past.clean>4))))throw Error("temporal invariant");
 function group(r){return !r.past?"first":!r.past.mature?"immature":!r.past.rebuild?"no_rebuild":r.past.changed>=2?"changed_ge2":"changed_lt2"}
 function summarize(rs){const s={n:rs.length,win:0,loss:0,tie:0,net:0,net4:0,net8:0};for(const r of rs){const v=r.horizons[16].net;s[v>0?"win":v<0?"loss":"tie"]++;s.net+=v;s.net4+=r.horizons[4].net;s.net8+=r.horizons[8].net;}return s}
 function tab(rs){const groups=["first","immature","no_rebuild","changed_ge2","changed_lt2"];return{all:summarize(rs),groups:Object.fromEntries(groups.map(g=>[g,summarize(rs.filter(r=>group(r)===g))])),mature:summarize(rs.filter(r=>r.past?.mature)),mature_rebuilt:summarize(rs.filter(r=>r.past?.mature&&r.past.rebuild))}}
 const rules={always:r=>true,block_mature_no_reuse:r=>!r.past?.mature||r.past.changed>=2,block_mature_no_rebuild:r=>!r.past?.mature||r.past.rebuild,block_mature_reused:r=>!r.past?.mature||r.past.changed<2,local_loss:r=>r.localLoss};
 const selected=rs=>Object.fromEntries(Object.entries(rules).map(([k,f])=>[k,{admit:summarize(rs.filter(f)),block:summarize(rs.filter(r=>!f(r)))}]));
 return{baseline:result.baseNet,worlds:result.n,original:summarize(orig),all:tab(rows),ordinary:tab(rows.filter(r=>!r.schedule.startsWith("shift_"))),composite:tab(rows.filter(r=>r.schedule.startsWith("shift_"))),selection: selected(rows),compositeSelection:selected(rows.filter(r=>r.schedule.startsWith("shift_")))};
}
const result=study(src);console.log(JSON.stringify({summary:report(result),rows:result.rows},null,2));
