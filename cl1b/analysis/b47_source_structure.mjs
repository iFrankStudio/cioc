// B47 independent source-structure audit. Does NOT execute Rust or assert native outcomes.
// Freeze predicted direction before native CI; fail if experiment/control wiring changes.
import fs from 'node:fs';
const s=fs.readFileSync(new URL('../../cl0/crates/world/tests/cl1b_b47_retention_phase.rs',import.meta.url),'utf8');
const checks={
 six_arms:/enum\s+Arm\s*\{\s*Feedback\s*,\s*Blind\s*,\s*Disabled\s*,\s*Phase\s*,\s*Compact\s*,\s*Oracle\s*,?\s*\}/.test(s),
 blind_ablates_feedback:/Arm::Blind\s*=>\s*b42::founder\(\s*b42::Arm::IgnoreFeedback\s*\)/.test(s),
 disabled_charges_patch:/with_native_patchnext_disabled\(\)/.test(s),
 phase_adds_paid_instruction:/c\.push\(\s*Op::Const\s*\{\s*dst:\s*3,\s*value:\s*0,\s*next:\s*0\s*,?\s*\}\s*\)/.test(s),
 immutable_baseline:/Arm::Compact\s*\|\s*Arm::Oracle\s*=>\s*b42::founder\(\s*b42::Arm::StaticCorrect\s*\)/.test(s),
 actual_write_score:/EventKind::CellWritten\s*\{\s*key:\s*11,\s*value\s*,?\s*\}/.test(s),
 three_regimes:/const\s+SEQUENCES:\s*\[\[i64;\s*3\];\s*8\]/.test(s),
 finite_budget:/Process::new\(\s*1,\s*founder\(arm\),\s*144\s*\)/.test(s),
 event_origin:/assert_eq!\(\s*e\.origin,\s*Origin::Internal\(1\)\s*\)/.test(s)
};
console.log(JSON.stringify({study:'B47',kind:'independent source-structure audit, NOT independent dynamic CIL interpreter',checks,forecast:{H47:'FAIL likely',phase:'some timing differences',compact:'higher correct writes per charged instruction'}},null,2));
if(Object.values(checks).some(x=>!x))process.exitCode=1;
