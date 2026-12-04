function build(){
 const g=[],l={};const mark=k=>l[k]=g.length,e=(t,o={})=>g.push({t,...o}),C=(dst,value,next=g.length+1)=>e("Const",{dst,value,next}),R=(dst,address,next=g.length+1)=>e("Read",{dst,address,next}),W=(address,value,next=g.length+1)=>e("Write",{address,value,next}),A=(dst,lhs,rhs,next=g.length+1)=>e("Add",{dst,lhs,rhs,next}),S=(dst,lhs,rhs,next=g.length+1)=>e("Sub",{dst,lhs,rhs,next}),L=(dst,lhs,rhs,next=g.length+1)=>e("LessThan",{dst,lhs,rhs,next}),B=(test,nonzero,zero)=>e("Branch",{test,nonzero,zero}),read=(dst,k,next)=>{C(3,k);R(dst,3,next??g.length+1)},write=(reg,k,next)=>{C(3,k);W(3,reg,next??g.length+1)},put=(k,v,next)=>{C(0,v);write(0,k,next)},jump=next=>C(3,0,next),P=(node,target,next=g.length+1)=>e("PatchNext",{node,target,next}),arith=(d,next)=>e(d>=4?"LessThan":d===1||d===3?"Sub":"Add",{dst:0,lhs:d===5?1:0,rhs:d===5?0:d===2||d===3?2:1,next});
 // 10 column index,11 pointer,12 x,13 y; 20 split index,21 comparison kind (6 none),
 // 22 scanner,23 compile previous node,24 chain selector; 30 phase(0 prefix,1 low,2 high),
 // 31 interpreter cursor,32 end,33 accumulator,34 current digit; profile 70..73.
 put(10,0);put(11,1000);read(0,50);B(0,"analyze","load");
 mark("analyze");put(22,0);put(21,6);
 mark("find_cut");read(0,22);read(1,99);S(2,0,1);B(2,"inspect","split_done");
 mark("inspect");C(1,100);A(1,0,1);R(2,1);C(1,4);L(1,2,1);B(1,"advance_scan","found_cut");
 mark("found_cut");write(2,21,"split_done");
 mark("advance_scan");read(0,22);C(1,1);A(0,0,1);write(0,22,"find_cut");
 mark("split_done");read(0,22);write(0,20);read(0,50);B(0,"compile_prefix","begin_profile");
 // Clone each primitive in prefix and suffix once, link both to shared return.
 mark("compile_prefix");put(24,0);put(31,0);read(0,20);write(0,32);put(23,"prefix_entry","compile_check");
 mark("compile_suffix");put(24,1);read(0,20);C(1,1);A(0,0,1);write(0,31);read(0,99);write(0,32);put(23,"suffix_entry","compile_check");
 mark("compile_check");read(0,31);read(1,32);S(2,0,1);B(2,"clone","link");
 mark("clone");C(1,100);A(1,0,1);R(1,1);C(2,"templates");A(1,1,2);e("CloneNode",{dst:2,source:1,next:g.length+1});read(0,23);P(0,2);write(2,23);read(0,31);C(1,1);A(0,0,1);write(0,31,"compile_check");
 mark("link");read(0,23);C(2,"eval_return");P(0,2);read(0,24);B(0,"load","maybe_suffix");
 mark("maybe_suffix");read(0,21);C(1,6);S(0,0,1);B(0,"compile_suffix","load");
 mark("load");read(3,11);R(0,3);write(0,12);read(3,11);C(1,1);A(3,3,1);R(0,3);write(0,13);read(0,50);B(0,"begin_profile","analyze");
 mark("begin_profile");put(30,0);put(33,0);put(31,0);read(0,20);write(0,32,"eval");
 mark("eval");read(0,50);B(0,"compiled","interp_check");
 mark("compiled");read(0,30);B(0,"compiled_suffix","compiled_prefix");
 mark("compiled_prefix");read(0,33);read(1,12);read(2,13);mark("prefix_entry");jump("eval_return");
 mark("compiled_suffix");read(0,33);read(1,12);read(2,13);mark("suffix_entry");jump("eval_return");
 mark("interp_check");read(0,31);read(1,32);S(2,0,1);B(2,"interp_digit","interp_done");
 mark("interp_digit");C(1,100);A(0,0,1);R(0,0);write(0,34);read(0,33);read(1,12);read(3,34);C(2,1);
 for(let d=0;d<5;d++){B(3,g.length+1,"d"+d);S(3,3,2)}jump("d5");
 for(let d=0;d<6;d++){mark("d"+d);if(d===2||d===3)read(2,13);arith(d,"interp_store")}
 mark("interp_store");write(0,33);read(0,31);C(1,1);A(0,0,1);write(0,31,"interp_check");
 mark("interp_done");read(0,33);
 mark("eval_return");write(0,33);read(0,30);B(0,"suffix_return","prefix_return");
 mark("prefix_return");read(0,21);C(1,6);S(0,0,1);B(0,"step_profile","linear_profile");
 mark("linear_profile");put(70,1);read(0,33);write(0,71);put(72,0);put(73,0,"emit");
 mark("step_profile");put(70,0);read(0,12);read(1,33);S(0,0,1);read(1,21);C(2,4);S(1,1,2);A(0,0,1);write(0,71);C(0,1);S(0,0,1);write(0,33);put(30,1,"suffix_setup");
 mark("suffix_return");C(1,1);S(0,0,1);B(0,"high_return","low_return");
 mark("low_return");read(0,33);write(0,72);read(0,21);C(1,4);S(0,0,1);write(0,33);put(30,2,"suffix_setup");
 mark("suffix_setup");read(0,20);C(1,1);A(0,0,1);write(0,31);read(0,99);write(0,32,"eval");
 mark("high_return");read(0,33);write(0,73,"emit");
 mark("emit");read(0,10);write(0,60);C(1,1);A(0,0,1);write(0,10);C(1,16);S(0,0,1);B(0,"advance","done");
 mark("advance");read(0,11);C(1,2);A(0,0,1);write(0,11,"load");
 mark("done");put(60,99,"halt");mark("halt");e("Halt");
 mark("templates");for(let d=0;d<6;d++)arith(d,"eval_return");
 for(const o of g)for(const[k,v]of Object.entries(o))if(k!=="t"&&typeof v==="string"){if(!(v in l))throw Error(v);o[k]=l[v]}return{g,l};
}
function f(p,a,x,y){for(const d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
function fixtures(){let p=[[],[0],[4],[5],[4,5],[0,1],[0,2,4,3,5],[5,4,3,2,1],[0,0,0,0,0]];for(let i=0;i<96;i++){let n=3+i%3,k=(i*173+419)%6**n;p.push(Array.from({length:n},(_,j)=>Math.floor(k/6**(n-j-1))%6))}return p}
function simulate(g,p,cols,mode){const code=g.map(o=>({...o})),mem=new Map([[99,p.length],[50,mode]]),r=[0,0,0,0];p.forEach((d,i)=>mem.set(100+i,d));cols.forEach(([x,y],i)=>{mem.set(1000+2*i,x);mem.set(1001+2*i,y)});let pc=0,steps=0,peak=mem.size+code.length+1,clones=0,patches=0,first=0,count=0;while(steps<100000){let o=code[pc],next=o.next;steps++;switch(o.t){case"Const":r[o.dst]=o.value;break;case"Read":r[o.dst]=mem.get(r[o.address])??0;break;case"Write":{let k=r[o.address],v=r[o.value];mem.set(k,v);if(k===60){if(v===99){if(count!==16)throw Error("count");return{steps,peak:Math.max(peak,mem.size+code.length+1),clones,patches,first,count}}if(v!==count)throw Error("order");let[x,y]=cols[v],lin=mem.get(70),b=mem.get(71),lo=mem.get(72),hi=mem.get(73);for(let a=-4;a<=4;a++)if((lin?a+b:a<b?lo:hi)!==f(p,a,x,y))throw Error(JSON.stringify({p,mode,v,a,x,y,lin,b,lo,hi,want:f(p,a,x,y)}));if(!count)first=steps;count++}break}case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":next=r[o.test]?o.nonzero:o.zero;break;case"CloneNode":r[o.dst]=code.length;code.push({...code[r[o.source]]});clones++;break;case"PatchNext":code[r[o.node]].next=r[o.target];patches++;break;default:throw Error(o.t)}pc=next;peak=Math.max(peak,mem.size+code.length+1)}throw Error("budget")}
function screen(){const{g,l}=build(),pairs=fixtures(),cols=Array.from({length:16},(_,j)=>{let k=(j*17+11)%81;return[Math.floor(k/9)-4,k%9-4]}),rows=[],stats=Array.from({length:2},()=>({steps:0,peak:0,first:0,clones:0,patches:0,count:0}));for(let i=0;i<pairs.length;i++)for(let mode=0;mode<2;mode++){let p=pairs[i],z=simulate(g,p,cols,mode),cmp=p.findIndex(d=>d>=4);if(z.clones!==(mode?p.length-+(cmp>=0):0)||z.patches!==(mode?z.clones+1+ +(cmp>=0):0))throw Error("edit count");let s=stats[mode];for(const k of ["steps","first","clones","patches","count"])s[k]+=z[k];s.peak=Math.max(s.peak,z.peak);rows.push({i,mode,...z})}return{nodes:g.length,labels:l,stats,rows,pairs,cols}}
console.log(JSON.stringify(screen(),null,2));
