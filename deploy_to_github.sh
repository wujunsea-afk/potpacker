#!/bin/bash
set -e

# 颜色定义
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# 配置项
# 请在这里填入您的 GitHub 仓库地址
GITHUB_REPO_URL="https://github.com/wujunsea-afk/potpacker.git" 

echo -e "${GREEN}=== PotPacker GitHub 发布助手 ===${NC}"
echo "此脚本将帮助您把代码推送到 GitHub 并触发 Release 编译。"
echo ""

# 1. 检查 GitHub Remote
REMOTE_NAME="github"
EXISTING_URL=$(git remote get-url $REMOTE_NAME 2>/dev/null || true)

if [ -z "$EXISTING_URL" ]; then
    echo "添加远程仓库 '$REMOTE_NAME' -> $GITHUB_REPO_URL"
    git remote add $REMOTE_NAME "$GITHUB_REPO_URL"
else
    # 强制更新 URL 以防变动
    if [ "$EXISTING_URL" != "$GITHUB_REPO_URL" ]; then
        echo "更新远程仓库 '$REMOTE_NAME' -> $GITHUB_REPO_URL"
        git remote set-url $REMOTE_NAME "$GITHUB_REPO_URL"
    fi
fi

echo ""

# 2. 确定版本号
DEFAULT_VERSION="v1.0.1"
echo -e "${YELLOW}请输入要发布的版本号 [默认: $DEFAULT_VERSION]:${NC}"
read -r VERSION
VERSION=${VERSION:-$DEFAULT_VERSION}

if [[ ! "$VERSION" =~ ^v ]]; then
    VERSION="v$VERSION"
fi

echo -e "准备发布版本: ${GREEN}$VERSION${NC}"
echo ""

# 3. 确认
echo -e "${YELLOW}即将执行:${NC}"
echo "1. 提交本地所有修改 (git commit -am 'Release $VERSION')"
echo "2. 推送代码到 GitHub ($GITHUB_REPO_URL)"
echo "3. 打标签 $VERSION 并推送 (触发 GitHub Actions 构建)"
echo ""
read -p "是否继续? (y/N) " -n 1 -r
echo ""
if [[ ! $REPLY =~ ^[Yy]$ ]]; then
    echo "操作取消。"
    exit 0
fi

# 4. 执行操作
echo ""
echo "[1/3] 提交本地修改..."
if [[ -n $(git status -s) ]]; then
    git add .
    git commit -m "Release $VERSION: Sync to GitHub" || echo "无变更需要提交"
else
    echo "工作区很干净，无需提交。"
fi

echo "[2/3] 推送代码到 GitHub..."
# 获取当前分支名
CURRENT_BRANCH=$(git symbolic-ref --short HEAD)
git push $REMOTE_NAME $CURRENT_BRANCH

echo "[3/3] 打标签并推送..."
# 如果标签已存在，先删除本地和远程的旧标签（为了覆盖发布）
if git rev-parse "$VERSION" >/dev/null 2>&1; then
    echo -e "${YELLOW}标签 $VERSION 已存在，正在更新...${NC}"
    git tag -d "$VERSION"
    git push $REMOTE_NAME :refs/tags/$VERSION || true
fi

git tag "$VERSION"
git push $REMOTE_NAME "$VERSION"

echo ""
echo -e "${GREEN}✅ 发布指令已发送！${NC}"
echo "------------------------------------------------"
echo "请访问 GitHub 查看构建进度:"
echo "Actions: ${GITHUB_REPO_URL%.git}/actions"
echo "Releases: ${GITHUB_REPO_URL%.git}/releases"
echo "------------------------------------------------"
