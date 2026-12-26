# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./ratatui-widgets/examples/vhs/block.tape`
Output "target/block.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 41
Hide
Type "cargo run -p ratatui-widgets --example block"
Enter
Wait+Screen "Block Widget"
Sleep 500ms
Show
Sleep 2s
