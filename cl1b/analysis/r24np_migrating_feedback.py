"""R24N-P: migrating fault with fixed environment-only schedule."""
import sys
import r24nl_terminal_latch as l
import r24nn_late_recovery as n
import r24no_replay_coverage as o

CUTOFF=30
PATTERNS=("stationary","migrating")

def instrument(pattern):
    assert pattern in PATTERNS
    n.instrument()
    d=l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    fault_input="(if epoch>=16 {[-9,1,-9]} else {[9,1,-6]})" if pattern=="migrating" else "[9,1,-6]"
    changes=[
        ("(!recovering_fault||epoch<38)","(!recovering_fault||epoch<30)"),
        ("let noise=fault_epoch&&input==[9,1,-6];",f"let noise=fault_epoch&&input=={fault_input};"),
    ]
    p.write_text(d.change(p.read_text(),changes))
    o.append_trace()

if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="instrument":
        instrument(sys.argv[2])
    elif len(sys.argv)==5 and sys.argv[1]=="audit":
        _,_,path,mode,pattern=sys.argv
        l.audit(path,mode,CUTOFF,n.EXTRA)
    elif len(sys.argv)==5 and sys.argv[1]=="coverage":
        _,_,path,mode,pattern=sys.argv
        o.coverage(path,mode,pattern)
    else:
        raise SystemExit("usage: instrument PATTERN | audit LOG MODE PATTERN | coverage LOG MODE PATTERN")
