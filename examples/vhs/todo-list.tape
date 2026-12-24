# This is a Betamax tape. See https://github.com/joshka/betamax for more info.
# To run this script, install betamax and run `betamax run ./examples/vhs/todo-list.tape`
Output "target/todo-list.gif"
Set Theme "Aardvark Blue"
Set Columns 75
Set Rows 18
Hide
Type "cargo run -p todo-list"
Enter
Wait+Screen "TODO List"
Sleep 500ms
Show
Sleep 2s
Down@1.5s 3
Right@1.5s 1
Sleep 1.5s
Down@1.5s 3
Sleep 1.5s
Up@1s 1
Sleep 1s
Right@1.5s 1
Sleep 1.5s
Up@1s 4
Left@1s 1
Sleep 2s
