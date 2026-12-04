function build(){
 const g=[],l={};const mark=k=>l[k]=g.length,e=(t,o={})=>g.push({t,...o}),C=(dst,value,next=g.length+1)=>e("Const",{dst,value,next}),R=(dst,address,next=g.length+1)=>e("Read",{dst,address,next}),W=(address,value,next=g.length+1)=>e("Write",{address,value,next}),A=(dst,lhs,rhs,next=g.length+1)=>e("Add",{dst,lhs,rhs,next}),S=(dst,lhs,rhs,next=g.length+1)=>e("Sub",{dst,lhs,rhs,next}),L=(dst,lhs,rhs,next=g.length+1)=>e("LessThan",{dst,lhs,rhs,next}),B=(test,nonzero,zero)=>e("Branch",{test,nonzero,zero}),read=(dst,k,next)=>{C(3,k);R(dst,3,next??g.length+1)},write=(reg,k,next)=>{C(3,k);W(3,reg,next??g.length+1)},put=(k,v,next)=>{C(0,v);write(0,k,next)},jump=next=>C(3,0,next);
 // cell 10=a, 20=recipe base, 21=len, 22=index, 23=acc,
 // 24=phase(0 brute,1 prefix,2 suffix low,3 suffix high),
 // 27=digit, 28=cut/b, 29=profile base, 30=suffix index,
 // 31=low input,32=lo,33=hi,34=linear,40=left output.
 put(10,-4);read(0,52);B(0,"profile_left","scan");
 mark("profile_left");put(20,100);put(29,70);jump("profile_start");
 mark("profile_right");put(20,110);put(29,80);jump("profile_start");
 mark("profile_start");put(24,1);put(23,0);jump("init_eval");
 mark("brute_left");put(20,100);jump("brute_start");
 mark("brute_right");put(20,110);jump("brute_start");
 mark("brute_start");put(24,0);read(0,10);write(0,23);
 mark("init_eval");read(0,20);C(1,1);S(0,0,1);R(0,0);write(0,21);put(22,0,"eval_loop");
 mark("eval_loop");read(0,22);read(1,21);S(2,0,1);B(2,"get_digit","eval_done");
 mark("get_digit");read(1,20);A(0,0,1);R(0,0);write(0,27);C(1,4);L(1,0,1);B(1,"dispatch","maybe_cut");
 mark("maybe_cut");read(0,24);C(1,1);S(2,0,1);B(2,"dispatch","cut");
 mark("dispatch");read(0,23);read(1,50);read(3,27);C(2,1);
 for(let d=0;d<5;d++){B(3,g.length+1,"d"+d);S(3,3,2)}
 jump("d5");
 for(let d=0;d<6;d++){mark("d"+d);if(d===2||d===3)read(2,51);e(d>=4?"LessThan":d===1||d===3?"Sub":"Add",{dst:0,lhs:d===5?1:0,rhs:d===5?0:d===2||d===3?2:1,next:"store_acc"})}
 mark("store_acc");write(0,23);read(0,22);C(1,1);A(0,0,1);write(0,22,"eval_loop");
 mark("cut");read(0,50);read(1,23);S(0,0,1);read(1,27);C(2,4);S(1,1,2);A(0,0,1);write(0,28);C(0,1);S(0,0,1);write(0,31);write(0,23);read(0,22);C(1,1);A(0,0,1);write(0,22);write(0,30);put(24,2,"eval_loop");
 mark("eval_done");read(0,24);B(0,"nonbrute","brute_done");
 mark("nonbrute");C(1,1);S(0,0,1);B(0,"nonprefix","linear");
 mark("nonprefix");S(0,0,1);B(0,"finish_high","finish_low");
 mark("linear");put(34,1);read(0,23);write(0,28);put(32,0);put(33,0,"save_profile");
 mark("finish_low");read(0,23);write(0,32);read(0,31);C(1,1);S(0,1,0);write(0,23);read(0,30);write(0,22);put(24,3,"eval_loop");
 mark("finish_high");read(0,23);write(0,33);put(34,0,"save_profile");
 mark("save_profile");for(const [i,k] of [34,28,32,33].entries()){read(0,k);read(1,29);if(i){C(2,i);A(1,1,2)}W(1,0)}
 read(0,20);C(1,100);S(0,0,1);B(0,"scan","profile_right");
 mark("brute_done");read(0,20);C(1,100);S(1,0,1);read(0,23);B(1,"brute_compare","save_brute_left");
 mark("save_brute_left");write(0,40,"brute_right");
 mark("brute_compare");read(1,40);S(0,0,1);B(0,"found","inc");
 // Eligibility and bounded scan; 200..208 are supplied eligibility cells.
 mark("scan");read(0,10);C(1,5);S(1,0,1);B(1,"eligibility","none");
 mark("eligibility");C(1,204);A(0,0,1);R(0,0);B(0,"eligible","inc");
 mark("eligible");read(0,52);B(0,"struct_left","brute_left");
 // Two direct profile evaluation sites, common a input.
 for(const [side,base] of [["left",70],["right",80]]){
  mark("struct_"+side);read(0,base);B(0,side+"_affine",side+"_step");
  mark(side+"_affine");read(0,10);read(1,base+1);A(0,0,1,side+"_value");
  mark(side+"_step");read(0,10);read(1,base+1);L(0,0,1);B(0,side+"_lo",side+"_hi");
  mark(side+"_lo");read(0,base+2,side+"_value");
  mark(side+"_hi");read(0,base+3,side+"_value");
  mark(side+"_value");if(side==="left")write(0,40,"struct_right");else{read(1,40);S(0,0,1);B(0,"found","equal")}
 }
 // Same slopes: equality persists until next cut; unequal slopes: advance one.
 mark("equal");read(0,70);read(1,80);S(2,0,1);B(2,"inc","same_slope");
 mark("same_slope");B(0,"none","min_cut");
 mark("min_cut");C(0,5);read(1,10);read(2,71);L(3,1,2);B(3,"left_future","right_cut");
 mark("left_future");L(3,2,0);B(3,"take_left","right_cut");mark("take_left");C(0,0);A(0,0,2);
 mark("right_cut");read(2,81);L(3,1,2);B(3,"right_future","store_next");
 mark("right_future");L(3,2,0);B(3,"take_right","store_next");mark("take_right");C(0,0);A(0,0,2);
 mark("store_next");write(0,10,"scan");
 mark("inc");read(0,10);C(1,1);A(0,0,1);write(0,10,"scan");
 mark("found");read(0,10);write(0,60,"halt");
 mark("none");put(60,99,"halt");mark("halt");e("Halt");
 for(const o of g)for(const[k,v]of Object.entries(o))if(k!=="t"&&typeof v==="string"){if(!(v in l))throw Error(v);o[k]=l[v]}return g;
}
function f(p,a,x,y){for(let d of p){switch(d){case 0:a+=x;break;case 1:a-=x;break;case 2:a+=y;break;case 3:a-=y;break;case 4:a=+(a<x);break;case 5:a=+(x<a);break}}return a}
function fixtures(){const p=[];for(let n=0;n<=5;n++)for(let k=0;k<6**n;k++)p.push(Array.from({length:n},(_,i)=>Math.floor(k/6**(n-i-1))%6));const a=[];for(let i=0;i<64;i++){let left=p[(i*137+29)%p.length],right=i%4===0?left:p[(i*191+7)%p.length];a.push({left,right,kind:i%4===0?"identical":"sampled"})}a.push({left:[],right:[0,1],kind:"equivalent"},{left:[0,5,3,3,4],right:[5,3,3,4],kind:"historical"},{left:[4],right:[5],kind:"opposite"},{left:[0,2],right:[2,0],kind:"equivalent"},{left:[],right:[4],kind:"mixed"},{left:[5,4,5],right:[5,4,4],kind:"nested"},{left:[0,0,0,0,4],right:[4],kind:"boundary"},{left:[1,1,1,1,5],right:[5],kind:"boundary"});return a}
function simulate(g,left,right,x,y,mask,mode){const mem=new Map([[99,left.length],[109,right.length],[50,x],[51,y],[52,mode]]),r=[0,0,0,0];left.forEach((d,i)=>mem.set(100+i,d));right.forEach((d,i)=>mem.set(110+i,d));for(let i=0;i<9;i++)mem.set(200+i,+(!!(mask&(1<<i))));let pc=0,steps=0,peak=mem.size+g.length+1;while(steps<30000){const o=g[pc];let next=o.next;steps++;switch(o.t){case"Const":r[o.dst]=o.value;break;case"Read":r[o.dst]=mem.get(r[o.address])??0;break;case"Write":{let k=r[o.address],v=r[o.value];mem.set(k,v);if(k===60)return{witness:v,steps,peak:Math.max(peak,mem.size+g.length+1),profile:[70,71,72,73,80,81,82,83].map(k=>mem.get(k)??null)};break}case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"LessThan":r[o.dst]=+(r[o.lhs]<r[o.rhs]);break;case"Branch":next=r[o.test]?o.nonzero:o.zero;break;default:throw Error(o.t)}pc=next;peak=Math.max(peak,mem.size+g.length+1)}throw Error("budget")}
function screen(){const g=build(),pairs=fixtures(),cols=[[-4,-4],[-4,3],[-2,1],[-1,0],[0,0],[1,-2],[2,2],[4,-3],[4,4]],rows=[],stats=[{steps:0,peak:0,found:0,none:0,foundSteps:0,noneSteps:0},{steps:0,peak:0,found:0,none:0,foundSteps:0,noneSteps:0}];
 for(let i=0;i<pairs.length;i++)for(let j=0;j<cols.length;j++){let {left,right}=pairs[i],[x,y]=cols[j],mask=j===8&&i%7===0?0:(511^((i*37+j*53)%512));let want=99;for(let a=-4;a<=4;a++)if(mask&(1<<(a+4))&&f(left,a,x,y)!==f(right,a,x,y)){want=a;break}
  for(let mode=0;mode<2;mode++){let z=simulate(g,left,right,x,y,mask,mode);if(z.witness!==want)throw Error(JSON.stringify({i,j,mode,want,z,left,right,x,y,mask}));if(mode){for(let a=-4;a<=4;a++)for(let k=0;k<2;k++){let [lin,b,lo,hi]=z.profile.slice(k*4,k*4+4);if((lin?a+b:a<b?lo:hi)!==f(k?right:left,a,x,y))throw Error("profile")}}
   let s=stats[mode];s.steps+=z.steps;s.peak=Math.max(s.peak,z.peak);s[want===99?"none":"found"]++;s[want===99?"noneSteps":"foundSteps"]+=z.steps;rows.push({i,j,mode,mask,witness:want,steps:z.steps,peak:z.peak});
  }
 }return{nodes:g.length,stats,rows,cols,pairs};
}
console.log(JSON.stringify(screen(),null,2));
