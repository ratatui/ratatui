# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/hyperlink.tape`
Output "target/hyperlink.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 3
Hide
Type "cargo run -p hyperlink"
Enter
Wait+Screen /Ex/
Sleep 500ms
Show
Sleep 1s
Hide
Type "q"

