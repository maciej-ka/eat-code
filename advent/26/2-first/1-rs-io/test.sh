#!/bin/zsh

cargo build --quiet || exit 1

test() {
    ./target/debug/solution <<< "$2" | diff -u <(echo "$3") - | tail -n +4
    if (( pipestatus[2] )); then
        echo "test $1 ... FAILED"
        echo
    else
        echo "test $1 ... ok"
    fi
}

test 1 "roygbv" 11
test 2 "vbgyor" 30
test 3 "vvvvvv" 35

run() {
    cat input.txt | target/debug/solution
}

run
