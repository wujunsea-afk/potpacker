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
mkdir -p components/my_owner/my_pot
cat > components/my_owner/my_pot/pot.yml <<EOF
title: "Test Pot"
version: "1.0.0"
owner: "my_owner"
potname: "my_pot"
EOF
echo "Hello World" > components/my_owner/my_pot/hello.txt

mkdir -p components/my_owner/skip_pot
echo "No pot.yml here" > components/my_owner/skip_pot/readme.md

# 创建一个带隐藏目录的结构
mkdir -p components/my_owner/.hidden
echo "should be ignored" > components/my_owner/.hidden/secret.txt

# 2.1 生成密钥（新格式：单一文件包含公私钥）
info "E2E: Generating keys..."
../target/release/potpacker keygen -o test_key
if [ ! -f "test_key.key" ]; then
    error "Key generation failed!"
    exit 1
fi
# 验证密钥文件包含公钥和私钥
if ! grep -q "PRIVATE KEY" test_key.key || ! grep -q "PUBLIC KEY" test_key.key; then
    error "Key file should contain both PRIVATE and PUBLIC keys!"
    exit 1
fi
info "Key file format verified."

# 2.2 打包 (单包模式 - 灵活路径扫描)
info "E2E: Packing (Flexible Path Scan)..."
../target/release/potpacker -p components -k test_key.key -o single_output.ppk
if [ ! -f "single_output.ppk" ]; then
    error "Packaging failed!"
    exit 1
fi

# 2.3 验证签名（自包含验证）
info "E2E: Verifying signature (self-contained)..."
../target/release/potpacker verify -f single_output.ppk
if [ $? -ne 0 ]; then
    error "Verification failed!"
    exit 1
fi

# 2.4 验证签名（公钥比对）
info "E2E: Verifying signature (with key comparison)..."
../target/release/potpacker verify -f single_output.ppk -k test_key.key
if [ $? -ne 0 ]; then
    error "Verification with key comparison failed!"
    exit 1
fi

# 2.5 测试 --exclude 参数
info "E2E: Testing --exclude parameter..."
mkdir -p exclude_test/my_owner/valid_pot
cat > exclude_test/my_owner/valid_pot/pot.yml <<EOF
owner: "my_owner"
potname: "valid_pot"
EOF
mkdir -p exclude_test/my_owner/node_modules/ignored_pot
cat > exclude_test/my_owner/node_modules/ignored_pot/pot.yml <<EOF
owner: "my_owner"
potname: "ignored_pot"
EOF

../target/release/potpacker -p exclude_test -k test_key.key -e node_modules -o exclude_test.ppk
if [ ! -f "exclude_test.ppk" ]; then
    error "Exclude test failed!"
    exit 1
fi

# 2.6 配置文件打包（新配置格式）
info "E2E: Config-based Packing (pack.yaml)..."
cat > pack.yaml <<EOF
key: "test_key.key"
path: "components"
output_dir: "dist"
include:
  - "my_owner"
EOF

../target/release/potpacker -c pack.yaml
if [ ! -f "dist/my_owner.ppk" ]; then
    error "Batch packaging failed!"
    exit 1
fi

# 验证 output_name 功能
info "E2E: Testing output_name in pack.yaml..."
cat > pack_custom.yaml <<EOF
key: "test_key.key"
path: "components"
output_dir: "dist"
output_name: "custom_named_package"
include:
  - "my_owner"
EOF

../target/release/potpacker -c pack_custom.yaml
if [ ! -f "dist/custom_named_package.ppk" ]; then
    error "Custom output name packaging failed! Expected dist/custom_named_package.ppk"
    exit 1
fi

# 验证批量打包的文件
../target/release/potpacker verify -f dist/my_owner.ppk
if [ $? -ne 0 ]; then
    error "Batch output verification failed!"
    exit 1
fi

# 2.7 测试文件篡改 (追加数据)
info "E2E: Testing corrupted file (extra data)..."
cp dist/my_owner.ppk corrupted.ppk
echo "junk" >> corrupted.ppk
if ../target/release/potpacker verify -f corrupted.ppk 2>/dev/null; then
    error "Verification SHOULD fail for appended data, but passed!"
    exit 1
else
    info "Verification correctly failed for corrupted file."
fi

# 2.8 测试公钥不匹配
info "E2E: Testing public key mismatch..."
../target/release/potpacker keygen -o another_key
if ../target/release/potpacker verify -f single_output.ppk -k another_key.key 2>/dev/null; then
    error "Verification SHOULD fail for key mismatch, but passed!"
    exit 1
else
    info "Verification correctly failed for key mismatch."
fi

# 清理
cd ..
rm -rf "$TEST_DIR"

info "All tests passed successfully!"
