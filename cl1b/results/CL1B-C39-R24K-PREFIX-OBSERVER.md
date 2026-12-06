# R24k prefix observation — verified result

Source 7a5899346d759539cd1752399b49993a085c15c9; [native replay 47654328327](https://github.com/iFrankStudio/cioc/actions/runs/47654328327), job 146097187873. Focused regression 47654328298 also passed. All 28 frozen aggregate metrics and 20 attempted request rows reconciled. Observer records are archived in the adjacent JSON file; no new policy or actor changes.

| Request | Opening + received advance | Seller instructions through status (or censoring) | Pre-payment seller balance | Candidate markers |
|---|---:|---:|---:|---:|
| Easy-first initial cold task | 6,000,000 | 1,851,402 | 4,148,250 | 3739 |
| Easy-first cold hard task, epoch 8 | 12,106,895 | 10,176,973 | 1,929,676 | 3739 |
| Hard-first, zero advance | 6,000,000 | 6,000,000 | none | 2850 |
| Hard-first, 2M advance | 8,000,000 | 8,000,000 | none | 3403 |
| Hard-first, 5M advance | 11,000,000 | 10,176,479 | 823,275 | 3739 |
| Following cold easy task | 1,823,255 | 1,823,255 | none | 3668 |

The easy-first cold task required 1,851,750 seller credits through payment (including the wake transfer); its cost is 28,495 above the failed second task's opening balance. This is a reference-path comparison only: order/history may alter execution. The two completed cold hard requests already differ by 494 seller instructions before status. All three exhaustion cases lack a terminal publication, wake, and payment. Last executed PCs 1018 (Read), 1052 (Branch), and 617 (Const), respectively, followed by next PCs 1019, 1063 and 618. Failed second easy request reached 3668 of the 3739 candidate markers in the easy-first reference, not proof of an identical remaining search or completed candidates. The completed warm hit requests require substantially fewer steps; cache-hit admission and cold exploration should not share an undifferentiated cost estimate.

## Next diagnostic and pilot boundary

The existing native guard at PC2193 can route to PC1906/1907/1908 to publish refusal status 4, then wake the buyer and drain acknowledgment. A candidate-boundary reserve is not by itself an all-path floor: an interval between guards, initial recognition, or the suffix after the last guard can exhaust the actor. Measure the first gate offset, maximum observed inter-gate interval, and final tail on the same four frozen lives before selecting a refusal safety budget. These are empirical path bounds, not proofs over future inputs. No-gate hit paths must be accounted separately. The extended observer must retain all previous metric and accounting checks. Then preregister a matched-budget native admission pilot that explicitly distinguishes authored safety exit from learned estimates, with frozen/no-update and retention-ablated controls; count service separately from refusal and exhaustion. No task labels, expected future revenue, or host intervention as actor inputs.

CL-0 kernel post-promotion run 47647271275 was in_progress at inspection, conclusion pending. Prior historical negative dispositions retained; no new native policy experiment until remaining acceptance issue resolved. B3/B4 NOT MET.
