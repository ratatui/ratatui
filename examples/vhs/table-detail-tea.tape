# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/table-detail-tea.tape`
Output "target/table-detail-tea.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 24
Hide
Type "cargo run -p table-detail-tea"
Enter
Wait+Screen "Teas"
Sleep 500ms
Show
Sleep 2s
Set TypingSpeed 1s
Down 3
Up 1
Sleep 1s
Down 3
Sleep 1s
Up 1
Sleep 1s
Type "r"
Sleep 3s
