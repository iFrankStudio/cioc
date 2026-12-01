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


r('function val(g,x){','function val(g,x){if(!Array.isArray(g))return outsideVal(g,x);');
r('throw Error("no candidate")','pay("release",cache.length*2+inv.length+witness.length+recipe.length);cache=[];inv=[];witness=[];recipe=[];return false');
r('learned++;pay("release",sample.length*4);sample=[];','if(recipe.length)learned++;pay("release",sample.length*4);sample=[];');
r('let safe=true;for(const x of checks){const y=observe(e,x),a=evalPacked(recipe,x);pay("compare");if(y!==a)safe=false}','let safe=recipe.length===6;if(safe)for(const x of checks){const y=observe(e,x),a=evalPacked(recipe,x);pay("compare");if(y!==a)safe=false}');
r('const semantic=sigs.get(recipe.join(","))===e.key;if(!semantic)semanticErrors++;','const semantic=safe&&sigs.get(recipe.join(","))===e.key;if(safe&&!semantic)semanticErrors++;');


r('const setup=paid-before;let good=0,bad=0;for(const x of e.requests)', `if(!safe&&mode==="two_inverse_hybrid"){
    // Search exhausted or failed validation. Release transient search state,
    // retain only grammar memory; direct has same available private balance.
    tried=[];clear();
    const priorPaid=paid-before;const d=direct({...s,initial:credit,epochs:[e]},"direct_compact");
    credit=d.credit;paid+=d.paid;earned+=20*d.correct;correct+=d.correct;wrong+=d.wrong;
    observations+=d.observations;semanticErrors+=d.semanticErrors;
    for(const [k,n] of Object.entries(d.ledger))ledger[k]=(ledger[k]??0)+n;
    peak=Math.max(peak,d.peak+bank.length*2);assert(peak<=136,"hybrid storage");
    if(d.dead)throw STOP;
    const z=d.epochs[0];epochs.push({repeat:e.repeat,semantic:z.safe&&d.semanticErrors===0,safe:z.safe,setup:priorPaid+z.setup,attempts:attempts-oldAttempts,good:z.good,bad:z.bad,credit,selected:[],winner:null,fallback:true});continue;
   }
   const setup=paid-before;let good=0,bad=0;for(const x of e.requests)`);

