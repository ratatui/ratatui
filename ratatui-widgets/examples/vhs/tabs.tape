# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/tabs.tape`
Output "target/tabs.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 9
Hide
Type "cargo run -p ratatui-widgets --example tabs"
Enter
Wait+Screen "Tabs Widget"
Sleep 500ms
Show
Sleep 1s
Right@2.5s 3
Left@2.5s 3
Sleep 2s
