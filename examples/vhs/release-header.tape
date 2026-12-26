# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/release-header.tape`
# The header draws in a fixed 68x16 viewport. Bare leaves out the window frame.
Set Preset Bare
Set Theme {"background": "#141432"}
Set FontSize 25
Set Columns 68
Set Rows 16
Set Padding 0
Hide
Type "cargo run -p release-header"
Enter
Wait+Screen "Main Courses"
Sleep 500ms
Show
Sleep 1s
Screenshot assets/release-header.png
Sleep 1s
