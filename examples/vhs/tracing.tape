# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/tracing.tape`
Output "target/tracing.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 26
Type "RUST_LOG=trace cargo run -p tracing@0.0.0"
Enter
Wait+Screen "Tracing example."
Sleep 1s
Type@100ms "jjjjq"
Sleep 1s
Type "cat tracing.log" Enter
Sleep 10s
