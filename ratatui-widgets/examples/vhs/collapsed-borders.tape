# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/collapsed-borders.tape`
Output "target/collapsed-borders.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 26
Hide
Type "cargo run -p ratatui-widgets --example collapsed-borders"
Enter
Wait+Screen "Collapsed Borders"
Sleep 500ms
Show
Sleep 1s
Left Sleep 1s
Right Sleep 1s
Down Sleep 1s
Hide
Type "q"
