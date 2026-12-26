# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/constraints.tape`
Output "target/constraints.gif"
Set Theme "Aardvark Blue"
Set FontSize 18
Set Columns 95
Set Rows 27
Hide
Type "cargo run -p constraints"
Enter
Wait+Screen "to change tab"
Sleep 500ms
Show
Sleep 5s
Right @5s 7
