# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/advanced-widget-impl.tape`
Output "target/advanced-widget-impl.gif"
Set Theme "Aardvark Blue"
Set Columns 43
Set Rows 5
Hide
Type "cargo run -p advanced-widget-impl"
Enter
Wait+Screen "Green square"
Sleep 500ms
Show
Sleep 5s
