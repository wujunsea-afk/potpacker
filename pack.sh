#!/bin/bash
# PotPacker 快速打包脚本

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

# 默认配置
SOURCE_DIR="${1:-}"
KEY_FILE="${2:-potpacker.key}"
OUTPUT_FILE="${3:-}"

# 显示帮助
show_help() {
    echo "=========================================="
    echo "  PotPacker 快速打包脚本"
    echo "=========================================="
    echo ""
    echo "用法: $0 <owner目录> [私钥文件] [输出文件]"
    echo ""
    echo "参数:"
    echo "  owner目录    要打包的 owner 目录路径（必填）"
    echo "  私钥文件     签名用的私钥文件（缺省: potpacker.key）"
    echo "  输出文件     输出的 .ppk 文件（缺省: 自动生成）"
    echo ""
    echo "示例:"
    echo "  $0 /path/to/myowner"
    echo "  $0 /path/to/myowner mykey.key"
    echo "  $0 /path/to/myowner mykey.key output.ppk"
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

# 检查私钥文件
if [ ! -f "$KEY_FILE" ]; then
    echo "[ERROR] 私钥文件不存在: $KEY_FILE"
    echo ""
    echo "请先生成密钥对:"
    echo "  $BINARY keygen -o potpacker"
    exit 1
fi

echo "=========================================="
echo "  PotPacker 快速打包"
echo "=========================================="
echo ""
echo "源目录: $SOURCE_DIR"
echo "私钥: $KEY_FILE"

# 构建参数
ARGS="-p $SOURCE_DIR -k $KEY_FILE"

if [ -n "$OUTPUT_FILE" ]; then
    ARGS="$ARGS -o $OUTPUT_FILE"
    echo "输出文件: $OUTPUT_FILE"
else
    echo "输出文件: (自动生成)"
fi

echo ""

# 执行打包
exec "$BINARY" $ARGS
