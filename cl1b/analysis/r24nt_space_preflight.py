"""R24N-T candidate-cell preflight; passive, no actor or world-law change.

3105 is a candidate only. This detects actual native aliases in the complete
S fixture matrix, not counterfactual reachability in a modified T graph.
"""
import json
import sys
from pathlib import Path
import r24ns_terminal_deferral as s

CANDIDATE = 3105

def instrument(case, variant):
    s.instrument(case, variant)
    d = s.r.l.prior.prior.prior.prior.prior.prior
    p = d.previous.base.SOURCE
    source = p.read_text()
    assert str(CANDIDATE) not in source
    assert str(CANDIDATE) not in d.HELPER.read_text()
    # No initialized candidate cell, no writes, no read result returned to CIL.
    # Observe host-side inputs after admission and all paid native events.
    patches = [
        ("  'life:\n  for epoch", """  let mut cell_reads=0_u64;let mut cell_writes=0_u64;
  let mut peak_cells=w.used_cells();let mut peak_units=w.occupied_units();
  assert!(w.cell(3105).is_none());
  'life:
  for epoch"""),
        ("   let start=total;let mut crossed=false;", """   assert!(w.cell(3105).is_none(),"candidate aliased by host input");
   peak_cells=peak_cells.max(w.used_cells());peak_units=peak_units.max(w.occupied_units());
   let start=total;let mut crossed=false;"""),
        ("    if ev.process==1{\n     seller_steps+=1;", """    match &ev.kind{
     EventKind::CellRead{key,..}=>{assert_ne!(*key,3105,"candidate read pid={} pc={}",ev.process,ev.pc);cell_reads+=1;}
     EventKind::CellWritten{key,..}=>{assert_ne!(*key,3105,"candidate write pid={} pc={}",ev.process,ev.pc);cell_writes+=1;peak_cells=peak_cells.max(w.used_cells());peak_units=peak_units.max(w.occupied_units());}
     EventKind::CellWriterSensed{key,..}=>{assert_ne!(*key,3105,"candidate provenance alias");}
     EventKind::NativeCellWriteSuppressed{..}|EventKind::GraphEncoded{..}|EventKind::GraphReplaced{..}=>panic!("unexpected indirect storage opcode in fixture"),
     _=>{}
    }
    if ev.process==1{
     seller_steps+=1;"""),
        ("  assert_eq!(sunk,0);", """  assert!(w.cell(3105).is_none(),"candidate aliased by host response");
  println!("R24NT SPACE arm={arm} stream={stream} advance={advance} cell_reads={cell_reads} cell_writes={cell_writes} peak_cells={peak_cells} peak_units={peak_units}");
  assert_eq!(sunk,0);"""),
    ]
    p.write_text(d.change(source, patches))

def audit(path, case, variant):
    rows, lives, queries, other = s.records(path)
    base = s.r.l.prior.prior.prior.prior.prior.prior.previous.base
    spaces = {}
    for line in Path(path).read_text().splitlines():
        if line.startswith("R24NT SPACE "):
            x = base.fields(line)
            k = base.key(x)
            assert k not in spaces
            spaces[k] = {f: int(x[f]) for f in ("cell_reads","cell_writes","peak_cells","peak_units")}
    assert spaces.keys() == lives.keys()
    assert len(spaces) == 36
    for k, x in spaces.items():
        assert x["cell_reads"] > 0 and x["cell_writes"] > 0
        assert 0 < x["peak_cells"] < 1024
        assert 0 < x["peak_units"] < 5120
        assert len(rows[k]) == 64
        assert int(lives[k]["stranded"]) == 0
    print(json.dumps({
        "status": "OBSERVED_ALIAS_FREE_ONLY_NOT_STATIC_REACHABILITY_PROOF",
        "case": case, "variant": variant, "candidate": CANDIDATE,
        "lives": len(spaces),
        "native_reads": sum(x["cell_reads"] for x in spaces.values()),
        "native_writes": sum(x["cell_writes"] for x in spaces.values()),
        "min_cell_headroom": min(1024-x["peak_cells"] for x in spaces.values()),
        "min_total_headroom": min(5120-x["peak_units"] for x in spaces.values()),
        "per_life": [{"key": k, **x} for k,x in sorted(spaces.items())],
    }, indent=2))

if __name__ == "__main__":
    command, *args = sys.argv[1:]
    if command == "instrument":
        instrument(*args)
    elif command == "audit":
        audit(*args)
    else:
        raise SystemExit("instrument CASE VARIANT | audit LOG CASE VARIANT")
