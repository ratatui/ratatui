# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/paragraph.tape`
Output "target/paragraph.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p ratatui-widgets --example paragraph"
Enter
Wait+Screen "Paragraph Widget"
Sleep 500ms
Show
Sleep 5s
