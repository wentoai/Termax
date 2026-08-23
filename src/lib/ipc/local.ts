import { invoke } from '@tauri-apps/api/core';
import { debugInvoke } from '@/lib/debug';
import type { DirSizeResult, LocalFileEntry, WslDistro } from './types';

/** 本地终端 */
export const local = {
  detectShells: () => debugInvoke('detect_shells_list', () => invoke<{name: string; path: string; default: boolean}[]>('detect_shells_list')),
  detectFonts: () => debugInvoke('detect_fonts', () => invoke<{family: string; full_name: string}[]>('detect_fonts')),
  connect: (shellPath: string) => debugInvoke('connect_local', () => invoke<string>('connect_local', { shellPath }), { shell: shellPath }),
  disconnect: (id: string) => debugInvoke('disconnect_local', () => invoke<void>('disconnect_local', { id })),
  sendInput: (id: string, data: number[]) => debugInvoke('send_local_input', () => invoke<void>('send_local_input', { id, data })),
  resize: (id: string, cols: number, rows: number) =>
    debugInvoke('resize_local', () => invoke<void>('resize_local', { id, cols, rows })),
  /** 检测 WSL 发行版列表 */
  detectWslDistros: () => debugInvoke('detect_wsl_distros', () => invoke<WslDistro[]>('detect_wsl_distros')),
  /** 连接 WSL 发行版 */
  connectWsl: (distro: string) => debugInvoke('connect_wsl', () => invoke<string>('connect_wsl', { distro }), { distro }),
  /** 列出本地目录内容（path 为空时列出盘符；隐藏文件策略遵循系统资源管理器配置） */
  listFiles: (path: string) => debugInvoke('local_list_files', () => invoke<LocalFileEntry[]>('local_list_files', { path }), { path }),
  /** 计算本地目录逻辑大小（递归累加，有超时/条数上限，超限返回 incomplete） */
  calcDirSize: (path: string) => debugInvoke('local_calc_dir_size', () => invoke<DirSizeResult>('local_calc_dir_size', { path }), { path }),
  /** 在本地创建目录（递归创建） */
  createDir: (path: string) => debugInvoke('local_create_dir', () => invoke<void>('local_create_dir', { path }), { path }),
  /** 在本地创建空文件 */
  createFile: (path: string) => debugInvoke('local_create_file', () => invoke<void>('local_create_file', { path }), { path }),
  /** 重命名/移动本地文件或目录 */
  rename: (oldPath: string, newPath: string) => debugInvoke('local_rename', () => invoke<void>('local_rename', { old: oldPath, new: newPath }), { old: oldPath, new: newPath }),
  /** 删除本地文件或目录（目录递归删除） */
  deleteEntry: (path: string) => debugInvoke('local_delete', () => invoke<void>('local_delete', { path }), { path }),
};
