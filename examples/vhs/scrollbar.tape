# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/scrollbar.tape`
Output "target/scrollbar.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 41
Hide
Type "cargo run -p scrollbar"
Enter
Wait+Screen "Vertical scrollbar with arrows"
Sleep 500ms
Show
Sleep 5s
