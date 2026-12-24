# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/gauge.tape`
Output "target/gauge.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 8
Hide
Type "cargo run -p ratatui-widgets --example gauge"
Enter
Wait+Screen "Gauge Widget"
Sleep 500ms
Show
Sleep 5s
