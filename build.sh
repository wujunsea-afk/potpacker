#!/bin/bash
# PotPacker 编译脚本

set -e

# 尝试加载 cargo 环境
if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# 默认为 release 模式
MODE="${1:-release}"

echo "=========================================="
echo "  PotPacker 编译脚本"
echo "=========================================="

case "$MODE" in
    debug)
        echo "[INFO] 编译 Debug 版本..."
        cargo build
        BINARY="target/debug/potpacker"
        ;;
    release)
        echo "[INFO] 编译 Release 版本..."
        cargo build --release
        BINARY="target/release/potpacker"
        ;;
    static)
        echo "[INFO] 检查 MUSL target..."
        if command -v rustup >/dev/null 2>&1; then
            rustup target add x86_64-unknown-linux-musl
        else
            echo "[WARN] rustup 未找到，假设 musl target 已安装"
        fi
        
        echo "[INFO] 编译 Static (MUSL) 版本..."
        cargo build --release --target x86_64-unknown-linux-musl
        BINARY="target/x86_64-unknown-linux-musl/release/potpacker"
        ;;
    clean)
        echo "[INFO] 清理编译产物..."
        cargo clean
        echo "[OK] 清理完成"
        exit 0
        ;;
    *)
        echo "用法: $0 [debug|release|static|clean]"
        echo ""
        echo "  debug   - 编译 Debug 版本（带调试信息）"
        echo "  release - 编译 Release 版本（优化，默认）"
        echo "  static  - 编译 Static MUSL 版本（适用于所有 Linux）"
        echo "  clean   - 清理编译产物"
        exit 1
        ;;
esac

if [ -f "$BINARY" ]; then
    SIZE=$(ls -lh "$BINARY" | awk '{print $5}')
    echo ""
    echo "[OK] 编译成功！"
    echo "     二进制文件: $BINARY"
    echo "     文件大小: $SIZE"
    echo ""
    echo "运行示例:"
    echo "  $BINARY -p /path/to/scan -o output.ppk"
    echo "  $BINARY -p /path/to/scan -o output.ppk -v"
else
    echo "[ERROR] 编译失败，未找到二进制文件"
    exit 1
fi
