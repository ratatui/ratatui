# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/barchart-grouped.tape`
Output "target/barchart-grouped.gif"
Set Theme "Aardvark Blue"
Set Columns 87
Set Rows 33
Hide
Type "cargo run -p ratatui-widgets --example barchart-grouped"
Enter
Wait+Screen "BarChart Widget"
Sleep 500ms
Show
Sleep 1s
