#!/usr/bin/env bash
set -euo pipefail
cd "$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
node_bin="${NANFENG_NODE:-$(command -v node || true)}"
test -n "$node_bin" && test -x "$node_bin" || { echo '需要 Node.js >=24.15 且 <25；可用 NANFENG_NODE 指定现有运行时。'; exit 1; }
export PATH="$(dirname -- "$node_bin"):$PATH"
"$node_bin" -e 'const [major,minor]=process.versions.node.split(".").map(Number);if(major!==24||minor<15){console.error("身份服务要求 Node.js >=24.15 且 <25；请用 NANFENG_NODE 指定兼容运行时。当前："+process.versions.node);process.exit(1)}'
case "${1:-web}" in
  setup)
    manager="$("$node_bin" -p 'require("./package.json").packageManager')"
    command -v npm >/dev/null || { echo '需要 npm 来运行项目锁定的 pnpm；不会修改全局 pnpm。'; exit 1; }
    exec npm exec --yes --package="$manager" -- pnpm install --frozen-lockfile
    ;;
  web)
    test -f apps/desktop-mobile/node_modules/vite/bin/vite.js || { echo '请先运行 bash scripts/mac-dev.sh setup'; exit 1; }
    cd apps/desktop-mobile
    exec "$node_bin" --max-old-space-size=2048 node_modules/vite/bin/vite.js --host 127.0.0.1 --port 1420 --strictPort
    ;;
  check)
    cd apps/desktop-mobile
    exec "$node_bin" --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit
    ;;
  build)
    cd apps/desktop-mobile
    "$node_bin" --max-old-space-size=2048 node_modules/typescript/bin/tsc --noEmit
    exec "$node_bin" --max-old-space-size=2048 node_modules/vite/bin/vite.js build
    ;;
  *) echo '用法: bash scripts/mac-dev.sh [setup|web|check|build]'; exit 2 ;;
esac
