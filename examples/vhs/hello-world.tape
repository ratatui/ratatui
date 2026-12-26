# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/hello-world.tape`
Output "target/hello-world.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 3
Hide
Type "cargo run -p hello-world"
Enter
Wait+Screen "Hello World!"
Sleep 500ms
Show
Sleep 5s
