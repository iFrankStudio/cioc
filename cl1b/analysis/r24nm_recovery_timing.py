"""R24N-M: matched recovery timing sensitivity; no actor changes."""
import sys
import r24nl_terminal_latch as l

CUTOFFS=(10,22,30,38)

def instrument(cutoff):
    assert cutoff in CUTOFFS
    l.instrument()
    d=l.prior.prior.prior.prior.prior.prior
    p=d.previous.base.SOURCE
    # Environment only: the cutoff is not a VM register, sensor or instruction.
    old="(!recovering_fault||epoch<16)"
    new=f"(!recovering_fault||epoch<{cutoff})"
    p.write_text(d.change(p.read_text(),[(old,new)]))

if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="instrument":
        instrument(int(sys.argv[2]))
    elif len(sys.argv)==4 and sys.argv[1]=="audit":
        cutoff=int(sys.argv[3])
        assert cutoff in CUTOFFS
        l.audit(sys.argv[2],"recovering",cutoff)
    else:
        raise SystemExit("usage: instrument CUTOFF | audit LOG CUTOFF")
