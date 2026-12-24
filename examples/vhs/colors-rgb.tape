# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/colors-rgb.tape`

# note that this script sometimes results in the gif having screen tearing
# issues. I'm not sure why, but it's not a problem with the library.
# WebP because the gradient needs more colors than a GIF can hold.
Output "target/colors-rgb.webp"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 41

# unsure if these help the screen tearing issue, but they don't hurt
Set Framerate 60
Set CursorBlink false

Hide
Type "cargo run -p colors-rgb"
Enter
Wait+Screen "Press q to quit"
Sleep 500ms
# Screenshot "target/colors-rgb.png"
Show
Sleep 10s
