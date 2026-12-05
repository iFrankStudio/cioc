# Shared frozen C38-R25 producer graphs

R25g, R25j and R25k use these exact vector expressions through `include!`. Only byte-identical graph bodies were deduplicated. Their instructions, comments, PC addresses and parameter references are preserved. Do not edit a shared graph to change a new experiment: create a versioned fixture and point only that experiment to it. Historical analysis scripts expand fixture includes via `cl1b/analysis/read_native_fixture_source.mjs`. All three native workflows watch this directory.