const tail="\nconst modes6=[\"two_inverse\",\"two_inverse_expensive\",\"direct\",\"direct_expensive\",\"direct_gate\"];\nconst points=[];\nfor(let n=0;n<=4;n++)for(let i=0;i<=n;i++)for(let j=0;j<=n-i;j++)points.push([i,j,n-i-j]);\nconst index=new Map(points.map((p,i)=>[p.join(\",\"),i]));\nassert(points.length===35,\"simplex\");\nconst fact=[1,1,2,6,24],st=[[1],[0,1],[0,-1,1],[0,2,-3,1],[0,-6,11,-6,1]];\nfunction outsideVal(g,x){\n if(g.kind===\"poly\")return g.terms.reduce((n,[c,i,j,k])=>n+c*x[0]**i*x[1]**j*x[2]**k,0);\n if(g.kind===\"degree5\")return x[0]*(x[0]-1)*(x[0]-2)*(x[0]-3)*(x[0]-4)+x[1];\n if(g.kind===\"piecewise\")return x[0]>=0?x[1]+x[2]:x[1]-x[2];\n throw Error(\"target\");\n}\nfunction targetKey(g){if(Array.isArray(g))return sigs.get(g.join(\",\"));const out=[];for(let i=-2;i<=2;i++)for(let j=-2;j<=2;j++)for(let k=-2;k<=2;k++)out.push(outsideVal(g,[i,j,k]));return out.join(\",\")}\nconst known=new Set(sigs.values());\nfunction scenarios6(){\n const result=[];\n for(const seed of [9601,9733,9851,9973,10091,10211])for(const regime of [\"related\",\"novel\",\"extended\",\"mixed\",\"unsupported\"])for(const h of [16,128])for(const initial of [8000,100000]){\n  const w=world(seed,regime===\"related\"?\"related\":\"novel\",h,initial,\"random\"),rr=rng(seed^0x1a2b3c4d),seen=new Set();\n  for(let i=0;i<w.epochs.length;i++){\n   const e=w.epochs[i];\n   if(regime===\"extended\"||(regime===\"mixed\"&&i%2===1)){\n    let g,key;do{\n     const terms=[[2+rr(4),0,0,0]],used=new Set([\"0,0,0\"]);\n     for(let j=0;j<2;j++){let p;do{p=points[1+rr(34)]}while(used.has(p.join(\",\")));used.add(p.join(\",\"));terms.push([(rr(2)?1:-1)*(1+rr(3)),...p])}\n     g={kind:\"poly\",terms};key=targetKey(g);\n    }while(known.has(key)||seen.has(key));e.g=g;e.key=key;\n   }else if(regime===\"unsupported\"&&i%2===1){e.g={kind:i%4===1?\"degree5\":\"piecewise\"};e.key=targetKey(e.g)}\n   seen.add(e.key);\n  }\n  result.push({...w,regime});\n }\n return result;\n}\nfunction direct(s,mode){\n let credit=s.initial,paid=0,earned=0,correct=0,wrong=0,abstained=0,dead=false,peak=0,accepted=0,rejected=0,semanticErrors=0,observations=0;\n const ledger={},epochs=[];let dif=[],coef=[],terms=[],powers=[];\n const pay=(k,n=1)=>{assert(Number.isSafeInteger(n)&&n>=0,\"charge\");if(credit<n)throw STOP;credit-=n;paid+=n;ledger[k]=(ledger[k]??0)+n};\n const space=()=>{const n=47+dif.length+coef.length+terms.length*4+powers.length;peak=Math.max(peak,n);assert(n<=136,\"capacity \"+n)};\n function clear(){pay(\"release\",dif.length+coef.length+terms.length*4+powers.length);dif=[];coef=[];terms=[];powers=[]}\n function observe(e,x){pay(\"observe\",6);observations++;return val(e.g,x)}\n function indexOf(p){pay(\"index\",3);return index.get(p.join(\",\"))}\n function identify(e){\n  for(const p of points){pay(\"coordinate\",3);const y=observe(e,p);pay(\"difference_write\");dif.push(y);space()}\n  // Backward differences along each axis, descending coordinate to avoid\n  // overwriting the previous value within a pass. Triangular grid is closed.\n  for(let axis=0;axis<3;axis++)for(let pass=1;pass<=4;pass++)for(let n=4;n>=0;n--)for(const p of points){\n   pay(\"loop\");if(p[0]+p[1]+p[2]!==n||p[axis]<pass)continue;\n   const q=p.slice();q[axis]--;pay(\"alu\");const i=indexOf(p),j=indexOf(q);\n   pay(\"difference_read\",2);pay(\"alu\");pay(\"difference_write\");dif[i]-=dif[j];\n  }\n  coef=Array(35).fill(0);pay(\"coefficient_init\",35);space();\n  for(let t=0;t<points.length;t++){\n   const p=points[t];pay(\"difference_read\");const d=dif[t];pay(\"compare\");if(d===0)continue;\n   pay(\"factor_read\",3);pay(\"alu\",2);const den=fact[p[0]]*fact[p[1]]*fact[p[2]];\n   pay(\"divmod\",mode===\"direct_expensive\"?32:4);pay(\"compare\");if(d%den!==0)return false;\n   const c=d/den;\n   for(let i=0;i<=p[0];i++)for(let j=0;j<=p[1];j++)for(let k=0;k<=p[2];k++){\n    pay(\"basis_read\",3);pay(\"alu\",3);const v=c*st[p[0]][i]*st[p[1]][j]*st[p[2]][k];pay(\"compare\");if(v===0)continue;\n    const q=indexOf([i,j,k]);pay(\"coefficient_read\");pay(\"alu\");pay(\"coefficient_write\");coef[q]+=v;\n   }\n  }\n  pay(\"release\",dif.length);dif=[];\n  // Compact sparse monomial representation, refuse oversized structures.\n  for(let i=0;i<coef.length;i++){\n   pay(\"coefficient_read\");pay(\"compare\");if(coef[i]===0)continue;\n   pay(\"capacity_check\");if(47+coef.length+(terms.length+1)*4>136)return false;\n   pay(\"term_write\",4);terms.push([coef[i],...points[i]]);space();\n  }\n  pay(\"release\",coef.length);coef=[];return true;\n }\n function engine(x){\n  pay(\"input\",3);let y=0;\n  // No free exponentiation; explicit repeated multiplication. Skip factors\n  // with exponent zero and avoid multiplication by +/-1 when possible.\n  for(const t of terms){\n   pay(\"term_read\",4);let v=t[0];\n   for(let axis=0;axis<3;axis++){\n    pay(\"exponent_test\");for(let j=0;j<t[axis+1];j++){pay(\"alu\");v*=x[axis];}\n   }\n   pay(\"alu\");y+=v;\n  }\n  return y;\n }\n function audit(e){\n  // observer only, not a guest check or decision\n  for(let i=-2;i<=2;i++)for(let j=-2;j<=2;j++)for(let k=-2;k<=2;k++){\n   const x=[i,j,k],v=terms.reduce((n,[c,a,b,d])=>n+c*x[0]**a*x[1]**b*x[2]**d,0);\n   if(v!==val(e.g,x))return false;\n  }return true;\n }\n try{\n for(const e of s.epochs){\n  clear();const before=paid;let safe=identify(e);\n  if(safe)for(const x of [...e.train,...checks]){const y=observe(e,x),v=engine(x);pay(\"compare\");if(y!==v){safe=false;break}}\n  if(safe){accepted++;if(!audit(e))semanticErrors++;}else rejected++;\n  const setup=paid-before;let good=0,bad=0,skip=0;\n  for(const x of e.requests){\n   pay(\"policy\");if(!safe){pay(\"abstain\");abstained++;skip++;continue}\n   const v=engine(x);\n   if(mode===\"direct_gate\"){const expected=observe(e,x);pay(\"compare\");if(v!==expected){pay(\"abstain\");abstained++;skip++;continue}}\n   pay(\"publish\");pay(\"feedback\");\n   if(v===val(e.g,x)){correct++;good++;earned+=20;credit+=20}else{wrong++;bad++}\n  }\n  epochs.push({setup,good,bad,skip,safe,credit,terms:terms.length,kind:Array.isArray(e.g)?\"grammar\":e.g.kind});\n }clear();\n }catch(e){if(e!==STOP)throw e;dead=true}\n assert(credit===s.initial+earned-paid&&credit>=0,\"ledger\");\n assert(Object.values(ledger).reduce((a,b)=>a+b,0)===paid,\"ledger sum\");\n return {credit,paid,correct,wrong,dead,peak,accepted,rejected,semanticErrors,observations,abstained,epochs,ledger};\n}\nconst scenarios=scenarios6();\nconst rows=scenarios.map(s=>({seed:s.seed,reg:s.regime,h:s.h,initial:s.initial,arms:Object.fromEntries(modes6.map(m=>[m,m.startsWith(\"two_\")?run(s,m):direct(s,m)]))}));\nfunction agg(rs){return Object.fromEntries(modes6.map(m=>[m,{paid:rs.reduce((n,r)=>n+r.arms[m].paid,0),correct:rs.reduce((n,r)=>n+r.arms[m].correct,0),wrong:rs.reduce((n,r)=>n+r.arms[m].wrong,0),complete:rs.filter(r=>!r.arms[m].dead).length,fullCorrect:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h).length,nonnegative:rs.filter(r=>!r.arms[m].dead&&r.arms[m].correct===16*r.h&&r.arms[m].credit>=r.initial).length,setup:rs.reduce((n,r)=>n+r.arms[m].epochs.reduce((a,e)=>a+e.setup,0),0),net:rs.reduce((n,r)=>n+r.arms[m].credit-r.initial,0),peak:Math.max(...rs.map(r=>r.arms[m].peak)),semanticErrors:rs.reduce((n,r)=>n+r.arms[m].semanticErrors,0),rejected:rs.reduce((n,r)=>n+r.arms[m].epochs.filter(e=>!e.safe).length,0)}]))}\nconst high=rows.filter(r=>r.initial===100000);\nconst summary={worlds:rows.length*modes6.length,paired:rows.length,offersPerArm:rows.reduce((n,r)=>n+16*r.h,0),all:agg(rows),high:agg(high),groups:Object.fromEntries([\"related\",\"novel\",\"extended\",\"mixed\",\"unsupported\"].map(k=>[k,agg(high.filter(r=>r.reg===k))]))};\nconst report={tier:\"NON_NATIVE_DIRECT_POLYNOMIAL_IDENTIFICATION\",summary,rows,scenarios};\n";

