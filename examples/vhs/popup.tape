# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/popup.tape`
Output "target/popup.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p popup"
Enter
Wait+Screen "to toggle popup"
Sleep 500ms
Show
Sleep 2s
Type p
Sleep 2s
Type p
Sleep 5s
