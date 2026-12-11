"""U20a: measure real storage headroom before a paid survivor ledger.

Observer-only. The proposed address range is NOT allocated or reserved
by the world. No actor input, new opcode, or larger world capacity.
"""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu17_correlated_agreement as u17
import r24nu10_provisional as u10
import r24nu6_restart as u6
import r24nt_factorial as t

def instrument():
    u17.instrument("control")
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        ("   let start=total;let mut crossed=false;",
         """   let mut u20_cells=w.used_cells();let mut u20_units=w.occupied_units();
   let u20_code=w.process(1).unwrap().code.nodes.len();
   assert_eq!(w.total_capacity(),Some(5120));
   assert!((4000..4256).all(|k|w.cell(k).is_none()));
   let start=total;let mut crossed=false;"""),
        ("    let ev=w.events().last().unwrap().clone();",
         """    let ev=w.events().last().unwrap().clone();
    u20_cells=u20_cells.max(w.used_cells());
    u20_units=u20_units.max(w.occupied_units());
    if let EventKind::CellWritten{key,..}=&ev.kind{
     assert!(!(4000..4256).contains(key),"proposed ledger address collision");
    }"""),
        ("   if training{sunk+=total-start;",
         """   u20_cells=u20_cells.max(w.used_cells());
   u20_units=u20_units.max(w.occupied_units());
   assert!((4000..4256).all(|k|w.cell(k).is_none()));
   assert_eq!(w.process(1).unwrap().code.nodes.len(),u20_code);
   println!("R24NU20 STORAGE arm={arm} stream={stream} advance={advance} epoch={epoch} peak_cells={u20_cells} peak_units={u20_units} seller_nodes={u20_code}");
   if training{sunk+=total-start;"""),
    ]))

def audit(path,reference):
    with contextlib.redirect_stdout(io.StringIO()):
        u17.audit(path,"control")
    assert t.load(path)==t.load(reference)
    for load in (u6.exposures,u10.publications):
        assert load(path)==load(reference)
    rows,lives,*_=t.load(path)
    parse=u6.BASE.previous.base.fields
    records={}
    for line in Path(path).read_text().splitlines():
        if not line.startswith("R24NU20 STORAGE "): continue
        x=parse(line)
        k=(*u6.BASE.previous.base.key(x),int(x["epoch"]))
        assert k not in records
        z={f:int(x[f]) for f in ("peak_cells","peak_units","seller_nodes")}
        assert z["peak_cells"]<=1024 and z["peak_units"]<=5120 and z["seller_nodes"]<=4096
        records[k]=z
    assert records.keys()=={(*k,e) for k,rr in rows.items() for e in rr}
    assert len(records)==2304
    def summary(keys):
        vals=[records[k] for k in keys]
        return {"requests":len(vals),"peak_cells":max(z["peak_cells"] for z in vals),
                "peak_units":max(z["peak_units"] for z in vals),
                "peak_seller_nodes":max(z["seller_nodes"] for z in vals),
                "data_headroom":1024-max(z["peak_cells"] for z in vals),
                "shared_headroom":5120-max(z["peak_units"] for z in vals),
                "node_headroom":4096-max(z["seller_nodes"] for z in vals)}
    result={"status":"OBSERVED_STORAGE_HEADROOM_NOT_ALLOCATION_GUARANTEE",
            "all":summary(records),
            "affected":summary([k for k in records if k[0] in (6,8)]),
            "frozen_life":summary([k for k in records if k[:3]==(6,0,0)]),
            "target_requests":[{"key":k,**records[k]} for k in sorted(records) if k[0] in (6,8) and k[-1] in (27,30)]}
    print(json.dumps(result,indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    else: raise SystemExit("instrument | audit LOG FROZEN")
