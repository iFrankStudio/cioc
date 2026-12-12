"""U23d-B: isolate stable one-word perturbations of the paid terminal gate."""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu23da_terminal_scope as da
import r24nu6_restart as u6
import r24nt_factorial as t
import r24nu10_provisional as u10

MODES=("sham","live_label","saved_label","live_end","count","pending")

def instrument(mode):
    assert mode in MODES
    da.instrument()
    p=u6.BASE.previous.base.SOURCE
    s=p.read_text()
    s=u6.BASE.change(s,[
        ("let mut u23d_exhausted=false;",
         "let mut u23db_fault:Option<(i64,i64)>=None;let mut u23db_exposures=0_u64;let mut u23db_returns=0_u64;let mut u23d_exhausted=false;"),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    if u21_treated&&ev.process==1{
     let next=w.process(1).unwrap().pc;
     if ev.pc==485&&w.cell(4230)==Some(1)&&w.cell(4026)==Some(1)&&w.cell(4224)==Some(1)&&w.cell(4226)==Some(3739)&&w.cell(4225)==Some(56173)&&w.cell(4227)==Some(0){
      assert_eq!(u23db_exposures,0);assert!(u23db_fault.is_none());assert_eq!(w.cell(4232),Some(0));
      let key=match "__MODE__"{
       "sham"|"live_label"=>2107,
       "saved_label"=>r24n_continuation::slot_for(2107),
       "live_end"=>304,
       "count"=>4226,
       "pending"=>4227,
       _=>unreachable!(),
      };
      let old=w.cell(key).unwrap();
      let new=match "__MODE__"{"sham"=>old,"live_end"=>old-4,"count"=>old-1,_=>old+1};
      set(&mut w,key,new);assert_eq!(w.cell(key),Some(new));
      u23db_fault=Some((key,old));u23db_exposures+=1;
      println!("U23DB INJECT mode=__MODE__ epoch={epoch} key={key} old={old} new={new}");
     }else if next==486{
      if let Some((key,old))=u23db_fault.take(){
       let flag=w.cell(4232).unwrap();assert_eq!(flag,if "__MODE__"=="sham"{1}else{0});
       set(&mut w,key,old);assert_eq!(w.cell(key),Some(old));u23db_returns+=1;
       println!("U23DB RETURN mode=__MODE__ epoch={epoch} flag={flag} key={key}");
      }
     }
    }""".replace("__MODE__",mode)),
        ("   if training{sunk+=total-start;",
         """   assert!(u23db_fault.is_none());
   assert_eq!(u23db_exposures,u23db_returns);
   if training{sunk+=total-start;"""),
    ])
    p.write_text(s)

def audit(mode,log,reference,u22d_log,u23da_log):
    assert mode in MODES
    with contextlib.redirect_stdout(io.StringIO()):
        da.ca.audit(log,reference,u22d_log)
    events={"INJECT":[],"RETURN":[]};requests=[];commits=[]
    for line in Path(log).read_text().splitlines():
        if line.startswith("U23DB "):
            _,tag,*fields=line.split()
            row=dict(s.split("=",1) for s in fields)
            assert row.pop("mode")==mode
            events[tag].append({k:int(v) for k,v in row.items()})
        elif line.startswith("U23DA "):
            _,tag,*fields=line.split()
            row={k:int(v) for k,v in (s.split("=",1) for s in fields)}
            if tag=="SCOPE":commits.append(row)
            elif tag=="REQUEST":requests.append(row)
            else:raise AssertionError(tag)
    assert len(events["INJECT"])==len(events["RETURN"])==1
    a,b=events["INJECT"][0],events["RETURN"][0]
    assert a["epoch"]==b["epoch"] and a["key"]==b["key"]
    assert (a["old"]==a["new"])==(mode=="sham")
    expected=int(mode=="sham")
    assert b["flag"]==len(commits)==expected
    assert len(requests)==64 and sum(r["commits"] for r in requests)==expected
    assert all(r["flag"]==r["commits"] for r in requests)
    assert all(r["exhausted"]==1 for r in requests if r["commits"])
    assert sum(r["flag"] for r in requests)==expected
    def summaries(path):
        return [l for l in Path(path).read_text().splitlines()
                if l.startswith(("U23B ACCOUNT ","U23C ","U22A BOUND ","U22A REPLAYED "))]
    assert summaries(log)==summaries(u23da_log)
    k=(6,0,0);new=t.load(log)[1][k];old=t.load(u23da_log)[1][k]
    delta={f:int(new[f])-int(old[f]) for f in ("world_spent","seller_net","correct_sales","stranded")}
    assert delta["correct_sales"]==delta["stranded"]==0
    print(json.dumps({"status":"TERMINAL_GATE_SINGLE_WORD_INTERVENTION",
                      "mode":mode,"events":events,"commits":commits,
                      "requests":len(requests),"unknown":sum(r["flag"]==0 for r in requests),
                      "life_delta_vs_u23da":delta},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument(*args)
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument MODE | audit MODE LOG FROZEN U22D_LOG U23DA_LOG")