let t=tail;
function tR(a,b){if(!t.includes(a))throw Error("missing tail "+a);t=t.replace(a,b)}
tR('["two_inverse","two_inverse_expensive","direct","direct_expensive","direct_gate"]','["two_inverse","two_inverse_expensive","direct","direct_expensive","direct_gate","direct_compact","compact_gate","two_inverse_hybrid"]');
tR('for(let axis=0;axis<3;axis++)for(let pass=1;pass<=4;pass++)for(let n=4;n>=0;n--)for(const p of points){', 'if(!mode.includes("compact"))for(let axis=0;axis<3;axis++)for(let pass=1;pass<=4;pass++)for(let n=4;n>=0;n--)for(const p of points){');
tR('  coef=Array(35).fill(0);', `  else for(let axis=0;axis<3;axis++)for(let pass=1;pass<=4;pass++)for(let v=4;v>=pass;v--)for(let j=0;j<=4-v;j++)for(let k=0;k<=4-v-j;k++){
   // Visit exactly the updated lattice sites. Order descending on the
   // current axis; other axes arbitrary. No future target information.
   pay("loop",5);const p=[0,0,0];p[axis]=v;p[(axis+1)%3]=j;p[(axis+2)%3]=k;
   const q=p.slice();q[axis]--;pay("alu");const i=indexOf(p),l=indexOf(q);
   pay("difference_read",2);pay("alu");pay("difference_write");dif[i]-=dif[l];
  }
  coef=Array(35).fill(0);`);
