#!/bin/bash

STATUSOLD=`git status --porcelain`

uv run tables/tools/rs_table_gen.py

if [ $? -ne 0 ]
then
   echo "Failed."
   exit -1
fi

STATUSNEW=`git status --porcelain`

if [ "${STATUSOLD}" != "${STATUSNEW}" ];
then
    echo ""
    echo "Uncommited changes due to table generation found. Run `uv run tables/tools/rs_table_gen.py` and commit the generated code."
    echo ""
    echo "Exiting."
    exit 1
fi

exit 0
