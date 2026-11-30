#!/usr/bin/env node
import {readFileSync} from "node:fs";
let s=readFileSync(new URL("./cl1b_c37_r2_persistent_recipe_reuse.mjs",import.meta.url),"utf8");
s=s.slice(0,s.indexOf("const regimes="));
function r(a,b){if(!s.includes(a))throw Error("missing "+a);s=s.replace(a,b)}
r('modes=["reset","cache1","cache4","cache4_off"]','modes=["reset","recent","stale","random","recent_off"]');
r('assert(grammar.length===315,"grammar");','assert(grammar.length===315,"grammar");\nconst groups=[...new Set(grammar.map(g=>g.slice(0,3).join(",")))];const grouped=groups.map(k=>grammar.filter(g=>g.slice(0,3).join(",")===k));assert(groups.length===21&&grouped.every(g=>g.length===15),"group grammar");');
r('if(reg==="related"){','if(reg==="related"||reg==="interleaved"||reg==="shuffled"){');
r(' const prior=new Set();',' if(reg==="interleaved"){const a=order.slice();for(let i=0;i<8;i++){order[2*i]=a[i];order[2*i+1]=a[i+8]}}\n if(reg==="shuffled"){const sh=rng(seed^0x27d4eb2d);for(let i=order.length-1;i>0;i--){const j=sh(i+1);[order[i],order[j]]=[order[j],order[i]]}}\n const prior=new Set();');
r('const base=47,cap=136,slots=mode==="reset"?0:mode==="cache1"?1:4;','const base=47,cap=112,slots=0;let hint=null,selected=null,winner=null,hintWins=0,hintUses=0;const hr=rng(s.seed^0x6c8e9cf5);');
r('memory.length*7;','memory.length*7+(hint===null?0:1);');
r('function search(){let first="";for(const g of grammar){','function* ordered(){\n  if(hint!==null){pay("hint_read");selected=hint;hintUses++;if(mode!=="recent_off"){pay("group_order",2);yield* grouped[hint]}}\n  for(let i=0;i<groups.length;i++){pay("group_order",2);if(hint!==null&&mode!=="recent_off"&&i===hint)continue;yield* grouped[i]}\n }\n function search(){let first="";for(const g of ordered()){');
r('if(ok){pay("release",cache.length*2);cache=[];return}}','if(ok){pay("release",cache.length*2);cache=[];winner=groups.indexOf(k);pay("group_encode",3);return}}');
r('clear();const before=paid,oldAttempts=attempts;','clear();selected=null;winner=null;const before=paid,oldAttempts=attempts;');
r('if(slots&&!hit&&safe)store();','if(selected!==null&&selected===winner)hintWins++;\n  if(mode!=="reset"&&safe){pay("hint_policy");if(mode!=="stale"||hint===null){pay("hint_write");hint=mode==="random"?(pay("random",4),hr(groups.length)):winner;space()}}');
r('epochs.push({repeat:e.repeat,hit,used:hit&&mode!=="cache4_off",semantic,safe,setup,attempts:attempts-oldAttempts,good,bad,credit});','epochs.push({repeat:e.repeat,semantic,safe,setup,attempts:attempts-oldAttempts,good,bad,credit,selected,winner});');
r('clear();pay("memory_release",memory.length*7);memory=[];','clear();if(hint!==null){pay("hint_release");hint=null;}');
r('semanticErrors,evictions,learned,epochs,ledger};','semanticErrors,evictions,learned,epochs,ledger,hintWins,hintUses};');
// clear releases only transient state, not hint; all modes same group encoding charge.
r('pay("release",size()-base-memory.length*7);','pay("release",sample.length*4+recipe.length+cache.length*2);');


