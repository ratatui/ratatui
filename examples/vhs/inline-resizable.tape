# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/inline.tape`
Output "target/inline-resizable.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Type "cargo run -p inline-resizable"
Enter
Set TypingSpeed 250ms
Wait+Screen "Resizable Viewport"
Sleep 1s Type "iiiii"
Sleep 1s Type "+++++"
Sleep 1s Type "iiiii"
Sleep 1s Type "+++++"
Sleep 1s Type "iiiii"
Sleep 1s Type "-----"
Sleep 1s Type "iiiii"
Sleep 1s Type "+++++"
Sleep 1s Type "iiiii"
Sleep 1s Type "---------------"
Sleep 1s Type "iiiii"
Sleep 1s Type "+++++"
Sleep 2s
