# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/inline.tape`
Output "target/inline.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Type "cargo run -p inline"
Enter
Sleep 20s
