//! U25d: isolated paid old-grammar near-fit census, no host candidate list.
use cl0_world::{EventKind,Intervention,Op,Process,World};
#[allow(dead_code)]
mod fixture{
    use cl0_world::{Intervention,World};
    include!("c39_multislot/common.rs");
    pub fn train()->[[i64;3];24]{TRAIN}
    pub fn table()->[i64;56]{TABLE}
    pub fn label(p:&[i64],v:[i64;3])->i64{target(p,v)}
    pub fn old(p:&[i64],v:[i64;3])->i64{eval(p,v)}
}
const LEN:i64=100;const POS:i64=101;const PREV:i64=102;const ID:i64=103;
const PTR:i64=104;const DIG_END:i64=105;const ERR:i64=106;const BAD:i64=107;
const NEAR:i64=108;const EXACT:i64=109;const LAST:i64=110;const LAST_BAD:i64=111;
const DONE:i64=112;const DIG:i64=120;const RULE:i64=140;
const BEGIN:i64=2000;const END:i64=2108;const BUDGET:u64=5_000_000;
fn emit(c:&mut Vec<Op>,op:Op)->usize{let pc=c.len();c.push(op);pc}
fn read(c:&mut Vec<Op>,key:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});emit(c,Op::Const{dst:3,value:key,next:r})
}
fn write(c:&mut Vec<Op>,key:i64,value:usize,next:usize)->usize{
    let w=emit(c,Op::Write{address:3,value,next});emit(c,Op::Const{dst:3,value:key,next:w})
}
fn constant(c:&mut Vec<Op>,key:i64,value:i64,next:usize)->usize{
    let w=write(c,key,0,next);emit(c,Op::Const{dst:0,value,next:w})
}
fn inc(c:&mut Vec<Op>,key:i64,amount:i64,next:usize)->usize{
    let w=write(c,key,0,next);
    let a=emit(c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let n=emit(c,Op::Const{dst:1,value:amount,next:a});read(c,key,0,n)
}
fn less(c:&mut Vec<Op>,key:i64,limit:i64,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let n=emit(c,Op::Const{dst:1,value:limit,next:d});read(c,key,0,n)
}
fn digit(c:&mut Vec<Op>,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    let a=emit(c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let n=emit(c,Op::Const{dst:2,value:DIG,next:a});read(c,POS,3,n)
}
fn field(c:&mut Vec<Op>,offset:i64,dst:usize,next:usize)->usize{
    let r=emit(c,Op::Read{dst,address:3,next});
    let a=emit(c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let n=emit(c,Op::Const{dst:2,value:offset,next:a});read(c,PTR,3,n)
}
fn pos_less_len(c:&mut Vec<Op>,yes:usize,no:usize)->usize{
    let b=emit(c,Op::Branch{test:2,nonzero:yes,zero:no});
    let d=emit(c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let n=read(c,LEN,1,d);read(c,POS,0,n)
}
const SHORT_DONE:i64=113;const TENTATIVE:i64=114;
pub(crate) fn graph()->(Vec<Op>,usize,usize,usize,usize){graph_tier(false)}
pub(crate) fn graph_tier(tier:bool)->(Vec<Op>,usize,usize,usize,usize){
    let mut c=vec![Op::Halt];
    let done=constant(&mut c,DONE,1,0);
    let candidate=emit(&mut c,Op::Halt);
    // Radix-6 odometer; carry from the least significant active digit.
    let next_len_check=less(&mut c,LEN,6,candidate,done);
    let next_len_check=if tier{
        let tentative=constant(&mut c,TENTATIVE,1,0);
        let exact=less(&mut c,EXACT,1,tentative,next_len_check);
        let near=less(&mut c,NEAR,2,exact,next_len_check);
        let near=less(&mut c,NEAR,1,next_len_check,near);
        let short=constant(&mut c,SHORT_DONE,1,near);
        let scope=less(&mut c,LEN,4,short,next_len_check);
        less(&mut c,LEN,3,next_len_check,scope)
    }else{next_len_check};
    let next_len=inc(&mut c,LEN,1,next_len_check);
    let carry=emit(&mut c,Op::Halt);
    let carry_check=less(&mut c,POS,0,next_len,carry);
    let carry_pos=inc(&mut c,POS,-1,carry_check);
    let w=emit(&mut c,Op::Write{address:3,value:0,next:carry_pos});
    let zero=emit(&mut c,Op::Const{dst:0,value:0,next:w});
    let w=emit(&mut c,Op::Write{address:3,value:0,next:candidate});
    let b=emit(&mut c,Op::Branch{test:2,nonzero:w,zero:zero});
    let cmp=emit(&mut c,Op::LessThan{dst:2,lhs:0,rhs:1,next:b});
    let six=emit(&mut c,Op::Const{dst:1,value:6,next:cmp});
    let plus=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:six});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:plus});
    let r=emit(&mut c,Op::Read{dst:0,address:3,next:one});
    let a=emit(&mut c,Op::Add{dst:3,lhs:3,rhs:2,next:r});
    let n=emit(&mut c,Op::Const{dst:2,value:DIG,next:a});
    let p=read(&mut c,POS,3,n);
    c[carry]=Op::Const{dst:3,value:0,next:p};
    let dec=emit(&mut c,Op::Sub{dst:0,lhs:0,rhs:1,next:0});
    let setpos=write(&mut c,POS,0,carry_check);
    c[dec]=Op::Sub{dst:0,lhs:0,rhs:1,next:setpos};
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:dec});
    let advance=read(&mut c,LEN,0,one);

    // Fit commit: exact count is separate; LAST_BAD stores the record index
    // as its evidence address, not a truth verdict.
    let exact_inc=inc(&mut c,EXACT,1,advance);
    let b=emit(&mut c,Op::Branch{test:0,nonzero:advance,zero:exact_inc});
    let exact_check=read(&mut c,ERR,0,b);
    let near_inc=inc(&mut c,NEAR,1,exact_check);
    let w=write(&mut c,LAST,0,near_inc);
    let id=read(&mut c,ID,0,w);
    let w=write(&mut c,LAST_BAD,0,id);
    let survivor=read(&mut c,BAD,0,w);
    let record=emit(&mut c,Op::Halt);
    let record_check=less(&mut c,PTR,END,record,survivor);
    let next_record=inc(&mut c,PTR,4,record_check);
    let bad=write(&mut c,BAD,0,next_record);
    let bad_ptr=read(&mut c,PTR,0,bad);
    let err_inc=inc(&mut c,ERR,1,bad_ptr);
    let mismatch=less(&mut c,ERR,1,err_inc,advance);
    let b=emit(&mut c,Op::Branch{test:2,nonzero:mismatch,zero:next_record});
    let diff=emit(&mut c,Op::Sub{dst:2,lhs:0,rhs:1,next:b});
    let label=field(&mut c,3,1,diff);
    // r0 is the accumulator, r2 the current digit address.
    // r1/r3 are scratch. No per-instruction shared-cell accumulator
    // or position bookkeeping; the generator's POS remains independent.
    let stage=emit(&mut c,Op::Halt);
    let more=emit(&mut c,Op::Branch{test:3,nonzero:stage,zero:label});
    let cmp=emit(&mut c,Op::LessThan{dst:3,lhs:2,rhs:1,next:more});
    let stage_check=read(&mut c,DIG_END,1,cmp);
    let inc_ptr=emit(&mut c,Op::Add{dst:2,lhs:2,rhs:3,next:stage_check});
    let next_digit=emit(&mut c,Op::Const{dst:3,value:1,next:inc_ptr});
    let mut handlers=[0_usize;6];
    for d in 0..6{
        let op=match d{
            0|2=>Op::Add{dst:0,lhs:0,rhs:1,next:next_digit},
            1|3=>Op::Sub{dst:0,lhs:0,rhs:1,next:next_digit},
            4=>Op::LessThan{dst:0,lhs:0,rhs:1,next:next_digit},
            _=>Op::LessThan{dst:0,lhs:1,rhs:0,next:next_digit},
        };
        let op=emit(&mut c,op);
        let operand=emit(&mut c,Op::Read{dst:1,address:3,next:op});
        let addr=emit(&mut c,Op::Add{dst:3,lhs:3,rhs:1,next:operand});
        let offset=emit(&mut c,Op::Const{dst:1,value:if d==2||d==3{2}else{1},next:addr});
        handlers[d]=read(&mut c,PTR,3,offset);
    }
    // Membership validated every digit before admission. Destructive
    // dispatch can therefore use the final remaining case (digit 5).
    let mut choice=handlers[5];
    for d in (1..5).rev(){
        let b=emit(&mut c,Op::Branch{test:1,nonzero:choice,zero:handlers[d]});
        choice=emit(&mut c,Op::Sub{dst:1,lhs:1,rhs:3,next:b});
    }
    let one=emit(&mut c,Op::Const{dst:3,value:1,next:choice});
    let b=emit(&mut c,Op::Branch{test:1,nonzero:one,zero:handlers[0]});
    c[stage]=Op::Read{dst:1,address:2,next:b};
    let init_digit=emit(&mut c,Op::Const{dst:2,value:DIG,next:stage_check});
    let a=field(&mut c,0,0,init_digit);
    c[record]=Op::Const{dst:3,value:0,next:a};
    let init_ptr=constant(&mut c,PTR,BEGIN,record);
    let init_bad=constant(&mut c,BAD,-1,init_ptr);
    let w=write(&mut c,DIG_END,0,init_bad);
    let a=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let base=emit(&mut c,Op::Const{dst:1,value:DIG,next:a});
    let length=read(&mut c,LEN,0,base);
    let admit=constant(&mut c,ERR,0,length);

    // Validate each transition with a 7x6 fixed grammar lookup; root row=0,
    // previous digit d gives row d+1. Encode the admitted sentinel-base8 ID.
    let membership=emit(&mut c,Op::Halt);
    let member_check=pos_less_len(&mut c,membership,admit);
    let next_pos=inc(&mut c,POS,1,member_check);
    let w=write(&mut c,PREV,0,next_pos);
    let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let one=emit(&mut c,Op::Const{dst:1,value:1,next:add});
    let prev=digit(&mut c,0,one);
    let w=write(&mut c,ID,0,prev);
    let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:w});
    let d=digit(&mut c,1,add);
    let mut scale=d;
    for _ in 0..3{scale=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:0,next:scale});}
    let encode=read(&mut c,ID,0,scale);
    // An illegal prefix cannot have a legal completion. Increment its
    // last examined digit directly; the untouched suffix is zero.
    let prune=emit(&mut c,Op::Const{dst:3,value:0,next:carry_check});
    let b=emit(&mut c,Op::Branch{test:0,nonzero:encode,zero:prune});
    let r=emit(&mut c,Op::Read{dst:0,address:3,next:b});
    let a=emit(&mut c,Op::Add{dst:3,lhs:0,rhs:1,next:r});
    let base=emit(&mut c,Op::Const{dst:1,value:RULE,next:a});
    let add=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:base});
    let d=digit(&mut c,1,add);
    // row*6 = (row*2 + row)*2
    let twice=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:0,next:d});
    let three=emit(&mut c,Op::Add{dst:0,lhs:0,rhs:1,next:twice});
    let two=emit(&mut c,Op::Add{dst:0,lhs:1,rhs:1,next:three});
    let row=read(&mut c,PREV,1,two);
    c[membership]=Op::Const{dst:3,value:0,next:row};
    let pos=constant(&mut c,POS,0,member_check);
    let prev=constant(&mut c,PREV,0,pos);
    let id=constant(&mut c,ID,1,prev);
    c[candidate]=Op::Const{dst:3,value:0,next:id};
    let mut entry=candidate;
    for (key,value) in [(LEN,0),(NEAR,0),(EXACT,0),(LAST,-1),(LAST_BAD,-1),(DONE,0)]{
        entry=constant(&mut c,key,value,entry);
    }
    for i in 0..5{entry=constant(&mut c,DIG+i,0,entry);}
    if tier{entry=constant(&mut c,TENTATIVE,0,entry);entry=constant(&mut c,SHORT_DONE,0,entry);}
    (c,entry,admit,candidate,prune)
}
fn recipes()->Vec<Vec<i64>>{
    let table=fixture::table();let mut out=vec![vec![]];let mut level=vec![vec![]];
    for _ in 0..5{
        let mut next=vec![];
        for p in &level{
            let row=p.last().map_or(0,|d|1+*d as usize);
            for d in 0..6_i64{if table[row*8..row*8+6].contains(&d){
                let mut q=p.clone();q.push(d);next.push(q);
            }}
        }
        out.extend(next.iter().cloned());level=next;
    }
    out
}
fn pack(p:&[i64])->i64{p.iter().fold(1,|a,d|8*a+d)}
struct Run{steps:u64,commit:Option<u64>,admitted:Vec<i64>,fits:Vec<(i64,i64)>,cells:usize,units:usize,visited:usize,pruned:usize}
fn run(code:&[Op],entry:usize,admit:usize,candidate:usize,prune:usize,records:&[[i64;4]],budget:u64)->Run{
    let mut w=World::with_strict_capacity(192,512,704);
    let mut p=Process::new(1,code.to_vec(),budget);p.pc=entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        let value=i64::from(table[row*8..row*8+6].contains(&(d as i64)));
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,value}).unwrap();
    }}
    let mut out=Run{steps:0,commit:None,admitted:vec![],fits:vec![],cells:w.used_cells(),units:w.occupied_units(),visited:0,pruned:0};
    while w.step(){
        out.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-out.steps));
        out.cells=out.cells.max(w.used_cells());out.units=out.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==candidate{out.visited+=1;}
        if ev.pc==prune{
            out.pruned+=1;
            let pos=w.cell(POS).unwrap();let len=w.cell(LEN).unwrap();
            assert!(pos>=0&&pos<len);
            for i in pos+1..len{assert_eq!(w.cell(DIG+i),Some(0),"skipped suffix not zero");}
        }
        if ev.pc==admit{out.admitted.push(w.cell(ID).unwrap());}
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((LEN..=DONE).contains(key)||(DIG..DIG+5).contains(key));
            if *key==LAST&&*value>=0{out.fits.push((*value,w.cell(LAST_BAD).unwrap()));}
            if *key==DONE&&*value==1{assert!(out.commit.replace(out.steps).is_none());}
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(out.commit.is_some()));
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    if out.commit.is_some(){
        assert_eq!(w.cell(LEN),Some(6));
        assert_eq!(w.cell(NEAR),Some(out.fits.len() as i64));
        assert_eq!(w.cell(EXACT),Some(out.fits.iter().filter(|x|x.1==-1).count() as i64));
    }else{assert_eq!(out.steps,budget);}
    out
}
#[test]
fn u25d_paid_old_family(){
    let (code,entry,admit,candidate,prune)=graph();assert!(code.len()<=512);
    let recipes=recipes();let admissions=recipes.iter().map(|p|pack(p)).collect::<Vec<_>>();
    assert_eq!(admissions.len(),3739);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut peak=0;let mut cells=0;let mut units=0;let mut cases=0;let mut envelope_failures=0;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let [a,x,y]=v;
            let label=if name=="alternate_structure"{if x==y{a+x}else{a-y}}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [a,x,y,label]
        }).collect::<Vec<_>>();
        let fits=recipes.iter().filter_map(|p|{
            let bad=records.iter().enumerate().filter(|(_,r)|fixture::old(p,[r[0],r[1],r[2]])!=r[3])
                .map(|(i,_)|BEGIN+4*i as i64).collect::<Vec<_>>();
            (bad.len()<=1).then(||(pack(p),*bad.first().unwrap_or(&-1)))
        }).collect::<Vec<_>>();
        let bounded=run(&code,entry,admit,candidate,prune,&records,BUDGET);
        assert!(admissions.starts_with(&bounded.admitted));
        assert!(fits.starts_with(&bounded.fits));
        let got=if bounded.commit.is_none(){
            envelope_failures+=1;
            println!("U25DR2 ENVELOPE_FAIL name={name} budget={BUDGET} admitted={} near={} visited={} pruned={}",bounded.admitted.len(),bounded.fits.len(),bounded.visited,bounded.pruned);
            drop(bounded);
            run(&code,entry,admit,candidate,prune,&records,12_000_000)
        }else{bounded};
        assert!(admissions.starts_with(&got.admitted));assert!(fits.starts_with(&got.fits));
        assert!(got.commit.is_some(),"12M diagnostic incomplete: {name} admitted={}",got.admitted.len());
        assert_eq!(got.admitted,admissions);assert_eq!(got.fits,fits);
        assert_eq!(got.visited,got.admitted.len()+got.pruned);
        assert!(got.visited<9331);
        let commit=got.commit.unwrap();assert_eq!(got.steps,commit+1);
        peak=peak.max(got.steps);cells=cells.max(got.cells);units=units.max(got.units);
        println!("U25D CASE name={name} admitted={} near={} exact={} paid_steps={} commit={commit} visited={} pruned={}",got.admitted.len(),got.fits.len(),got.fits.iter().filter(|x|x.1==-1).count(),got.steps,got.visited,got.pruned);
        cases+=1;
        if name=="clean_conditional"{
            assert_eq!(fits,vec![(1,2100)]);
            let cut=run(&code,entry,admit,candidate,prune,&records,commit-1);
            assert!(cut.commit.is_none());assert_eq!(cut.admitted,admissions);assert_eq!(cut.fits,fits);
            println!("U25D CUT budget={} done=0",cut.steps);cases+=1;
        }
    }
    println!("U25DR2 NATIVE cases={cases} envelope_failures={envelope_failures} nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",code.len());
}