tR('if(mode==="direct_gate")','if(mode==="direct_gate"||mode==="compact_gate")');
tR('const summary={worlds:', 'const summary={worlds:');


tR('["two_inverse","two_inverse_expensive","direct","direct_expensive","direct_gate","direct_compact","compact_gate","two_inverse_hybrid"]','["two_inverse","two_inverse_hybrid","direct_compact","newton_full","newton_layered","newton_layered_gate","newton_layered_expensive"]');
tR('[9601,9733,9851,9973,10091,10211]','[10301,10427,10531,10639,10753,10867]');
tR('["related","novel","extended","mixed","unsupported"]','["related","novel","extended","mixed","unsupported","alias"]');
tR(' if(g.kind==="poly")',' if(g.kind==="alias")return val(g.base,x)+(x.every((v,i)=>v===g.trap[i])?1:0);\n if(g.kind==="poly")');
tR('   seen.add(e.key);','   if(regime==="alias"&&i%2===1){const trap=e.requests.find(x=>!index.has(x.join(",")));assert(trap,"alias point");e.g={kind:"alias",base:e.g,trap};e.key=targetKey(e.g)}\n   seen.add(e.key);');
tR('const ledger={},epochs=[];let dif=[],coef=[],terms=[],powers=[];','const ledger={},epochs=[];let dif=[],coef=[],terms=[],powers=[],degree=4;const newton=mode.startsWith("newton"),layered=mode.includes("layered");');
tR(' function identify(e){', ` function identifyNewton(e){
  // Newton coefficients a_p = f(p) - sum_{q<p} a_q prod binom(p_i,q_i).
  // Integer grid, total degree <=4. Sequential triangular extension.
  // Meter every scanned coefficient, including zero entries and comparisons.
  const choose=[[1],[1,1],[1,2,1],[1,3,3,1],[1,4,6,4,1]];
  function predicts(x){
   // Evaluate Newton basis at a signed check input, using recurrence
   // binom(x,j)=binom(x,j-1)*(x-j+1)/j.
   const v=[];
   for(let axis=0;axis<3;axis++){
    let z=1;pay("basis_write");v.push(z);powers.push(z);space();
    for(let j=1;j<=degree;j++){
     pay("alu",3);const num=z*(x[axis]-j+1);
     pay("divmod",mode.includes("expensive")?32:4);assert(num%j===0,"binomial");z=num/j;
     pay("basis_write");v.push(z);powers.push(z);space();
    }
   }
   let y=0;
   for(let i=0;i<dif.length;i++){
    pay("difference_read");pay("compare");if(dif[i]===0)continue;
    const p=points[i],stride=degree+1;pay("basis_read",3);pay("alu",4);
    y+=dif[i]*v[p[0]]*v[stride+p[1]]*v[2*stride+p[2]];
   }
   pay("release",v.length);powers.length-=v.length;return y;
  }
  // Fixed checks stored as outputs; coordinates from fixed authored set.
  for(const x of checks){const y=observe(e,x);pay("check_write");powers.push(y);space();}
  let pass=false;
  for(degree=0;degree<=4;degree++){
   while(dif.length<points.length){
    const p=points[dif.length];pay("degree_test",3);if(p[0]+p[1]+p[2]>degree)break;
    pay("coordinate",3);let v=observe(e,p);
    for(let j=0;j<dif.length;j++){
     pay("difference_read");pay("compare");if(dif[j]===0)continue;
     const q=points[j];pay("compare",3);if(q.some((n,i)=>n>p[i]))continue;
     pay("basis_read",3);pay("alu",4);v-=dif[j]*choose[p[0]][q[0]]*choose[p[1]][q[1]]*choose[p[2]][q[2]];
    }
    pay("difference_write");dif.push(v);space();
   }
   if(!layered&&degree<4)continue;
   pass=true;for(let j=0;j<checks.length;j++){
    const y=predicts(checks[j]);pay("check_read");pay("compare");if(y!==powers[j]){pass=false;break}
   }
   // A low-degree candidate must also pass all 8 additional paid samples.
   // Failed low-degree fit escalates, not silently abstains.
   if(pass){
    for(const x of e.train){const y=observe(e,x),v=predicts(x);pay("compare");if(y!==v){pass=false;break}}
   }
   if(pass)break;
  }
  pay("release",powers.length);powers=[];
  return pass;
 }
 function identify(e){if(newton)return identifyNewton(e);`);
