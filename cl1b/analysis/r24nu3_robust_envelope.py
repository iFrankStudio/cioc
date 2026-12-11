"""Offline robust fixed-policy envelope from accepted T/U1/U2 reports.
No policy fitting, no actor execution; scenarios are selected fixtures, not a distribution.
"""
import json
import sys
from collections import defaultdict
from pathlib import Path
from zipfile import ZipFile

VARIANTS=('00','01','10','11')
METRICS=('hard_sales','hard_completed','correct_sales','world_spent','first_fresh_after16','first_hard_sale_after16')


def read(path,name,status):
    with ZipFile(path) as z:
        r=json.loads(z.read(name))
    assert r['status']==status
    return r


def add(data,scenario,p):
    key=tuple(p['key'])
    for v,side in ((p['a'],'a_metrics'),(p['b'],'b_metrics')):
        m={f:p[side][f] for f in METRICS}
        assert m['hard_completed']==12 and all(x is not None for x in m.values())
        k=(scenario,key,v)
        assert k not in data or data[k]==m
        data[k]=m


def main(t,u1,u2):
    data={}
    for case in ('migrating','return21','return24','return27'):
        r=read(t,case+'.json','FACTORIAL_GATES_PASS_NOT_AUTONOMOUS_LEARNING')
        assert len(r['pairs'])==32
        for p in r['pairs']: add(data,case,p)
    r=read(u1,'decoupling.json','PAIRED_GATES_PASS_DECONFOUNDING_NOT_ESTABLISHED')
    assert len(r['pairs'])==192
    for p in r['pairs']:
        scenario=p['case'] if p['profile']=='baseline' else p['case']+'-'+p['profile']
        add(data,scenario,p)
    r=read(u2,'matched-future.json','MATCHED_FUTURE_GATES_PASS_NOT_LEARNING')
    assert len(r['pairs'])==64 and r['hard_sale_sign_reversals']==16
    for p in r['pairs']:
        add(data,'return24',p['baseline'])
        add(data,'return24-'+p['future'],p['counterfactual'])
    scenarios=sorted({s for s,k,v in data})
    keys=sorted({k for s,k,v in data})
    assert len(scenarios)==10 and len(keys)==8 and len(data)==320
    results={}
    for v in VARIANTS:
        rows=[]
        for s in scenarios:
            for k in keys:
                m=data[s,k,v]
                oracle=max(data[s,k,w]['hard_sales'] for w in VARIANTS)
                rows.append({'scenario':s,'key':k,**m,'hard_regret':oracle-m['hard_sales']})
        results[v]={'min_hard_sales':min(x['hard_sales'] for x in rows),
                    'max_hard_regret':max(x['hard_regret'] for x in rows),
                    'sum_hard_regret':sum(x['hard_regret'] for x in rows),
                    'mean_hard_sales':sum(x['hard_sales'] for x in rows)/len(rows),
                    'mean_world_spent':sum(x['world_spent'] for x in rows)/len(rows),
                    'mean_fresh_epoch':sum(x['first_fresh_after16'] for x in rows)/len(rows),
                    'scenario_hard_sales':{s:sorted({x['hard_sales'] for x in rows if x['scenario']==s}) for s in scenarios}}
    print(json.dumps({'status':'DESCRIPTIVE_ROBUST_ENVELOPE_NOT_LEARNING','scenarios':scenarios,'keys':keys,'policies':results},indent=2))

if __name__=='__main__':
    main(*map(Path,sys.argv[1:]))
