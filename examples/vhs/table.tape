# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/table.tape`
Output "target/table.gif"
Set Theme "Aardvark Blue"
Set Columns 89
Set Rows 24
Hide
Type "cargo run -p table"
Enter
Wait+Screen "(Esc) quit"
Sleep 500ms
Show
Sleep 2s
Set TypingSpeed 1s
Down 3
Up 6
Sleep 1s
Down 3
Sleep 1s
Right 1
Sleep 1s
Right 1
Sleep 1s
Right 1
Sleep 1s
Right 1
Sleep 2s
