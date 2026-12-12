"""U23d-C: use the exact accepted terminal graph for budget-cut tests."""
import r24nu23da_terminal_scope as da
import r24nu6_restart as u6

TEST=r"""
#[cfg(test)]
mod u23dc_test{
    use super::*;
    use cl0_world::{EventKind,Intervention,Process,World};

    fn run(code:&[Op],words:i64,budget:u64)->(u64,Option<u64>,bool){
        let mut w=World::with_strict_capacity(1024,4096,5120);
        let mut p=Process::new(1,code.to_vec(),budget);p.pc=485;w.load(p).unwrap();
        let end=2000+words;
        for (key,value) in [(U23_SCOPE,0),(U23_ACTIVE,1),(4026,1),(U23_OK,1),
            (U23_PENDING,0),(U23_COUNT,3739),(U23_LAST,56173),(304,end),(slot_for(304),end)]{
            w.intervene(Intervention::SetCell{key,value}).unwrap();
        }
        for q in 2000..end{
            let value=(q%13)-6;
            for key in [q,slot_for(q)]{
                w.intervene(Intervention::SetCell{key,value}).unwrap();
            }
        }
        let cells=w.used_cells();let units=w.occupied_units();
        let mut steps=0_u64;let mut commit=None;
        while w.process(1).unwrap().pc!=486&&w.step(){
            steps+=1;
            assert_eq!(w.total_compute_inventory(),Some(budget-steps));
            assert_eq!(w.used_cells(),cells);
            assert_eq!(w.occupied_units(),units);
            let ev=w.events().last().unwrap();
            assert!(!matches!(&ev.kind,EventKind::Trapped(_)));
            if let EventKind::CellWritten{key,value}=&ev.kind{
                assert_eq!((*key,*value),(U23_SCOPE,1));assert!(commit.replace(steps).is_none());
            }
        }
        assert_eq!(w.cell(U23_SCOPE),Some(i64::from(commit.is_some())));
        let returned=w.process(1).unwrap().pc==486;
        if !returned{assert_eq!(steps,budget);}
        (steps,commit,returned)
    }

    #[test]
    fn u23dc_exact_terminal_interruptions(){
        let mut code=vec![Op::Halt;487];
        code[485]=Op::Const{dst:0,value:-1,next:486};
        u23_terminal(&mut code);
        assert!(code.len()>487&&code.len()<=547);
        let mut cases=0_u64;
        for words in [96_i64,108,160]{
            let (returned,commit,done)=run(&code,words,4096);
            let at=commit.unwrap();assert!(done);assert!(at<returned);
            let mut budgets=if words==108{(1..at).collect::<Vec<_>>()}
                else{vec![1,at/2,at-1]};
            budgets.extend([at,returned]);
            for budget in budgets{
                let (steps,actual,finished)=run(&code,words,budget);
                assert_eq!(actual,if budget<at{None}else{Some(at)});
                assert_eq!(finished,budget>=returned);
                assert_eq!(steps,budget.min(returned));
                cases+=1;
            }
            println!("U23DC LENGTH words={words} commit={at} return={returned}");
        }
        println!("U23DC INTERRUPT cases={cases} exact_graph=true");
    }
}
"""

if __name__=="__main__":
    da.instrument()
    h=u6.BASE.HELPER
    h.write_text(h.read_text()+"\n"+TEST)