tR('let safe=identify(e);\n  if(safe)for','let safe=identify(e);\n  if(safe&&!newton)for');
tR(' function engine(x){\n  pay("input",3);let y=0;', ` function engine(x){
  pay("input",3);let y=0;
  if(newton){
   const stride=degree+1;
   for(let axis=0;axis<3;axis++){let z=1;pay("basis_write");powers.push(z);space();for(let j=1;j<=degree;j++){pay("alu",3);const num=z*(x[axis]-j+1);pay("divmod",mode.includes("expensive")?32:4);assert(num%j===0,"binomial production");z=num/j;pay("basis_write");powers.push(z);space()}}
   for(let i=0;i<dif.length;i++){pay("difference_read");pay("compare");if(dif[i]===0)continue;const p=points[i];pay("basis_read",3);pay("alu",4);y+=dif[i]*powers[p[0]]*powers[stride+p[1]]*powers[2*stride+p[2]];}
   pay("release",powers.length);powers=[];return y;
  }`);
tR('const x=[i,j,k],v=terms.reduce((n,[c,a,b,d])=>n+c*x[0]**a*x[1]**b*x[2]**d,0);','const x=[i,j,k],bin=(x,n)=>{let r=1;for(let j=1;j<=n;j++)r=r*(x-j+1)/j;return r};const v=newton?dif.reduce((n,c,j)=>n+c*points[j].reduce((p,a,k)=>p*bin(x[k],a),1),0):terms.reduce((n,[c,a,b,d])=>n+c*x[0]**a*x[1]**b*x[2]**d,0);');
tR('if(mode==="direct_gate"||mode==="compact_gate")','if(mode==="direct_gate"||mode==="compact_gate"||mode==="newton_layered_gate")');
tR('terms:terms.length,kind:','terms:newton?dif.filter(x=>x!==0).length:terms.length,degree:newton?Math.min(degree,4):4,kind:');
tR('["related","novel","extended","mixed","unsupported"].map(k=>','["related","novel","extended","mixed","unsupported","alias"].map(k=>');
tR('NON_NATIVE_DIRECT_POLYNOMIAL_IDENTIFICATION','NON_NATIVE_HIERARCHICAL_NEWTON');


