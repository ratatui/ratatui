# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/canvas.tape`
Output "target/canvas.gif"
Set Theme "Aardvark Blue"
Set FontSize 12
Set Columns 131
Set Rows 47
Hide
Type "cargo run -p ratatui-widgets --example canvas"
Enter
Wait+Screen "Canvas Widget"
Sleep 500ms
Show
Sleep 5s
