# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/demo.tape`
Output "target/demo.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 41
Set PlaybackSpeed 0.5
Hide
Type "cargo run -p demo"
Enter
Wait+Screen "Crossterm Demo"
Sleep 500ms
Show
Sleep 1s
Down@1s 12
Right
Sleep 4s
Right
Sleep 4s
