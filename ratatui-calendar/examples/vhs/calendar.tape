# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-calendar/examples/vhs/calendar.tape`
Output "target/calendar.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 14
Hide
Type "cargo run -p ratatui-calendar --example calendar"
Enter
Wait+Screen "Calendar Widget"
Sleep 500ms
Show
Sleep 5s
