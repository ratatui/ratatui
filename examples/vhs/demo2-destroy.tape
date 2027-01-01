# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/demo2-destroy.tape`
Output "target/demo2-destroy.webp"
Set Theme "Aardvark Blue"
# The demo draws in a fixed 81x18 viewport. A smaller terminal corrupts it.
# WebP because the gradients need more colors than a GIF can hold.
Set Columns 81
Set Rows 18
Hide
Type "cargo run -p demo2"
Enter
Wait+Screen "Traceroute"
Sleep 500ms
Show
Type "d"
Sleep 20s
