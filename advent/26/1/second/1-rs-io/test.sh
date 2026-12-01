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

test 1 "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76" 193050
