# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/table.tape`
Output "target/table.gif"
Set Theme "Aardvark Blue"
Set Columns 89
Set Rows 24
Hide
Type "cargo run -p ratatui-widgets --example table"
Enter
Wait+Screen "Table Widget"
Sleep 500ms
Show
Sleep 2s
Set TypingSpeed 1s
Down 3
Sleep 1s
Right 3
Sleep 2s
