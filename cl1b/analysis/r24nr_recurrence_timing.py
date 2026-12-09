"""R24N-R: recovery-only recurrence timing sensitivity; no actor changes."""
import sys
import r24nq_recurrent_feedback as q
import r24np_migrating_feedback as p
import r24no_replay_coverage as o
import r24nl_terminal_latch as l
import r24nn_late_recovery as n

CASES={"migrating":None,"return21":21,"return24":24,"return27":27}

def instrument(case):
    epoch=CASES[case]
    q.instrument("migrating" if epoch is None else "reverting")
    if epoch is not None and epoch!=24:
        d=l.prior.prior.prior.prior.prior.prior
        source=d.previous.base.SOURCE
        old="(if epoch>=16 && epoch<24 {[-9,1,-9]} else {[9,1,-6]})"
        new=old.replace("epoch<24",f"epoch<{epoch}")
        source.write_text(d.change(source.read_text(),[(old,new)]))

if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="instrument":
        instrument(sys.argv[2])
    elif len(sys.argv)==5 and sys.argv[1] in ("audit","coverage"):
        _,command,path,mode,case=sys.argv
        assert mode=="recovering"
        epoch=CASES[case]
        if command=="audit":
            l.audit(path,mode,p.CUTOFF,n.EXTRA)
        else:
            o.coverage(path,mode,"migrating" if epoch is None else "reverting",
                       24 if epoch is None else epoch)
    else:
        raise SystemExit("usage: instrument CASE | audit LOG recovering CASE | coverage LOG recovering CASE")
