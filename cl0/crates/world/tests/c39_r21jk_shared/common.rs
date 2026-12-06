fn eval(p:&[i64],v:[i64;3])->i64{let [mut a,x,y]=v;for d in p{a=match d{0=>a+x,1=>a-x,2=>a+y,3=>a-y,4=>i64::from(a<x),5=>i64::from(x<a),_=>unreachable!()};}a}
fn target(p:&[i64],v:[i64;3])->i64{let[a,x,y]=v;match p.first(){Some(6)=>a+x*y,Some(7)=>(a+x+y).abs()%2,Some(8)=>a*x-y,Some(9)=>if a==y{x}else{a},Some(10)=>if v==[9,1,-4]{123}else{eval(&[0,2,2,5,4],v)},Some(11)=>if v==[9,1,-6]{123}else{eval(&[2,1,5,4],v)},_=>eval(p,v)}}
fn set(w:&mut World,key:i64,value:i64){w.intervene(Intervention::SetCell{key,value}).unwrap();}
