#!/usr/bin/env bash
# 生成结构化更新日志（新增 / 移除 / 优化 / 重写 / 修复 / 其他）。
#
# 用法：scripts/release-notes.sh <tag>
# 1. 若存在 docs/release-notes/<tag>.md，直接使用人工整理的发布说明；
# 2. 否则从上一个 rune-v* 标签到当前版本的提交记录按 Conventional Commits 分类生成。

set -euo pipefail

TAG="${1:?usage: release-notes.sh <tag>}"
VERSION="${TAG#rune-v}"
VERSION="${VERSION#v}"
REPO="${GITHUB_REPOSITORY:-openmaxnet/Termax}"
CURATED="docs/release-notes/${TAG}.md"

if [[ -f "$CURATED" ]]; then
  cat "$CURATED"
  exit 0
fi

if git rev-parse --verify --quiet "refs/tags/${TAG}" >/dev/null; then
  END_REF="$TAG"
else
  END_REF="HEAD"
fi

PREV="$(git tag --list 'rune-v*' --sort=-v:refname | grep -vx "$TAG" | head -n 1 || true)"
if [[ -n "$PREV" ]]; then
  RANGE="${PREV}..${END_REF}"
else
  RANGE="${END_REF}"
fi

declare -a ADDED=() REMOVED=() IMPROVED=() REWRITTEN=() FIXED=() OTHER=()

while IFS= read -r subject; do
  [[ -z "$subject" ]] && continue
  lower="$(printf '%s' "$subject" | tr '[:upper:]' '[:lower:]')"
  body="$subject"
  if [[ "$subject" == *:* ]]; then
    body="${subject#*: }"
  fi

  if [[ "$lower" == feat* || "$subject" == *新增* || "$subject" == *添加* ]]; then
    ADDED+=("- ${body}")
  elif [[ "$lower" == fix* || "$subject" == *修复* ]]; then
    FIXED+=("- ${body}")
  elif [[ "$lower" == refactor* || "$subject" == *重写* || "$subject" == *重构* ]]; then
    REWRITTEN+=("- ${body}")
  elif [[ "$subject" == *移除* || "$subject" == *删除* || "$lower" == remove* || "$lower" == delete* ]]; then
    REMOVED+=("- ${body}")
  elif [[ "$lower" == perf* || "$lower" == style* || "$lower" == docs* || "$lower" == chore* || "$lower" == ci* || "$lower" == build* || "$lower" == test* || "$subject" == *优化* ]]; then
    IMPROVED+=("- ${body}")
  else
    OTHER+=("- ${body}")
  fi
done < <(git log --reverse --format='%s' "$RANGE" 2>/dev/null || true)

echo "# Termax ${TAG}"
echo
echo "## 新增"
if ((${#ADDED[@]})); then printf '%s\n' "${ADDED[@]}"; else echo "- 无"; fi
echo
echo "## 移除"
if ((${#REMOVED[@]})); then printf '%s\n' "${REMOVED[@]}"; else echo "- 无"; fi
echo
echo "## 优化"
if ((${#IMPROVED[@]})); then printf '%s\n' "${IMPROVED[@]}"; else echo "- 无"; fi
echo
echo "## 重写"
if ((${#REWRITTEN[@]})); then printf '%s\n' "${REWRITTEN[@]}"; else echo "- 无"; fi
echo
echo "## 修复"
if ((${#FIXED[@]})); then printf '%s\n' "${FIXED[@]}"; else echo "- 无"; fi
if ((${#OTHER[@]})); then
  echo
  echo "## 其他"
  printf '%s\n' "${OTHER[@]}"
fi
echo
echo "---"
if [[ -n "$PREV" ]]; then
  echo "**完整对比**：https://github.com/${REPO}/compare/${PREV}...${TAG}"
else
  echo "**完整提交记录**：https://github.com/${REPO}/commits/${TAG}"
fi
