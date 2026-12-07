"""R24N-G: single-epoch noisy response, same underlying service truth.

The perturbation is applied to the environment response by input and epoch,
never by treatment, restore path, or actor identity. No actor changes.
"""
import json
import sys
from pathlib import Path
import r24nf_frontier_replacement as prior
PATCHES=[
  [
    "let mut rejected_depth=0_i64;",
    "let mut rejected_depth=0_i64;let mut noisy_responses=0_u64;let fault_epoch=(stream==0&&epoch==6)||(stream==1&&epoch==5);"
  ],
  [
    "set(&mut w,v,target(p,input));queries.push(input);",
    "let noise=fault_epoch&&input==[9,1,-6];let response=target(p,input)+i64::from(noise);if noise{noisy_responses+=1;assert_eq!(noisy_responses,1);}set(&mut w,v,response);queries.push(input);"
  ],
  [
    "if ev.pc==feedback_bad{assert!(restoring);feedback_mismatch_slot+=1;restoring=false;}",
    "if ev.pc==feedback_bad{assert!(restoring);assert_eq!(w.cell(r24n_continuation::VALID),Some(0));assert_eq!(restored_slot,0);feedback_mismatch_slot+=1;restoring=false;}"
  ],
  [
    "R24NF SALE arm={arm}",
    "R24NF SALE arm={arm} fault_epoch={fault_epoch} noisy={noisy_responses}"
  ],
  [
    "R24NF CENSORED arm={arm}",
    "R24NF CENSORED arm={arm} fault_epoch={fault_epoch} noisy={noisy_responses}"
  ]
]
def instrument():
    prior.instrument()
    d=prior.prior.prior
    p=d.previous.base.SOURCE
    p.write_text(d.change(p.read_text(),PATCHES))
def audit(path):
    prior.audit(path)
    parse=prior.prior.prior.previous.base.fields
    key=prior.prior.prior.previous.base.key
    lines=Path(path).read_text().splitlines()
    rr=[parse(x) for x in lines if x.startswith("R24NF SALE ")]
    cc=[parse(x) for x in lines if x.startswith("R24NF CENSORED ")]
    exposures=[]
    for x in rr+cc:
        a,s,p=key(x)
        designated=int(x["epoch"])==(6 if s==0 else 5)
        assert x["fault_epoch"]==str(designated).lower()
        assert int(x["noisy"]) in (0,1)
        if int(x["noisy"]):
            assert designated
            if "target" in x: assert x["target"]=="1"
        if designated:
            exposures.append({"key":[a,s,p],"epoch":int(x["epoch"]),"observed_noise":int(x["noisy"]),"feedback_mismatch":int(x["feedback_mismatch"]) if "feedback_mismatch" in x else None,"restored":int(x["restored"]) if "restored" in x else None,"sold":x.get("sold"),"censored":x in cc})
        if int(x.get("feedback_mismatch",0)):
            assert x["sold"]=="false" and int(x["restored"])==0
    # Report all planned exposures, including those never reached.
    expected={(a,s,p) for a in range(5) for s,p in [(0,0),(1,0),(1,2000000),(1,5000000)]}
    observed={tuple(x["key"]) for x in exposures}
    assert len(observed)==len(exposures)
    print(json.dumps({"status":"FAULT_EXPOSURE_AND_ACCOUNTING_ONLY","planned":20,"exposures":exposures,"unarrived_faults":sorted(expected-observed),"direct_noisy_responses":sum(int(x["noisy"]) for x in rr+cc),"feedback_mismatches":sum(int(x["feedback_mismatch"]) for x in rr)},indent=2))
if __name__=="__main__":
    if sys.argv[1:]==["instrument"]: instrument()
    elif len(sys.argv)==3 and sys.argv[1]=="audit": audit(sys.argv[2])
    else: raise SystemExit("usage: instrument | audit LOG")
