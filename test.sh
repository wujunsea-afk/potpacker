#!/bin/bash
# PotPacker 测试脚本
# 运行单元测试和端到端功能测试

set -e

# 尝试加载 cargo 环境
if [ -f "$HOME/.cargo/env" ]; then
    source "$HOME/.cargo/env"
fi

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# 打印信息
info() {
    echo -e "${GREEN}[INFO] $1${NC}"
}

error() {
    echo -e "${RED}[ERROR] $1${NC}"
}

# 1. 运行单元测试
info "Running unit tests..."
cargo test
if [ $? -ne 0 ]; then
    error "Unit tests failed!"
    exit 1
fi
info "Unit tests passed."
echo ""

# 2. 端到端功能测试
info "Starting E2E tests..."

# 准备测试目录
TEST_DIR="e2e_test_data"
rm -rf "$TEST_DIR"
mkdir -p "$TEST_DIR"
cd "$TEST_DIR"

# 创建测试数据: my_owner/my_pot
info "Creating test data..."
mkdir -p my_owner/my_pot
cat > my_owner/my_pot/pot.yml <<EOF
title: "Test Pot"
version: "1.0.0"
owner: "my_owner"
potname: "my_pot"
EOF
echo "Hello World" > my_owner/my_pot/hello.txt

mkdir -p my_owner/skip_pot
echo "No pot.yml here" > my_owner/skip_pot/readme.md

# 2.1 生成密钥
info "E2E: Generating keys..."
../target/release/potpacker keygen -o test_key
if [ ! -f "test_key.key" ] || [ ! -f "test_key.pub" ]; then
    error "Key generation failed!"
    exit 1
fi

# 2.2 打包 (单包模式)
info "E2E: Packing (Single Mode)..."
../target/release/potpacker -p my_owner -k test_key.key -o single_output.ppk
if [ ! -f "single_output.ppk" ]; then
    error "Packaging failed!"
    exit 1
fi

# 2.3 验证签名
info "E2E: Verifying signature..."
../target/release/potpacker verify -f single_output.ppk -k test_key.pub
if [ $? -ne 0 ]; then
    error "Verification failed!"
    exit 1
fi

# 2.4 批量打包
info "E2E: Batch Packing..."
cat > batch.yaml <<EOF
key: "test_key.key"
output_dir: "dist"
packages:
  - path: "my_owner"
    output: "batch_output.ppk"
EOF

../target/release/potpacker -c batch.yaml
if [ ! -f "dist/batch_output.ppk" ]; then
    error "Batch packaging failed!"
    exit 1
fi

# 验证批量打包的文件
../target/release/potpacker verify -f dist/batch_output.ppk -k test_key.pub
if [ $? -ne 0 ]; then
    error "Batch output verification failed!"
    exit 1
fi

# 2.5 测试默认密钥
info "E2E: Testing Default Key..."

# 使用默认密钥打包
../target/release/potpacker -p my_owner -o default_key.ppk
if [ ! -f "default_key.ppk" ]; then
    error "Default key packaging failed!"
    exit 1
fi

# 使用默认密钥验签
../target/release/potpacker verify -f default_key.ppk
if [ $? -ne 0 ]; then
    error "Default key verification failed!"
    exit 1
fi

# 2.6 测试文件篡改 (追加数据)
info "E2E: Testing corrupted file (extra data)..."
cp default_key.ppk corrupted.ppk
echo "junk" >> corrupted.ppk
if ../target/release/potpacker verify -f corrupted.ppk; then
    error "Verification SHOULD fail for appended data, but passed!"
    exit 1
else
    info "Verification correctly failed for corrupted file."
fi

# 清理
cd ..
rm -rf "$TEST_DIR"

info "All tests passed successfully!"
