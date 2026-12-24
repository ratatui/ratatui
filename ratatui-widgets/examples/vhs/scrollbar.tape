# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/scrollbar.tape`
Output "target/scrollbar.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p ratatui-widgets --example scrollbar"
Enter
Wait+Screen "Scrollbar Widget"
Sleep 500ms
Show
Sleep 2s
Right@1s 4
Sleep 1s
Left@1s 1
Down@1s 3
Sleep 2s
