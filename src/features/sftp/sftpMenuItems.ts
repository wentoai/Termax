/**
 * 构建 SFTP 右键菜单项
 * 根据点击目标（文件/目录/空白区域）与环境（本地/远程）动态生成菜单项：
 * - 远程环境：上传/下载/编辑/重命名/删除/复制路径/复制名称
 * - 本地环境：新建文件/文件夹/重命名/删除/复制路径/复制名称（无上传/编辑/下载）
 * - 双面板互传：右键文件 → 复制到另一侧面板（本地↔远程文件传输）
 */
import { ipc } from '@/lib/ipc';
import { copyToClipboard } from '@/lib/clipboard';
import { useSettingsStore } from '@/stores/settingsStore';
import type { ConnectionConfig } from '@/lib/ipc';
import { fmtSftpError, isBinaryExt } from './utils';

interface ContextMenuItem {
  label: string; icon?: string; disabled?: boolean; divider?: boolean; color?: string; onClick: () => void;
}

interface FileEntry { name: string; path: string; is_dir: boolean; size: number; mtime: number; permissions: number | null; uid: number | null; gid: number | null; user: string | null; group: string | null; }

export function buildMenuItems(
  t: (k: string, p?: Record<string, string | number>) => string,
  menu: { x: number; y: number; entry?: FileEntry; isBlank?: boolean },
  config: ConnectionConfig | null,
  isLocal: boolean,
  activeEdits: Array<{ id: string; path: string }>,
  callbacks: {
    doUpload: () => void; doDownload: (e: FileEntry) => void;
    startNewFile: (cwd?: string) => void; startNewDir: (cwd?: string) => void; refresh: () => void;
    loadDir: (p: string) => void; startRename: (e: FileEntry) => void;
    setDeleteTarget: (e: FileEntry) => void;
    setActiveEdits: React.Dispatch<React.SetStateAction<Array<{ id: string; path: string }>>>;
    otherPane?: { config: ConnectionConfig | null; cwd: string; isLocal: boolean };
    onCopyToOtherPane?: (e: FileEntry) => void;
  },
): ContextMenuItem[] {
  if (!menu) return [];

  // ── 空白区域：本地无"上传"，其余一致 ──
  if (menu.isBlank) {
    const items: ContextMenuItem[] = [];
    if (!isLocal) {
      items.push({ label: t('fileBrowser.upload'), icon: 'solar:upload-linear', onClick: callbacks.doUpload });
    }
    items.push({ label: t('fileBrowser.newFile'), icon: 'solar:add-square-linear', onClick: () => callbacks.startNewFile() });
    items.push({ label: t('fileBrowser.newFolder'), icon: 'solar:add-folder-linear', onClick: () => callbacks.startNewDir() });
    items.push({ label: '', divider: true, onClick: () => {} });
    items.push({ label: t('fileBrowser.refresh'), icon: 'solar:refresh-linear', onClick: callbacks.refresh });
    return items;
  }

  const e = menu.entry!;
  const isTextEditable = e.is_dir ? false : !isBinaryExt(e.name);
  const isEditing = activeEdits.some((ae) => ae.path === e.path);
  const canCopyToOther = !!callbacks.otherPane && !e.is_dir;

  const items: ContextMenuItem[] = [];

  // 打开（目录）
  if (e.is_dir) {
    items.push({ label: t('fileBrowser.open'), icon: 'solar:folder-open-linear', onClick: () => callbacks.loadDir(e.path) });
  }

  // 远程专属：编辑文件（仅文本文件且未在编辑中）
  if (!isLocal && config && isTextEditable && !isEditing) {
    items.push({ label: t('fileBrowser.editFile'), icon: 'solar:pen-new-square-linear', onClick: async () => {
      try {
        const editorCommand = useSettingsStore.getState().editorCommand || undefined;
        const sessionId = await ipc.edit.start(config, e.path, editorCommand);
        callbacks.setActiveEdits((prev) => [...prev, { id: sessionId, path: e.path }]);
      } catch (err) { console.error(fmtSftpError(err)); }
    }});
  }
  if (isEditing) {
    items.push({ label: t('fileBrowser.stopEdit'), icon: 'solar:stop-circle-linear', onClick: async () => {
      const edit = activeEdits.find((ae) => ae.path === e.path);
      if (edit) {
        await ipc.edit.stop(edit.id);
        callbacks.setActiveEdits((prev) => prev.filter((ae) => ae.path !== e.path));
      }
    }});
  }

  // 下载（仅远程，且对侧是本地面板时改为"复制到另一侧"）
  if (!isLocal) {
    items.push({ label: t('fileBrowser.download'), icon: 'solar:download-linear', onClick: () => { callbacks.doDownload(e); } });
  }

  // 对侧互传（双面板已连接时，文件级；对侧可为本地或远程面板）
  if (canCopyToOther && callbacks.onCopyToOtherPane) {
    items.push({ label: t('sftpPane.copyToOther'), icon: 'solar:copy-linear', onClick: () => callbacks.onCopyToOtherPane!(e) });
  }

  // 目录内新建（远程进入目录后新建；本地同样支持）
  if (e.is_dir) {
    items.push({ label: t('fileBrowser.newFile'), icon: 'solar:add-square-linear', onClick: () => { callbacks.loadDir(e.path); callbacks.startNewFile(e.path); } });
    items.push({ label: t('fileBrowser.newFolder'), icon: 'solar:add-folder-linear', onClick: () => { callbacks.loadDir(e.path); callbacks.startNewDir(e.path); } });
  }

  items.push({ label: t('fileBrowser.rename'), icon: 'solar:pen-new-square-linear', onClick: () => callbacks.startRename(e) });
  items.push({ label: '', divider: true, onClick: () => {} });
  items.push({ label: t('fileBrowser.copyPath'), icon: 'solar:clipboard-linear', onClick: () => copyToClipboard(e.path) });
  items.push({ label: t('fileBrowser.copyName'), icon: 'solar:clipboard-text-linear', onClick: () => copyToClipboard(e.name) });
  items.push({ label: '', divider: true, onClick: () => {} });
  items.push({ label: t('fileBrowser.delete'), icon: 'solar:trash-bin-trash-linear', color: 'var(--tx-red)', onClick: () => callbacks.setDeleteTarget(e) });

  return items;
}
