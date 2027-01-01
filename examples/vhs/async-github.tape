# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/async-github.tape`
Output "target/async-github.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p async-github"
Enter
Wait+Screen "github.com/ratatui"
Sleep 500ms
Show
Sleep 1s
Set TypingSpeed 0.5s
Down 3
Up
Sleep 1s
