# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/minimal.tape`
Output "target/minimal.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 3
Hide
Type "cargo run -p minimal"
Enter
Wait+Screen "Hello World!"
Sleep 500ms
Show
Sleep 5s