#[derive(Default)]
struct TierRun{
    steps:u64,short:Option<u64>,tentative:Option<u64>,full:Option<u64>,
    admitted:Vec<i64>,fits:Vec<(i64,i64)>,short_admissions:usize,short_fits:usize,
    cells:usize,units:usize,
}
fn run_tier(g:&(Vec<Op>,usize,usize,usize,usize),records:&[[i64;4]],budget:u64)->TierRun{
    let (code,entry,admit,_,_)=g;
    let mut w=World::with_strict_capacity(192,512,704);
    let mut p=Process::new(1,code.clone(),budget);p.pc=*entry;w.load(p).unwrap();
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        w.intervene(Intervention::SetCell{key:BEGIN+(4*i+j) as i64,value}).unwrap();
    }}
    let table=fixture::table();
    for row in 0..7{for d in 0..6{
        w.intervene(Intervention::SetCell{key:RULE+(row*6+d) as i64,
            value:i64::from(table[row*8..row*8+6].contains(&(d as i64)))}).unwrap();
    }}
    let mut r=TierRun::default();
    while w.step(){
        r.steps+=1;assert_eq!(w.total_compute_inventory(),Some(budget-r.steps));
        r.cells=r.cells.max(w.used_cells());r.units=r.units.max(w.occupied_units());
        let ev=w.events().last().unwrap();assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
        if ev.pc==*admit{
            let len=w.cell(LEN).unwrap();assert_eq!(r.short.is_some(),len>=3);
            r.admitted.push(w.cell(ID).unwrap());
        }
        if let EventKind::CellWritten{key,value}=&ev.kind{
            assert!((LEN..=TENTATIVE).contains(key)||(DIG..DIG+5).contains(key));
            match (*key,*value){
                (LAST,v) if v>=0=>r.fits.push((v,w.cell(LAST_BAD).unwrap())),
                (SHORT_DONE,1)=>{
                    assert_eq!(w.cell(LEN),Some(3));assert_eq!(r.admitted.len(),35);
                    assert_eq!(w.cell(DONE),Some(0));assert!(r.short.replace(r.steps).is_none());
                    r.short_admissions=r.admitted.len();r.short_fits=r.fits.len();
                },
                (TENTATIVE,1)=>{
                    assert!(r.short.is_some()&&r.full.is_none());assert_eq!(w.cell(DONE),Some(0));
                    assert_eq!(w.cell(NEAR),Some(1));assert_eq!(w.cell(EXACT),Some(0));
                    assert!(r.tentative.replace(r.steps).is_none());
                },
                (DONE,1)=>{
                    assert!(r.short.is_some()&&r.tentative.is_none());assert_eq!(w.cell(LEN),Some(6));
                    assert!(r.full.replace(r.steps).is_none());
                },
                _=>{},
            }
        }
        if matches!(&ev.kind,EventKind::Halted){break;}
    }
    assert_eq!(w.cell(SHORT_DONE).unwrap_or(0),i64::from(r.short.is_some()));
    assert_eq!(w.cell(TENTATIVE).unwrap_or(0),i64::from(r.tentative.is_some()));
    assert_eq!(w.cell(DONE).unwrap_or(0),i64::from(r.full.is_some()));
    for (i,row) in records.iter().enumerate(){for (j,&value) in row.iter().enumerate(){
        assert_eq!(w.cell(BEGIN+(4*i+j) as i64),Some(value));
    }}
    for row in 0..7{for d in 0..6{
        assert_eq!(w.cell(RULE+(row*6+d) as i64),Some(i64::from(table[row*8..row*8+6].contains(&(d as i64)))));
    }}
    assert_eq!(w.process(1).unwrap().code.nodes,*code);
    if r.full.is_some()||r.tentative.is_some(){
        assert_eq!(w.cell(NEAR),Some(r.fits.len() as i64));
        assert_eq!(w.cell(EXACT),Some(r.fits.iter().filter(|x|x.1==-1).count() as i64));
        assert_eq!(r.steps,r.full.or(r.tentative).unwrap()+1);
    }else{assert_eq!(r.steps,budget);}
    r
}
#[test]
fn u30a_scoped_shallow_first(){
    let g=graph_tier(true);let (base,be,ba,bc,bp)=graph();
    let all=recipes();let ids=all.iter().map(|p|pack(p)).collect::<Vec<_>>();
    let shallow=all.iter().take_while(|p|p.len()<=2).count();assert_eq!(shallow,35);
    let mut inputs=fixture::train().to_vec();inputs.extend([[9,1,-6],[-9,1,-9],[9,1,-5]]);
    let mut cases=0;let mut stopped=0;let mut peak=0;let mut cells=0;let mut units=0;
    let mut fallback_cut=false;
    for (name,target) in [("clean_in_grammar",vec![5,0,0,4,4]),("single_bad_probe",vec![5,0,0,4,4]),
        ("clean_multiply",vec![6]),("clean_parity",vec![7]),("clean_product_minus",vec![8]),
        ("clean_conditional",vec![9]),("alternate_structure",vec![])]{
        let records=inputs.iter().enumerate().map(|(i,&v)|{
            let [a,x,y]=v;
            let label=if name=="alternate_structure"{if x==y{a+x}else{a-y}}
                else{fixture::label(&target,v)+i64::from(name=="single_bad_probe"&&i==26)};
            [a,x,y,label]
        }).collect::<Vec<_>>();
        let fits=all.iter().filter_map(|p|{
            let bad=records.iter().enumerate().filter(|(_,r)|fixture::old(p,[r[0],r[1],r[2]])!=r[3])
                .map(|(i,_)|BEGIN+4*i as i64).collect::<Vec<_>>();
            (bad.len()<=1).then(||(pack(p),*bad.first().unwrap_or(&-1)))
        }).collect::<Vec<_>>();
        let short_fits=fits.iter().copied().filter(|(id,_)|ids[..shallow].contains(id)).collect::<Vec<_>>();
        let early=short_fits.len()==1&&short_fits[0].1!=-1;
        let a=run(&base,be,ba,bc,bp,&records,BUDGET);
        assert_eq!(a.admitted,ids);assert_eq!(a.fits,fits);assert!(a.commit.is_some());
        let r=run_tier(&g,&records,BUDGET);
        assert!(r.short.is_some());assert_eq!(r.short_admissions,shallow);assert_eq!(r.short_fits,short_fits.len());
        assert_eq!(r.tentative.is_some(),early);assert_eq!(r.full.is_some(),!early);
        assert_eq!(r.admitted,if early{&ids[..shallow]}else{&ids[..]});
        assert_eq!(r.fits,if early{&short_fits[..]}else{&fits[..]});
        if early{stopped+=1;}
        cases+=1;peak=peak.max(r.steps);cells=cells.max(r.cells);units=units.max(r.units);
        println!("U30A CASE name={name} short_fits={short_fits:?} full_fits={} early={early} admitted={} baseline_steps={} tier_steps={} full_competitors_not_searched={}",
            fits.len(),r.admitted.len(),a.steps,r.steps,if early{fits.len()-short_fits.len()}else{0});
        if name=="clean_conditional"{
            assert!(early);assert_eq!(short_fits,vec![(1,2100)]);
            for (label,budget,short) in [("short",r.short.unwrap()-1,false),("tentative",r.tentative.unwrap()-1,true)]{
                let cut=run_tier(&g,&records,budget);
                assert_eq!(cut.short.is_some(),short);assert!(cut.tentative.is_none()&&cut.full.is_none());
                println!("U30A CUT name={label} budget={budget} short={short} tentative=false full=false");cases+=1;
            }
        }
        if !early&&!fallback_cut{
            let budget=r.full.unwrap()-1;let cut=run_tier(&g,&records,budget);
            assert!(cut.short.is_some()&&cut.full.is_none()&&cut.tentative.is_none());
            assert_eq!(cut.admitted,ids);assert_eq!(cut.fits,fits);fallback_cut=true;cases+=1;
            println!("U30A CUT name=deep_commit budget={budget} short=true tentative=false full=false");
        }
    }
    assert!(stopped>0&&fallback_cut);
    println!("U30A NATIVE cases={cases} early_histories={stopped} baseline_nodes={} tier_nodes={} peak_cells={cells} peak_units={units} peak_paid_steps={peak}",base.len(),g.0.len());
}
