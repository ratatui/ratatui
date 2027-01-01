# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/panic.tape`
Output "target/panic.gif"
Set Theme "Aardvark Blue"
Set Columns 80
Set Rows 18
Type "cargo run -p panic"
Enter
Wait+Screen "to cause a panic"
Sleep 2s
Type p
Sleep 2s
Type reset
Enter
Type "cargo run -p panic"
Enter
Wait+Screen "to cause a panic"
Sleep 2s
Type e
Sleep 2s
Type p
Sleep 5s
