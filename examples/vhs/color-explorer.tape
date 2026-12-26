# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/color-explorer.tape`
Output "target/color-explorer.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 49
Hide
Type "cargo run -p color-explorer"
Enter
Wait+Screen "Indexed colors"
Sleep 500ms
Show
Sleep 1s
