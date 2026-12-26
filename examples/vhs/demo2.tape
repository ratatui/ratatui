# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/demo2.tape`
Output "target/demo2.webp"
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
# About screen
Screenshot "target/demo2-about.png"
Sleep 3.5s
Down # Red eye
Sleep 0.4s
Down # black eye
Sleep 1s
Tab
# Recipe
Screenshot "target/demo2-recipe.png"
Sleep 1s
Set TypingSpeed 500ms
Down 7
Sleep 1s
Tab
# Email
Screenshot "target/demo2-email.png"
Sleep 2s
Down 4
Sleep 2s
Tab
# Trace route
Screenshot "target/demo2-trace.png"
Sleep 1s
Set TypingSpeed 200ms
Down 10
Sleep 2s
Tab
# Weather
Screenshot "target/demo2-weather.png"
Set TypingSpeed 100ms
Down 40
Sleep 2s
