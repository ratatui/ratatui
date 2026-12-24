# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/modifiers.tape`
Output "target/modifiers.gif"
Set Theme "Aardvark Blue"
Set FontSize 20
Set Padding 20
Set Columns 77
Set Rows 27
Env NO_COLOR ""
Hide
Type "cargo run -p modifiers"
Enter
Wait+Screen /Foreground colors/
Sleep 500ms
Show
Sleep 2s
Right@2s 4
Sleep 2s
Tab
Sleep 2s
