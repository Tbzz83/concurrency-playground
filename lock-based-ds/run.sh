#!/bin/bash

proj_name="$1"

usage() {

    echo "Eg.  ./run.sh <project_name>"

}

if [[ -z "$proj_name" ]]; then
    echo "error: please provide project name"
    usage
    exit 1
fi

cmake -S . -B build
cmake --build build && ./build/$1
#ccmake --build build
