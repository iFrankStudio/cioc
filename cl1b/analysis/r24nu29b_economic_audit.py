"""U29b read-only settlement accounting; no projection is a life result."""
import ast
import json
import re
import sys
from pathlib import Path

SELLER_INITIAL = 3_120_000
BUYER_INITIAL = 100_000
WAKE = 1
EXPECTED = {
    "recurring_paid": (4, 5, 54_000, 1_000),
    "recurring_free": (4, 5, 50_000, 0),
    "second_rejected": (2, -1, 51_000, 1_000),
    "first_free": (0, 1, 0, 1_000),
}
PATTERN = re.compile(
    r"U29B CASE name=(\w+) requests=(\d+) ack=(-?\d+) paid=(\d+) "
    r"seller_steps=(\d+) buyer_steps=(\d+) marginal_net=(-?\d+) "
    r"settlements=(\[.*?\]) results=(\[.*?\]) cells=(\d+) units=(\d+)"
)
RESULTS = [-6, 4, 6, 8]

def audit(text):
    rows = {}
    for line in text.splitlines():
        m = PATTERN.fullmatch(line.strip())
        if not m:
            continue
        name, requests, ack, paid, seller_steps, buyer_steps, reported, settlements, results, cells, units = m.groups()
        requests, ack, paid, seller_steps, buyer_steps, reported, cells, units = map(
            int, (requests, ack, paid, seller_steps, buyer_steps, reported, cells, units))
        assert name in EXPECTED and name not in rows, name
        count, final_ack, total_paid, recurring = EXPECTED[name]
        assert (requests, ack, paid) == (count, final_ack, total_paid)
        settlements, results = ast.literal_eval(settlements), ast.literal_eval(results)
        assert results == RESULTS[:requests]
        assert len(settlements) == requests + 1
        assert settlements[0][0] == 1
        assert settlements[0][2] == (0 if name == "first_free" else 50_000)
        assert settlements[-1][0] == ack and settlements[-1][2] == paid
        assert cells <= 1024 and units <= 5120
        # At each native ACK, paid seller instructions can be reconstructed
        # exactly from its private balance, gross receipts, and single wake.
        prior_steps = 0
        prior_paid = 0
        prior_credit = SELLER_INITIAL - WAKE
        ledger = []
        for i, (ordinal, balance, cumulative_paid) in enumerate(settlements):
            assert ordinal == (-1 if name == "second_rejected" and i == 2 else i + 1)
            expected_payment = (0 if name == "first_free" else 50_000) if i == 0 else (0 if ordinal == -1 else recurring)
            receipt = cumulative_paid - prior_paid
            assert receipt == expected_payment
            spent = SELLER_INITIAL + cumulative_paid - WAKE - balance
            cost = spent - prior_steps
            assert cost > 0 and balance >= 0
            assert balance - prior_credit == receipt - cost
            ledger.append({"ack": ordinal, "receipt": receipt, "seller_attempts": cost,
                           "seller_net_excluding_wake": receipt-cost, "seller_balance": balance})
            prior_steps, prior_paid, prior_credit = spent, cumulative_paid, balance
        closing_cost = seller_steps-prior_steps
        assert closing_cost >= 0
        terminal = SELLER_INITIAL+paid-seller_steps-WAKE
        assert terminal == settlements[-1][1]-closing_cost
        assert terminal-settlements[0][1] == reported
        assert terminal >= 0 and buyer_steps+paid <= BUYER_INITIAL+WAKE
        world_spent = seller_steps+buyer_steps
        inventory = SELLER_INITIAL+BUYER_INITIAL-world_spent
        assert inventory >= terminal
        rows[name] = {"requests": requests, "gross_receipts": paid, "ledger": ledger,
                      "closing_seller_attempts": closing_cost, "seller_final_balance": terminal,
                      "seller_whole_episode_net": terminal-SELLER_INITIAL,
                      "seller_post_first_ack_net": reported, "buyer_attempts": buyer_steps,
                      "buyer_net_resource_cost": paid+buyer_steps-WAKE,
                      "world_attempts": world_spent, "world_inventory": inventory,
                      "peak_cells": cells, "peak_units": units}
    assert set(rows) == set(EXPECTED), list(rows)
    a, b = rows["recurring_paid"], rows["recurring_free"]
    assert a["seller_post_first_ack_net"] > 0 > b["seller_post_first_ack_net"]
    # Same native episode except recurring price: compare actual costs rather
    # than silently assuming the two schedules are identical.
    paid_cost = [x["seller_attempts"] for x in a["ledger"]]
    free_cost = [x["seller_attempts"] for x in b["ledger"]]
    assert paid_cost == free_cost
    assert a["buyer_attempts"] == b["buyer_attempts"]
    assert a["closing_seller_attempts"] == b["closing_seller_attempts"]
    assert a["seller_post_first_ack_net"]-b["seller_post_first_ack_net"] == 4_000
    assert all(row["seller_whole_episode_net"] < 0 for row in rows.values())
    first_deficit = -a["ledger"][0]["seller_net_excluding_wake"] + WAKE
    margins = [x["seller_net_excluding_wake"] for x in a["ledger"][1:]]
    # Conditional accounting scenarios, not predicted lifetime: future
    # demand, funding and identical per-round costs are unverified.
    max_margin = max(margins)
    min_margin = min(margins)
    assert min_margin > 0
    ceildiv = lambda x,y: (x+y-1)//y
    return {"status": "FINITE_MARGINAL_SURPLUS_NOT_SELF_SUFFICIENCY",
            "arms": rows, "matched_costs": True,
            "initial_deficit_after_first_payment": first_deficit,
            "observed_recurring_margin_range": [min_margin,max_margin],
            "hypothetical_sales_to_recover_initial_deficit_excluding_future_overheads":
                [ceildiv(first_deficit,max_margin),ceildiv(first_deficit,min_margin)],
            "limitations": "Four follow-up sales; fixed prices and reserve; no evidence for future demand, recurring buyer funding, or sustained identical costs."}

if __name__ == "__main__":
    assert len(sys.argv) == 2
    print(json.dumps(audit(Path(sys.argv[1]).read_text()), indent=2))
