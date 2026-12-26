# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-calendar/examples/vhs/calendar-explorer.tape`
Output "target/calendar-explorer.gif"
Set Theme "Aardvark Blue"
Set Columns 100
Set Rows 26
Hide
Type "cargo run -p ratatui-calendar --example calendar-explorer"
Enter
Wait+Screen "Calendar Example"
Sleep 500ms
Show
Set TypingSpeed 1s
Type "s"
Type "s"
Type "s"
Type 'n'
Type 'p'
Down 5
Right 5
