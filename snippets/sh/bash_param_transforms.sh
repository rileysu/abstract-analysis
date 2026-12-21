#!/bin/bash
echo "${x,,}" "${x^^}" "${x@Q}" "${x@U}" "${x/a/b}" "${x//a/b}" "${!prefix@}" "${x:1:-1}"