r('modes=["reset","recent","stale","random","recent_off"]','modes=["reset","recent","stale","two_mru","two_score","two_off"]');
r('reg==="related"||reg==="interleaved"||reg==="shuffled"','reg==="related"||reg==="interleaved"||reg==="shuffled"||reg==="late_novel"');
r(' if(reg==="interleaved"){',' if(reg==="late_novel"){const used=new Set(order.slice(0,8).map(g=>sigs.get(g.join(","))));const pool2=distinct.filter(g=>!used.has(sigs.get(g.join(","))));for(let i=8;i<16;i++)order[i]=pick(pool2);}\n if(reg==="interleaved"){');
r('let hint=null,selected=null,winner=null,hintWins=0,hintUses=0;const hr=rng(s.seed^0x6c8e9cf5);','let hint=null,selected=[],winner=null,hintWins=0,hintUses=0,bank=[],tried=[],misses=0;const two=mode.startsWith("two"),score=mode==="two_score";');
r('+(hint===null?0:1);','+(hint===null?0:1)+bank.length*2+selected.length;');
const start=s.indexOf("function* ordered(){"),end=s.indexOf("function search(){",start);
s=s.slice(0,start)+`function* ordered(){
  if(two){
   // MRU order stored in bank; score variant compares at most two records.
   for(const x of bank){pay("hint_read",2);pay("hint_policy");if(!score||x.score>=0){pay("hint_select");selected.push(x.id);space()}}
   if(score&&selected.length===2){pay("priority_compare",3);if(bank.find(x=>x.id===selected[0]).score<bank.find(x=>x.id===selected[1]).score){pay("priority_swap",2);selected.reverse()}}
  }else if(hint!==null){pay("hint_read");pay("hint_select");selected.push(hint);space()}
  hintUses+=selected.length;
  if(mode!=="two_off")for(const id of selected){pay("group_order",2);tried.push(id);yield* grouped[id]}
  for(let i=0;i<groups.length;i++){pay("group_order",2);
   let skip=false;if(mode!=="two_off")for(const id of selected){pay("group_skip");if(i===id){skip=true;break}}
   if(!skip)yield* grouped[i]}
 }
 `+s.slice(end);
r('selected=null;winner=null;','selected=[];tried=[];winner=null;');
const u=s.indexOf('if(selected!==null&&selected===winner)'),v=s.indexOf('  const setup=',u);
if(u<0||v<0)throw Error("update");
s=s.slice(0,u)+`if(selected.includes(winner))hintWins++;
  misses+=tried.filter(id=>id!==winner).length;
  if(two&&safe){
   // Relevance changes only on actual tested failed groups or verified winner.
   // Two MRU/off have identical update rule (different search order may
   // select different equivalent descriptors).
   if(score)for(const x of bank){
    pay("hint_read",2);pay("hint_policy",2);
    let tested=false;for(const id of tried){pay("compare");if(id===x.id){tested=true;break}}
    pay("compare");const delta=x.id===winner?1:tested?-1:0;
    if(delta){pay("score_update",3);x.score=Math.max(-2,Math.min(3,x.score+delta))}
   }
   let idx=-1;for(let i=0;i<bank.length;i++){pay("hint_read");pay("compare");if(bank[i].id===winner){idx=i;break}}
   if(idx>=0){pay("hint_reorder",2);const [x]=bank.splice(idx,1);bank.unshift(x)}
   else{
    if(bank.length===2){pay("hint_evict",2);bank.pop()}
    pay("hint_write",2);bank.unshift({id:winner,score:0})
   }
   space();
  }else if(mode!=="reset"&&safe){pay("hint_policy");if(mode!=="stale"||hint===null){pay("hint_write");hint=winner;space()}}
  pay("hint_release",selected.length);selected=[];
 `+s.slice(v);
r('selected,winner});','selected:tried.slice(),winner});');
r('if(hint!==null){pay("hint_release");hint=null;}','if(hint!==null){pay("hint_release");hint=null;}pay("hint_release",bank.length*2);bank=[];');
r('hintWins,hintUses};','hintWins,hintUses,misses};');


r('+bank.length*2+selected.length;', '+bank.length*2+selected.length+tried.length;');
r('tried.push(id);yield* grouped[id]', 'pay("attempt_record");tried.push(id);space();yield* grouped[id]');
r('for(const id of tried){pay("compare");', 'for(const id of tried){pay("attempt_read");pay("compare");');
r('pay("hint_release",selected.length);selected=[];', 'pay("hint_release",selected.length+tried.length);selected=[];');
r('selected:tried.slice(),winner});','selected:tried.slice(),winner});tried=[];');


