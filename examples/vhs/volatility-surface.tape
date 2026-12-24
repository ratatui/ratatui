# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/volatility-surface.tape`
Output "target/volatility-surface.gif"
Set Theme "Aardvark Blue"
Set Columns 78
Set Rows 23
Set Framerate 18
Hide
Type "cargo run -p volatility-surface"
Enter
Wait+Screen "Status: Live"
Sleep 500ms
Show
# Show initial 3D surface
Sleep 1.5s
Screenshot "target/volatility-surface-1.png"
# Rotate around
Sleep 0.5s
Right@400ms 3
Sleep 0.5s
Up@400ms 2
Sleep 0.5s
Screenshot "target/volatility-surface-2.png"
# Zoom
Sleep 0.5s
Type "z"
Sleep 0.3s
Type "z"
Sleep 0.5s
# Pause
Type " "
Sleep 0.8s
Screenshot "target/volatility-surface-3.png"
# Resume
Type " "
Sleep 1s
Hide
Type "q"
