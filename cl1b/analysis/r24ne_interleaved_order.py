"""R24N-E: interleaved demand order holdout; no new actor policy."""
import json
import sys
from pathlib import Path
import r24nd_continuation_horizon as prior
OLD=" let streams=[[0_usize,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,1,2,3,2,3],[1_usize,0,0,0,0,0,0,0,0,1,1,1,1,1,1,1,1,1,2,3,2,3]];"
NEW=" let streams=[[0_usize,0,0,0,1,0,1,0,1,2,1,0,1,3,1,0,1,2,1,3,1,1],[1_usize,0,0,0,0,1,0,1,0,2,1,0,1,3,1,0,1,2,1,3,1,1]];"
def instrument():
    prior.instrument()
    p=prior.previous.base.SOURCE
    s=p.read_text()
    assert s.count(OLD)==1
    p.write_text(s.replace(OLD,NEW,1))
def audit(path):
    # Reuse the exact R24N-D denominator and accounting audit.
    prior.audit(path)
    parse=prior.previous.base.fields
    rows=[parse(x) for x in Path(path).read_text().splitlines() if x.startswith("R24ND SALE ")]
    lost=[parse(x) for x in Path(path).read_text().splitlines() if x.startswith("R24ND CENSORED ")]
    streams=[[0,0,0,0,1,0,1,0,1,2,1,0,1,3,1,0,1,2,1,3,1,1],[1,0,0,0,0,1,0,1,0,2,1,0,1,3,1,0,1,2,1,3,1,1]]
    assert all(sorted(s)==[0]*8+[1]*10+[2]*2+[3]*2 for s in streams)
    for row in rows:
        assert int(row["target"])==streams[int(row["stream"])][int(row["epoch"])]
    print(json.dumps({"status":"INTERLEAVED_ORDER_ACCOUNTED","completed":len(rows),"censored":len(lost)}))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
