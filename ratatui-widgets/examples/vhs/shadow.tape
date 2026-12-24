# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/shadow.tape`
Output "target/shadow.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 26
Hide
Type "cargo run -p ratatui-widgets --example shadow"
Enter
Wait+Screen "Shadow Widget"
Sleep 500ms
Show
Sleep 5s