tR('["two_inverse","two_inverse_hybrid","direct_compact","newton_full","newton_layered","newton_layered_gate","newton_layered_expensive"]','["two_inverse","two_inverse_hybrid","direct_compact","newton_full","newton_layered","newton_layered_gate","newton_layered_expensive","newton_full_mono","newton_layered_mono","newton_layered_mono_gate"]');
tR('layered=mode.includes("layered");','layered=mode.includes("layered"),mono=mode.includes("mono");');
tR('function identify(e){if(newton)return identifyNewton(e);','function identify(e){if(newton){const ok=identifyNewton(e);if(!ok||!mono)return ok;return convert();}');
const cStart=t.indexOf('  coef=Array(35).fill(0);'),cEnd=t.indexOf('\n function engine(x)',cStart);
if(cStart<0||cEnd<0)throw Error("conversion bounds");
const cv=t.slice(cStart,cEnd);
t=t.slice(0,cStart)+'  return convert();\n }\n function convert(){\n'+cv.replace('t<points.length','t<dif.length')+t.slice(cEnd);
tR('  if(newton){\n   const stride=degree+1;', '  if(newton&&!mono){\n   const stride=degree+1;');
tR('const v=newton?dif.reduce','const v=newton&&!mono?dif.reduce');
tR('mode==="newton_layered_gate")','mode==="newton_layered_gate"||mode==="newton_layered_mono_gate")');
tR('terms:newton?dif.filter(x=>x!==0).length:terms.length','terms:newton&&!mono?dif.filter(x=>x!==0).length:terms.length');
// Explicit adversarial point audit: the target is defined as base +1 at
// its trap. Check actual candidate at this point without changing policy.
tR('  for(let i=-2;i<=2;i++)for(let j=-2;j<=2;j++)for(let k=-2;k<=2;k++){\n   const x=[i,j,k],bin=', '  const auditPoints=[];for(let i=-2;i<=2;i++)for(let j=-2;j<=2;j++)for(let k=-2;k<=2;k++)auditPoints.push([i,j,k]);if(e.g.kind==="alias")auditPoints.push(e.g.trap);\n  for(const x of auditPoints){\n   const bin=');
r('const semantic=safe&&sigs.get(recipe.join(","))===e.key;if(safe&&!semantic)semanticErrors++;','const semantic=safe&&sigs.get(recipe.join(","))===e.key&&(!(e.g.kind==="alias")||val(recipe,e.g.trap)===val(e.g,e.g.trap));if(safe&&!semantic)semanticErrors++;');

console.log(JSON.stringify(new Function(s.replace(/^#![^\n]*\n/,"")+t+"\nreturn report;")(),null,2));
