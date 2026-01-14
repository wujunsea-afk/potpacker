#!/bin/bash
# PotPacker 快速打包脚本

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# 默认配置
SOURCE_DIR="${1:-}"
OUTPUT_FILE="${2:-}"
VERBOSE="${3:-}"

# 显示帮助
show_help() {
    echo "=========================================="
    echo "  PotPacker 快速打包脚本"
    echo "=========================================="
    echo ""
    echo "用法: $0 <owner目录> [输出文件] [-v]"
    echo ""
    echo "参数:"
    echo "  owner目录    要打包的 owner 目录路径（必填）"
    echo "  输出文件     输出的 .ppk 文件（可选，缺省自动生成）"
    echo "  -v           启用详细日志"
    echo ""
    echo "示例:"
    echo "  $0 /path/to/myowner"
    echo "  $0 /path/to/myowner output.ppk"
    echo "  $0 /path/to/myowner output.ppk -v"
    echo "  $0 /path/to/myowner -v"
}

# 检查参数
if [ -z "$SOURCE_DIR" ]; then
    show_help
    exit 1
fi

# 检查二进制文件
if [ -f "target/release/potpacker" ]; then
    BINARY="target/release/potpacker"
elif [ -f "target/debug/potpacker" ]; then
    BINARY="target/debug/potpacker"
else
    echo "[INFO] 未找到二进制文件，开始编译..."
    ./build.sh release
    BINARY="target/release/potpacker"
fi

echo "=========================================="
echo "  PotPacker 快速打包"
echo "=========================================="
echo ""
echo "源目录: $SOURCE_DIR"

# 构建参数
ARGS="-p $SOURCE_DIR"

# 检查第二个参数是否为 -v
if [ "$OUTPUT_FILE" = "-v" ] || [ "$OUTPUT_FILE" = "--verbose" ]; then
    ARGS="$ARGS -v"
    echo "输出文件: (自动生成)"
elif [ -n "$OUTPUT_FILE" ]; then
    ARGS="$ARGS -o $OUTPUT_FILE"
    echo "输出文件: $OUTPUT_FILE"
    if [ "$VERBOSE" = "-v" ] || [ "$VERBOSE" = "--verbose" ]; then
        ARGS="$ARGS -v"
    fi
else
    echo "输出文件: (自动生成)"
fi

echo ""

# 执行打包
exec "$BINARY" $ARGS
