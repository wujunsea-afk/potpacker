#!/bin/bash
# PotPacker 运行脚本

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# 优先使用 release 版本
if [ -f "target/release/potpacker" ]; then
    BINARY="target/release/potpacker"
elif [ -f "target/debug/potpacker" ]; then
    BINARY="target/debug/potpacker"
else
    echo "[ERROR] 未找到编译后的二进制文件"
    echo "        请先运行: ./build.sh"
    exit 1
fi

# 显示帮助信息
show_help() {
    echo "=========================================="
    echo "  PotPacker 运行脚本"
    echo "=========================================="
    echo ""
    echo "用法: $0 [选项]"
    echo ""
    echo "选项:"
    echo "  -p, --path <路径>     要扫描的目录路径（必填）"
    echo "  -o, --output <文件>   输出的 .ppk 文件路径（必填）"
    echo "  -v, --verbose         启用详细日志输出"
    echo "  -h, --help            显示此帮助信息"
    echo ""
    echo "示例:"
    echo "  $0 -p ./components -o release.ppk"
    echo "  $0 -p ./components -o release.ppk -v"
    echo ""
    echo "当前使用: $BINARY"
}

# 无参数时显示帮助
if [ $# -eq 0 ]; then
    show_help
    exit 0
fi

# 检查是否请求帮助
for arg in "$@"; do
    if [ "$arg" = "-h" ] || [ "$arg" = "--help" ]; then
        show_help
        exit 0
    fi
done

# 运行程序
echo "[INFO] 使用: $BINARY"
echo ""
exec "$BINARY" "$@"
