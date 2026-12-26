# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/sparkline.tape`
Output "target/sparkline.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p ratatui-widgets --example sparkline"
Enter
Wait+Screen "Sparkline Widget"
Sleep 500ms
Show
Sleep 5s
