# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/line-gauge.tape`
Output "target/line-gauge.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 8
Hide
Type "cargo run -p ratatui-widgets --example line-gauge"
Enter
Wait+Screen "LineGauge Example"
Sleep 500ms
Show
Sleep 5s
