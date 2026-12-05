# C39 native experiment layout

The stable Cargo integration target is `cl1b_c39_r22c_native_multislot_memory`. Its root includes the stage files, preserving existing test names and shared private helpers. New studies should be added as their own files and included in the root. Keep the frozen 2,181-node actor graph in the PC-range files; never renumber instructions during a structural refactor. `r24e_shared_runner.rs` contains the shared R24e–R24j experiment harness. Treat archived experiment results as evidence, not as source to rewrite. The dedicated workflow watches this directory.
