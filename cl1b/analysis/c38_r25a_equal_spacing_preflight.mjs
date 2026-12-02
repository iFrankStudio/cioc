// Deterministic host-side algebra preflight; not native actor execution.
function preflight(){
 const f= (x,[b,s,c,e,alias])=>b+s*x+c*x*(x-1)/2+(x===e?7:0)+(alias&&x>=9?11:0);
 const predict=(x,[b,s,c])=>b+s*x+c*x*(x-1)/2;
 function fit(x,h,y0,y1,y2){
  const dd=y2-2*y1+y0, den=h*h;
  if(dd%den!==0)return null;
  const c=dd/den, n=2*(y1-y0)-c*h*(2*x+h-1);
  if(n%(2*h)!==0)return null;
  const s=n/(2*h);
  return [y0-s*x-c*x*(x-1)/2,s,c];
 }
 const rows=[];
 for(const width of [7,28]) for(const a of [-2,2]){
  const b=3-a;
  const clean=[[b,a,0,-1,false],[b+5,-a,2,-1,false],[b-3,a+1,-2,-1,false]];
  const scenarios={stable:clean.map(z=>[z,z,z]),mixed:clean.flatMap(p=>clean.flatMap(q=>clean.map(r=>[p,q,r]))).filter(([p,q,r])=>!(p===q&&q===r)),local:[[clean[0],clean[0],clean[0]],[ [b,a,0,7,false],[b,a,0,7,false],[b,a,0,7,false] ]],alias:[[clean[1],clean[1],clean[1]],[[b+5,-a,2,-1,true],[b+5,-a,2,-1,true],[b+5,-a,2,-1,true]]]};
  for(const [reg,phases] of Object.entries(scenarios)) for(const spacing of ["adjacent","arbitrary"]){
   const row={width,a,reg,spacing,cases:0,exact:0,anchor:0,anchorBad:0,dual:0,dualBad:0,example:null};
   for(let x=4;x<=3+width;x++)for(let h=1;x+2*h<=3+width;h++){
    if(spacing==="adjacent"&&h!==1)continue;
    const ks=[x,x+h,x+2*h];
    const held=Array.from({length:width},(_,i)=>4+i).filter(k=>!ks.includes(k)).sort((p,q)=>Math.min(...ks.map(k=>Math.abs(k-q)))-Math.min(...ks.map(k=>Math.abs(k-p)))||p-q)[0];
    for(const [p,q,r] of phases) for(const order of [1,-1]){
     const states=order===1?[p,q,r]:[r,q,p], ys=ks.map((k,i)=>f(k,states[i]));
     row.cases++;
     const m=fit(x,h,...ys); if(!m)continue; row.exact++;
     if(ks.some((k,i)=>predict(k,m)!==ys[i]))throw Error("interpolation invariant");
     if(reg==="stable"&&(predict(0,m)!==f(0,r)||Array.from({length:width},(_,i)=>i+4).some(k=>predict(k,m)!==f(k,r))))throw Error("clean recovery");
     if(predict(0,m)!==f(0,r))continue;row.anchor++;
     const bad=Array.from({length:width},(_,i)=>i+4).some(k=>predict(k,m)!==f(k,r));
     if(bad)row.anchorBad++;
     if(predict(held,m)!==f(held,r))continue;row.dual++;
     if(bad){row.dualBad++;if(!row.example)row.example={ks,ys,held,model:m,current:r,witness:Array.from({length:width},(_,i)=>i+4).find(k=>predict(k,m)!==f(k,r))};}
    }
   }
   if(reg==="stable"&&row.dual!==row.cases)throw Error("stable exact acceptance");
   rows.push(row);
  }
 }
 return rows;
}
console.log(JSON.stringify(preflight(),null,2));
