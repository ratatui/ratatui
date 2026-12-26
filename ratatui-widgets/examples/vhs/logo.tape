# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/logo.tape`
Output "target/logo.gif"
Set Theme "Aardvark Blue"
Set Columns 28
Set Rows 3
Hide
Type "cargo run -p ratatui-widgets --example logo"
Enter
Wait+Screen "Powered by"
Sleep 500ms
Show
Sleep 2s
Hide
Escape
