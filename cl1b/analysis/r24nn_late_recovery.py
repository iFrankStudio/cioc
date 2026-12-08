"""R24N-N: late recovery followed by six additional paid demand cycles."""
import sys
import r24nl_terminal_latch as l
import r24nk_recovery_horizon as k
import r24nm_recovery_timing as m

EXTRA=6
CUTOFF=38

def instrument():
    m.instrument(CUTOFF)
    d=l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    tail=","+",".join(map(str,[0,0,1]*EXTRA))
    extended=k.NEW.replace("],[",tail+"],[").replace("]];",tail+"]];")
    p.write_text(d.change(p.read_text(),[(k.NEW,extended),("assert_eq!(customers,46);","assert_eq!(customers,64);")]))

if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==4 and sys.argv[1]=="audit" and sys.argv[3] in ("persistent","recovering"):
        l.audit(sys.argv[2],sys.argv[3],CUTOFF,EXTRA)
    else: raise SystemExit("usage: instrument | audit LOG MODE")
