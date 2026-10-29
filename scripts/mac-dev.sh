#!/usr/bin/env bash
set -euo pipefail
cd "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
command -v node >/dev/null || { echo '请先安装 Node.js 24 或更新版本。'; exit 1; }
command -v pnpm >/dev/null || { echo '请安装 package.json 指定的 pnpm 11.19.0。'; exit 1; }
node -e 'if(Number(process.versions.node.split(".")[0])<24){console.error("需要 Node.js 24 或更新版本");process.exit(1)}'
case "${1:-web}" in
  setup) exec pnpm install --frozen-lockfile ;;
  web)
    test -f apps/desktop-mobile/node_modules/vite/bin/vite.js || { echo '请先运行 bash scripts/mac-dev.sh setup'; exit 1; }
    cd apps/desktop-mobile
    exec node --max-old-space-size=2048 node_modules/vite/bin/vite.js --host 127.0.0.1 --port 1420 --strictPort
    ;;
  check)
    cd apps/desktop-mobile
    exec node --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit
    ;;
  *) echo '用法: bash scripts/mac-dev.sh [setup|web|check]'; exit 2 ;;
esac