r('modes=["reset","recent","stale","two_mru","two_score","two_off"]','modes=["reset","two_mru","screen","two_screen","two_screen_off","two_inverse"]');
r('function world(seed,reg,h,initial){','function world(seed,reg,h,initial,probe){');
r('const seen=new Set(checks.map(x=>x.join(",")));','const seen=new Set(checks.map(x=>x.join(",")));if(probe==="fixed")seen.add("2,7,23");');
r('const train=Array.from({length:8},()=>point(q)),requests=','const randomTrain=Array.from({length:8},()=>point(q)),train=probe==="fixed"?[[2,7,23],...randomTrain.slice(1)]:randomTrain,requests=');
r('return {seed,reg,h,initial,epochs};','return {seed,reg,h,initial,probe,epochs};');
r('const two=mode.startsWith("two"),score=mode==="two_score";','const two=mode.startsWith("two"),score=false,screen=mode==="screen"||mode==="two_screen"||mode==="two_screen_off"||mode==="two_inverse",inverse=mode==="two_inverse";let screened=0,pruned=0,groupPruned=0,inv=[],witness=[];');
r('+tried.length;','+tried.length+inv.length+witness.length;');
r('if(mode!=="two_off")','if(mode!=="two_screen_off")');
r('if(mode!=="two_off")','if(mode!=="two_screen_off")');
// The screen is sound for exact arithmetic. Every candidate admitted by the
// inverse necessary test still undergoes forward check and full validation.
const startSearch=s.indexOf('function search(){'),endSearch=s.indexOf(' function store(){',startSearch);
if(startSearch<0||endSearch<0)throw Error("search bounds");
s=s.slice(0,startSearch)+`function search(){
 let first="",blocked=false,h=0;
 if(screen){pay("sample_read",4);pay("witness_write",4);witness=[...sample[0].x,sample[0].y];space();}
 if(inverse){
  const y=witness[3];
  // h + x, h - x, x - h, h * x, h + h, h - h, h * h.
  // Inversion uses a priced abstract signed integer quotient+remainder.
  // No division for zero factors; y=0 disables group pruning because h-h=0.
  if(y!==0){
   for(let i=0;i<3;i++){
    pay("witness_read");const x=witness[i];
    for(const v of [y-x,y+x,x-y]){pay("alu");pay("inverse_write");inv.push(v);space()}
    pay("compare");if(x!==0){pay("divmod",4);pay("compare");if(y%x===0){pay("inverse_write");inv.push(y/x);space()}}
   }
   pay("divmod",4);pay("compare");if(y%2===0){pay("inverse_write");inv.push(y/2);space()}
  }
 }
 for(const g of ordered()){
  const k=g.slice(0,3).join(",");
  if(screen){
   pay("group");
   if(first!==k){
    pay("release",cache.length*2);cache=[];first=k;blocked=false;
    pay("enumerate_first",3);pay("witness_read",2);pay("decode");pay("dispatch");pay("alu");
    h=ops[g[0]](witness[g[1]],witness[g[2]]);
    if(inverse&&witness[3]!==0){
     pay("alu");pay("compare");let ok=h*h===witness[3];
     for(const v of inv){if(ok)break;pay("inverse_read");pay("compare");if(v===h)ok=true}
     blocked=!ok;if(blocked)groupPruned++;
    }
   }
   if(blocked){pay("skip_candidate");pruned++;continue}
   // Fast first-example test before allocating a full candidate descriptor.
   pay("enumerate_second",3);pay("witness_read",2);pay("decode");pay("dispatch");pay("alu");pay("compare");screened++;
   const v=i=>i===3?h:witness[i];
   if(ops[g[3]](v(g[4]),v(g[5]))!==witness[3]){pruned++;continue}
   pay("recipe_write",6);attempts++;recipe=g.slice();space();
  }else{
   pay("enumerate",7);attempts++;recipe=g.slice();space();pay("group");
   if(first!==k){pay("release",cache.length*2);cache=[];first=k}
  }
  let ok=true;
  // The screening witness is index zero. Cache is lazy and indexed from
  // first remaining sample, avoiding hidden writes of untested values.
  for(let i=screen?1:0;i<sample.length;i++){
   const v=sample[i],j=i-(screen?1:0);pay("sample_read",4);pay("cache_test");
   if(j>=cache.length){pay("decode");pay("dispatch");pay("alu");pay("cache_write",2);cache.push(ops[g[0]](v.x[g[1]],v.x[g[2]]));space()}
   pay("cache_read");pay("decode");pay("dispatch");pay("alu");const rr=[...v.x,cache[j]],y=ops[g[3]](rr[g[4]],rr[g[5]]);pay("compare");if(y!==v.y){ok=false;break}
  }
  if(ok){pay("release",cache.length*2+inv.length+witness.length);cache=[];inv=[];witness=[];winner=groups.indexOf(k);pay("group_encode",3);return}
 }
 throw Error("no candidate")
 }
 `+s.slice(endSearch);
