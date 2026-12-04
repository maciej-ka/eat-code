#!/bin/zsh

cargo build --quiet || exit 1

run() {
    cat input.txt | target/debug/solution
}

test() {
    ./target/debug/solution <<< "$2" | diff -u <(echo "$3") - | tail -n +4
    if (( pipestatus[2] )); then
        echo "test $1 ... FAILED"
        echo
    else
        echo "test $1 ... ok"
    fi
}

test 1 "rgbrgbrgbr" 3
test 2 "?rv" 2
test 3 "o??v???y" 5
test 4 "??bg?v??" 4
test 5 "??b?????" 1
test 6 "???" 1

test 7 "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???" 16

test 7 "r" 1

run
