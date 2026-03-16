#!/bin/bash
# Hook: Run ESLint on saved files
FILE="$1"
if [[ "$FILE" == *.js || "$FILE" == *.ts ]]; then
  npx eslint --fix "$FILE"
fi
