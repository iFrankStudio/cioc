"""U22d: substitute accepted compact evaluator in the U22a lifecycle."""
import json
import sys
from pathlib import Path
import r24nu22a_checkpoint_ledger as a
import r24nu21e_suffix_revalidation as e
import r24nu6_restart as u6

def instrument():
    e.EVALUATOR=Path("cl0/crates/world/tests/cl1b_c39_r24nu22b_compact_revalidation.rs")
    a.instrument()
    h=u6.BASE.HELPER
    h.write_text(u6.BASE.change(h.read_text(),[
        ("value:650000,next:cmp","value:850000,next:cmp")
    ]))

def audit(log,reference,u22a_log):
    a.audit(log,reference)
    import r24nt_factorial as t
    new=t.load(log); old=t.load(u22a_log); key=(6,0,0)
    def resources(path):
        rows=[]
        for line in Path(path).read_text().splitlines():
            if line.startswith("U22A RESOURCE "):
                rows.append({k:int(v) for k,v in (x.split("=",1) for x in line.split()[2:])})
        assert rows
        return {k:max(r[k] for r in rows) for k in ("peak_cells","peak_units","nodes")}
    before=resources(u22a_log); after=resources(log)
    assert before["nodes"]-after["nodes"]==198
    def events(path):
        return [l for l in Path(path).read_text().splitlines() if l.startswith(("U22A BOUND ","U22A REPLAYED ","U21E SUFFIX "))]
    print(json.dumps({"status":"COMPACT_LIFECYCLE_SUBSTITUTION_NOT_CERTIFICATE",
                      "old_peak":before,"new_peak":after,
                      "peak_delta":{k:after[k]-before[k] for k in before},
                      "same_binding_and_suffix_events":events(log)==events(u22a_log),
                      "life_delta_vs_u22a":{f:int(new[1][key][f])-int(old[1][key][f]) for f in ("world_spent","seller_net","correct_sales","stranded")}},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument":instrument()
    elif cmd=="audit":audit(*args)
    else:raise SystemExit("instrument | audit LOG FROZEN U22A_LOG")
