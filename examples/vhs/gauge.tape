# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/gauge.tape`
Output "target/gauge.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 28
Hide
Type "cargo run -p gauge"
Enter
Wait+Screen "Press ENTER to start"
Sleep 500ms
Show
Sleep 2s
Enter 1
Sleep 15s
