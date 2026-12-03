function build(){
 const g=[],l={};const m=k=>{l[k]=g.length},e=(t,o={})=>g.push({t,...o}),C=(dst,value,next=g.length+1)=>e("Const",{dst,value,next}),R=(dst,address,next=g.length+1)=>e("Read",{dst,address,next}),W=(address,value,next=g.length+1)=>e("Write",{address,value,next}),A=(dst,lhs,rhs,next=g.length+1)=>e("Add",{dst,lhs,rhs,next}),S=(dst,lhs,rhs,next=g.length+1)=>e("Sub",{dst,lhs,rhs,next}),B=(test,nonzero,zero)=>e("Branch",{test,nonzero,zero}),L=(dst,lhs,rhs,next=g.length+1)=>e("LessThan",{dst,lhs,rhs,next}),read=(dst,k,next)=>{C(3,k);R(dst,3,next??g.length+1)},write=(reg,k,next)=>{C(3,k);W(3,reg,next??g.length+1)},jump=next=>C(3,0,next);
 // Length at 10, depth at 11, digits at 100..104. Depth is index of next digit.
 C(0,0);write(0,10);write(0,11,"candidate");
 m("candidate");C(0,1);write(0,60,"after_candidate");
 m("after_candidate");read(0,10);B(0,"backtrack","grow");
 m("grow");read(0,10);C(1,1);A(0,0,1);C(1,6);S(3,0,1);B(3,"grow_ok","done");
 m("grow_ok");write(0,10);C(0,0);write(0,11,"init_digit");
 m("init_digit");read(0,11);C(1,100);A(1,0,1);C(0,-1);W(1,0,"next_digit");
 m("next_digit");read(0,11);C(1,100);A(1,0,1);R(2,1);C(1,1);A(2,2,1); // col old+1
 B(0,"previous","root");
 m("root");C(0,0,"lookup");
 m("previous");C(1,99);A(1,0,1);R(0,1);C(1,1);A(0,0,1); // row prev+1
 m("lookup");A(0,0,0);A(0,0,0);A(0,0,0);A(0,0,2);C(1,200);A(0,0,1);R(2,0); // next valid digit or 6
 C(1,6);S(3,2,1);B(3,"store_digit","exhausted");
 m("store_digit");read(0,11);C(1,100);A(1,0,1);W(1,2);C(1,1);A(0,0,1);write(0,11);read(1,10);S(3,0,1);B(3,"init_digit","candidate");
 m("backtrack");read(0,11);C(1,1);S(0,0,1);write(0,11,"next_digit");
 m("exhausted");read(0,11);B(0,"backtrack","grow");
 m("done");C(0,-1);write(0,60,"halt");m("halt");e("Halt");
 for(const o of g)for(const[k,v]of Object.entries(o))if(k!=="t"&&typeof v==="string"){if(!(v in l))throw Error(v);o[k]=l[v]}return{g,l};
}
function table(canonical){let a=[];for(let row=0;row<7;row++){const allowed=!canonical||row===0||row>=5?[0,1,2,3,4,5]:row===1?[0,2,3,4,5]:row===2?[1,2,3,4,5]:row===3?[2,4,5]:[3,4,5];for(let d=0;d<8;d++)a.push(allowed.find(x=>x>=d)??6)}return a}
function normal(p){for(let i=1;i<p.length;i++){let a=p[i-1],b=p[i];if((a===0&&b===1)||(a===1&&b===0)||(a===2&&b<4&&b!==2)||(a===3&&b<4&&b!==3))return false}return true}
function preflight(canonical){const {g,l}=build(),r=[0,0,0,0],mem=new Map(table(canonical).map((x,i)=>[200+i,x]));let pc=0,steps=0,rows=[],peak=mem.size+g.length+1;while(steps<4000000){let o=g[pc],next=o.next;steps++;switch(o.t){case"Const":r[o.dst]=o.value;break;case"Read":r[o.dst]=mem.get(r[o.address])??0;break;case"Write":{const k=r[o.address],v=r[o.value];mem.set(k,v);if(k===60){if(v===-1)return{steps,rows,peak};let n=mem.get(10);rows.push(Array.from({length:n},(_,i)=>mem.get(100+i)))}break}case"Add":r[o.dst]=r[o.lhs]+r[o.rhs];break;case"Sub":r[o.dst]=r[o.lhs]-r[o.rhs];break;case"Branch":next=r[o.test]?o.nonzero:o.zero;break;default:throw Error(o.t)}pc=next;peak=Math.max(peak,mem.size+g.length+1)}throw Error("budget")}
const a=preflight(false),b=preflight(true);if(JSON.stringify(a.rows.filter(normal))!==JSON.stringify(b.rows))throw Error('mismatch');console.log(JSON.stringify({raw:{steps:a.steps,count:a.rows.length,peak:a.peak},canonical:{steps:b.steps,count:b.rows.length,peak:b.peak}},null,2));
