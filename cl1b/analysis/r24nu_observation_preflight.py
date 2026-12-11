"""Offline R24N-U observation audit; no learner, no native modifications.

Usage: python r24nu_observation_preflight.py REPORTS.zip NATIVE_ZIP_DIR
Native ZIP names: r24ntu-<case>-<variant>.zip (from repaired T run).
"""
import hashlib
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path
from zipfile import ZipFile

CASES = ('migrating', 'return21', 'return24', 'return27')
VARIANTS = ('00', '01', '10', '11')
EDGES = (('00', '10'), ('01', '11'), ('00', '01'), ('10', '11'))
FEATURES = ('marker', 'current_replay', 'conflict_history', 'query_count', 'query_history')
METRICS = ('hard_sales', 'first_fresh_after16', 'first_hard_sale_after16', 'world_spent', 'correct_sales')


def fields(line):
    return dict(token.split('=', 1) for token in line.split()[2:])


def load(path):
    with ZipFile(path) as archive:
        lines = archive.read('native.log').decode().splitlines()
    queries, decisions = defaultdict(list), defaultdict(dict)
    for line in lines:
        if not line.startswith(('R24NO QUERY ', 'R24NT DECISION ')):
            continue
        x = fields(line)
        k = tuple(int(x[f]) for f in ('arm', 'stream', 'advance'))
        if k[0] not in (6, 8):
            continue
        e = int(x['epoch'])
        if line.startswith('R24NO QUERY '):
            q = queries[k, e]
            assert int(x['seq']) == len(q)
            # Only input, response and replay context; no truth/noisy/target/epoch.
            q.append((x['input'], int(x['observed']), x['replay']))
        else:
            assert e not in decisions[k]
            decisions[k][e] = {f: int(x[f]) for f in ('seen', 'retry', 'permit', 'deferred', 'publication')}
    return queries, decisions


def observe(data, k, e):
    queries, decisions = data
    d = decisions[k][e]
    marker = (d['seen'], d['retry'])
    current = tuple(queries[k, e])
    assert current and all(q[2] == 'true' for q in current)
    history = tuple((v['seen'], v['retry'], v['deferred'], tuple(queries[k, t]))
                    for t, v in sorted(decisions[k].items()) if t < e)
    # Hypothetical lossless query history; no epoch IDs, gaps or empty requests.
    # Not asserted to be currently retained or free to access in CIL.
    full = tuple(tuple(queries[k, t]) for t in range(e) if queries.get((k, t)))
    return (marker, (marker, current), (marker, current, history),
            (marker, current, history, sum(map(len, full))), (marker, current, history, full))


def main(report_path, directory):
    reports = ZipFile(report_path)
    digests = {'reports': hashlib.sha256(Path(report_path).read_bytes()).hexdigest()}
    groups = {f: defaultdict(list) for f in FEATURES}
    deltas = defaultdict(lambda: defaultdict(Counter))
    exposure_counts = Counter()
    for case in CASES:
        report = json.loads(reports.read(case + '.json'))
        assert report['case'] == case and report['status'] == 'FACTORIAL_GATES_PASS_NOT_AUTONOMOUS_LEARNING'
        data = {}
        for v in VARIANTS:
            path = directory / f'r24ntu-{case}-{v}.zip'
            digests[f'{case}-{v}'] = hashlib.sha256(path.read_bytes()).hexdigest()
            data[v] = load(path)
        assert len(report['pairs']) == 32
        keys = set()
        for p in report['pairs']:
            k, a, b, e = tuple(p['key']), p['a'], p['b'], p['exposure']
            assert (a, b) in EDGES and (k, a, b) not in keys
            keys.add((k, a, b))
            for v, side in ((a, 'a_metrics'), (b, 'b_metrics')):
                assert p[side]['decisions'] == [dict(epoch=t, **d) for t, d in sorted(data[v][1][k].items())]
            edge = f'{a}->{b}'
            exposure_counts[case, edge, e is not None] += 1
            m, n = p['a_metrics'], p['b_metrics']
            for metric in METRICS:
                assert m[metric] is not None and n[metric] is not None
                deltas[edge][metric][n[metric] - m[metric]] += 1
            if e is None:
                assert all(m[f] == n[f] for f in METRICS)
                continue
            # Counterfactual label is evaluator-only. Primary endpoint only:
            # positive means permission improves hard sales; negative harms it.
            delta = n['hard_sales'] - m['hard_sales']
            da, db = data[a][1][k][e], data[b][1][k][e]
            assert da['retry'] == db['retry'] == 0 and da['deferred'] == 0 and db['deferred'] == 1
            oa, ob = observe(data[a], k, e), observe(data[b], k, e)
            assert oa == ob
            for f, obs in zip(FEATURES, oa):
                # Separate each edge: other policy bit held fixed. No case/life ID in feature.
                groups[f][edge, obs].append((case, k, delta))
    results = {}
    for f, g in groups.items():
        mixed = []
        for (edge, obs), items in g.items():
            ds = [x[2] for x in items]
            if min(ds) < 0 < max(ds):
                mixed.append({'edge': edge, 'feature_sha256': hashlib.sha256(repr(obs).encode()).hexdigest(),
                              'cases': dict(Counter(x[0] for x in items)), 'hard_sale_delta': dict(Counter(ds)),
                              'minimum_hard_sale_regret': min(sum(max(0, d) for d in ds), sum(max(0, -d) for d in ds))})
        results[f] = {'groups': len(g), 'mixed_sign_groups': mixed,
                      'mixed_sign_pairs': sum(sum(x['cases'].values()) for x in mixed),
                      'minimum_hard_sale_regret': sum(x['minimum_hard_sale_regret'] for x in mixed)}
    print(json.dumps({'status': 'OBSERVATION_AUDIT_NOT_LEARNING', 'digests': digests,
                      'exposure_counts': [{'case': c, 'edge': e, 'exposed': b, 'n': n} for (c, e, b), n in exposure_counts.items()],
                      'deltas': deltas, 'features': results}, indent=2, sort_keys=True))


if __name__ == '__main__':
    main(Path(sys.argv[1]), Path(sys.argv[2]))
