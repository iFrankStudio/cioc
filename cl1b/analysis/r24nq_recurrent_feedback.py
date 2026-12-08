"""R24N-Q: matched A->B vs A->B->A environmental corruption."""
import sys
import r24np_migrating_feedback as p
import r24no_replay_coverage as o
import r24nl_terminal_latch as l
import r24nn_late_recovery as n

PATTERNS=("migrating","reverting")

def instrument(pattern):
    assert pattern in PATTERNS
    p.instrument("migrating")
    if pattern=="reverting":
        d=l.prior.prior.prior.prior.prior.prior
        source=d.previous.base.SOURCE
        old="(if epoch>=16 {[-9,1,-9]} else {[9,1,-6]})"
        new="(if epoch>=16 && epoch<24 {[-9,1,-9]} else {[9,1,-6]})"
        source.write_text(d.change(source.read_text(),[(old,new)]))

if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="instrument":
        instrument(sys.argv[2])
    elif len(sys.argv)==5 and sys.argv[1] in ("audit","coverage"):
        _,command,path,mode,pattern=sys.argv
        assert pattern in PATTERNS
        if command=="audit":
            l.audit(path,mode,p.CUTOFF,n.EXTRA)
        else:
            o.coverage(path,mode,pattern)
    else:
        raise SystemExit("usage: instrument PATTERN | audit LOG MODE PATTERN | coverage LOG MODE PATTERN")
