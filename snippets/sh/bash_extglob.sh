#!/bin/bash
shopt -s extglob
case $f in @(*.c|*.h)) ;; !(x*)) ;; +([0-9])) ;; esac
ls !(*.o)