// Uniform cap enlarged to accommodate inverse list; all modes keep actual use.
r('const base=47,cap=112','const base=47,cap=136');
r('hintWins,hintUses,misses};','hintWins,hintUses,misses,screened,pruned,groupPruned};');


r('modes=["reset","two_mru","screen","two_screen","two_screen_off","two_inverse"]','modes=["reset","two_mru","screen","two_screen","two_screen_off","inverse_only","two_inverse","two_inverse_expensive"]');
r('screen=mode==="screen"||mode==="two_screen"||mode==="two_screen_off"||mode==="two_inverse",inverse=mode==="two_inverse"','screen=mode==="screen"||mode==="two_screen"||mode==="two_screen_off"||mode.includes("inverse"),inverse=mode.includes("inverse")');
r('}else if(mode!=="reset"&&safe){pay("hint_policy");if(mode!=="stale"||hint===null){pay("hint_write");hint=winner;space()}}','}');
r('pay("divmod",4);','pay("divmod",mode==="two_inverse_expensive"?32:4);');
r('pay("divmod",4);','pay("divmod",mode==="two_inverse_expensive"?32:4);');

const tail="\nconst regimes=[\"related\",\"interleaved\",\"shuffled\",\"novel\",\"late_novel\"],scenarios=[];\nfor(const seed of [8861,8999,9109,9239,9371,9497])for(const reg of regimes)for(const h of [16,128])for(const initial of [8000,100000])for(const probe of [\"random\",\"fixed\"])scenarios.push(world(seed,reg,h,initial,probe));\nconst rows=scenarios.map(s=>{assert(s.epochs.every(e=>!e.repeat),\"novel only\");return {seed:s.seed,reg:s.reg,h:s.h,initial:s.initial,probe:s.probe,arms:Object.fromEntries(modes.map(m=>[m,run(s,m)]))}});\nfunction agg(rs){return Object.fromEntries(modes.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h).length,netPositive:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h&&r.arms[m].credit>=r.initial).length,setup:rs.reduce((n,r)=>n+r.arms[m].epochs.reduce((a,e)=>a+e.setup,0),0),net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),peak:Math.max(...rs.map(r=>r.arms[m].peak)),attempts:rs.reduce((n,r)=>n+r.arms[m].attempts,0),semanticErrors:rs.reduce((n,r)=>n+r.arms[m].semanticErrors,0),screened:rs.reduce((n,r)=>n+r.arms[m].screened,0),pruned:rs.reduce((n,r)=>n+r.arms[m].pruned,0),groupPruned:rs.reduce((n,r)=>n+r.arms[m].groupPruned,0)}]))}\nconst high=rows.filter(r=>r.initial===100000),low=rows.filter(r=>r.initial===8000);\nconst summary={worlds:rows.length*modes.length,paired:rows.length,offersPerArm:rows.reduce((n,r)=>n+16*r.h,0),all:agg(rows),high:agg(high),low:agg(low),groups:Object.fromEntries(regimes.map(k=>[k,agg(high.filter(r=>r.reg===k))])),probes:Object.fromEntries([\"random\",\"fixed\"].map(k=>[k,agg(high.filter(r=>r.probe===k))])),wins:Object.fromEntries(modes.map(m=>[m,high.filter(r=>r.arms[m].paid<r.arms.two_mru.paid).length])),invVsScreen:high.filter(r=>r.arms.two_inverse.paid<r.arms.two_screen.paid).length};\nconst report={tier:\"NON_NATIVE_OBSERVATION_CONSTRAINED_SEARCH\",summary,rows,scenarios};\n";
console.log(JSON.stringify(new Function(s.replace(/^#![^\n]*\n/,"")+tail+"\nreturn report;")(),null,2));
