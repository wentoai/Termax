/**
 * 目录大小状态 store（原子订阅）
 * 与 SftpPane 的惰性计算配合：每个目录的计算结果以 path 为 key 写入，
 * 单元格组件通过 selector 只订阅自己的 path —— 其它目录/面板的更新
 * 不会触发整个列表重渲染（此为"闪烁"问题的根治方案）。
 */
import { create } from 'zustand';

/** 目录大小计算状态 */
export type DirSizeState =
  | { status: 'pending' }
  | { status: 'done'; size: number; incomplete: boolean }
  | { status: 'error' };

interface DirSizeStoreState {
  /** path → 大小状态（每次计算完成单条更新） */
  sizes: Record<string, DirSizeState>;
  /** 保留在 keepPaths 中的条目，其余清理（目录切换时全清，同目录重载时保留已完成值） */
  prune: (keepPaths: Set<string>) => void;
  /** 更新单个目录状态 */
  update: (path: string, state: DirSizeState) => void;
}

export const useDirSizeStore = create<DirSizeStoreState>()((set) => ({
  sizes: {},
  prune: (keepPaths) => set((prev) => {
    const next: Record<string, DirSizeState> = {};
    let changed = false;
    for (const [k, v] of Object.entries(prev.sizes)) {
      if (keepPaths.has(k)) next[k] = v;
      else changed = true;
    }
    return changed ? { sizes: next } : prev;
  }),
  update: (path, state) => set((prev) => ({ sizes: { ...prev.sizes, [path]: state } })),
}));
