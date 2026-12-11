"""U9: cross future response corruption with future demand delay.

Only the missing factorial cell is executed natively. The other three
cells are frozen U6 clean27, U7 and U8 artifacts, each with sham/restart.
No actor modification or access to a future label.
"""
import contextlib
import io
import json
import sys
from pathlib import Path
import r24nu6_restart as u6
import r24nu7_response_fork as u7
import r24nu8_delayed_demand as u8
import r24nt_factorial as t
from r24nu1_demand_decoupling import streams, render

def instrument(mode):
    u7.instrument(mode)
    p=u6.BASE.previous.base.SOURCE
    p.write_text(u6.BASE.change(p.read_text(),[
        (render(streams("baseline")),render(u8.delayed_streams()))
    ]))

def audit(path,mode):
    u6.audit(path,"clean27",mode,post_conflict_fork=True,
             streams_override=u8.delayed_streams())
    rows,lives,*_=t.load(path)
    for k,rr in rows.items():
        assert [int(rr[e]["target"]) for e in range(64)]==u8.delayed_streams()[k[1]]
    print(json.dumps({"status":"CROSSED_WORLD_LAW_AUDIT","mode":mode,"lives":len(lives)}))

def compare(root):
    paths={tag:[root/tag/(prefix+mode)/"native.log" for mode in ("sham","restart")]
           for tag,prefix in (("u6","r24nu6-clean27-"),("u7","r24nu7-"),
                              ("u8","r24nu8-"),("u9","r24nu9-"))}
    # Independently validate the two new edges of the factorial square,
    # using the frozen response and demand comparators, not merely totals.
    with contextlib.redirect_stdout(io.StringIO()):
        u7.compare(*paths["u9"],*paths["u8"])
        u8.compare(*paths["u9"],*paths["u7"])
    data={tag:[t.load(p) for p in ps] for tag,ps in paths.items()}
    ex={tag:[u6.exposures(p) for p in ps] for tag,ps in paths.items()}
    keys=set(ex["u6"][0])
    assert len(keys)==8 and all(k[-1]==27 for k in keys)
    for tag in data:
        for exposures in ex[tag]:
            assert {k:v for k,v in exposures.items() if k[-1]<=27}==ex["u6"][0]
    pairs=[]
    for kk in sorted(keys):
        k=kk[:3]
        series={}
        for tag,(a,b) in data.items():
            ar,al,aq,ao,ad,am=a
            br,bl,bq,bo,bd,bm=b
            hard=0;sales=0;ss=[]
            for e in range(27,64):
                x,y=ar[k][e],br[k][e]
                assert x["target"]==y["target"]
                if e>27 and x["target"]=="1": hard+=1
                sales+=int(y["sold"]=="true")-int(x["sold"]=="true")
                ss.append({"epoch":e,"offset":e-27,"opportunities":hard,"sales":sales,
                           "net":int(y["seller_remaining"])-int(x["seller_remaining"]),
                           "saving":int(x["cumulative_world_cost"])-int(y["cumulative_world_cost"])})
            assert ss[-1]["sales"]==int(bl[k]["correct_sales"])-int(al[k]["correct_sales"])
            assert ss[-1]["net"]==int(bl[k]["seller_net"])-int(al[k]["seller_net"])
            assert ss[-1]["saving"]==int(al[k]["world_spent"])-int(bl[k]["world_spent"])
            series[tag]=ss
        by_op={}
        for tag,ss in series.items():
            # Last row after each relevant opportunity, including the
            # intervening unrelated tasks; not a wall-clock comparison.
            by_op[tag]={s["opportunities"]:s for s in ss}
            assert set(by_op[tag])==set(range(13))
        interaction=[]
        for n in range(13):
            interaction.append({"opportunities":n,**{f:by_op["u9"][n][f]-by_op["u8"][n][f]-by_op["u7"][n][f]+by_op["u6"][n][f]
                                for f in ("sales","net","saving")}})
        pairs.append({"key":k,"series":series,"interaction":interaction,
                      "first_positive":{tag:{f:next((z["offset"] for z in ss if z[f]>0),None) for f in ("net","saving")} for tag,ss in series.items()},
                      "terminal":{tag:ss[-1] for tag,ss in series.items()}})
    print(json.dumps({"status":"MATCHED_2X2_FUTURE_FORK_NOT_LEARNING",
                      "pairs":pairs,"interaction_is_difference_of_restart_effects":True},indent=2))

if __name__=="__main__":
    cmd,*args=sys.argv[1:]
    if cmd=="instrument": instrument(*args)
    elif cmd=="audit": audit(*args)
    elif cmd=="compare": compare(Path(args[0]))
    else: raise SystemExit("instrument MODE | audit LOG MODE | compare ARTIFACT_ROOT")
