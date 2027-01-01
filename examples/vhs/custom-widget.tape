# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/custom-widget.tape`
Output "target/custom-widget.gif"
Set Theme "Aardvark Blue"
Set Columns 43
Set Rows 5
Hide
Type "cargo run -p custom-widget"
Enter
Wait+Screen "Custom Widget Example"
Sleep 500ms
Show
Sleep 1s
Set TypingSpeed 0.7s
Right
Right
Space
Space
Left
Space
Left
Space
