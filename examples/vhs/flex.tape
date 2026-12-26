# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/flex.tape`
Output "target/flex.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 49
Hide
Type "cargo run -p flex"
Enter
Wait+Screen "Flex Layouts"
Sleep 500ms
Show
Sleep 2s
Right @5s 7
Sleep 2s
Left 7
Sleep 2s
Down @200ms 50
