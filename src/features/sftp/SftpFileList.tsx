/**
 * SFTP 文件列表
 * 基于 DataTable 组件（TanStack v9），支持排序、列宽拖拽、行内编辑、右键菜单
 */
import React, { useMemo, useCallback, useRef } from 'react';
import { Icon } from '@iconify/react';
import { useI18n } from '@/i18n';
import { DataTable, type AppTableFeatures, type DataTableColumnMeta } from '@/components/ui/data-table';
import { formatSize, formatTime, formatMode, formatOwner, fileIcon } from './utils';
import { useDirSizeStore } from './dirSizeStore';
import type { ColumnDef } from '@tanstack/react-table';

interface FileEntry { name: string; path: string; is_dir: boolean; size: number; mtime: number; permissions: number | null; uid: number | null; gid: number | null; user: string | null; group: string | null; }

interface SftpFileListProps {
  entries: FileEntry[];
  sorted: FileEntry[];
  filtered: FileEntry[];
  loading: boolean;
  error: string | null;
  loadedOnce: boolean;
  colW: Record<string, number>;
  onColWChange: (w: Record<string, number>) => void;
  sortKey: 'name' | 'size' | 'date' | 'permissions' | 'uid' | 'gid';
  sortAsc: boolean;
  onSortChange: (key: 'name' | 'size' | 'date' | 'permissions' | 'uid' | 'gid', asc: boolean) => void;
  mode?: 'side' | 'tab';
  /** 面板命名空间（'left'|'right'）：目录大小 store 按面板隔离，防止一侧清理另一侧缓存 */
  dirScope?: string;
  editing: { type: 'rename' | 'newFile' | 'newDir'; target?: FileEntry } | null;
  editValue: string;
  setEditValue: (v: string) => void;
  doConfirmEdit: () => void;
  cancelEdit: () => void;
  inputRef: React.RefObject<HTMLInputElement | null>;
  activeEdits: Array<{ id: string; path: string }>;
  loadDir: (path: string) => void;
  onContextMenu?: (e: React.MouseEvent, entry?: FileEntry, isBlank?: boolean) => void;
}

/** 新建行标识 key */
const NEW_ITEM_KEY = '__sftp_new__';

/**
 * 目录大小单元格：原子订阅（useDirSizeStore selector 只订阅本 path）
 * 列表行 memo 化后，仅当本目录计算完成时该单元格更新渲染。
 * key 以 dirScope 为命名空间（左右面板各自隔离）。
 */
const DirSizeCell = React.memo(function DirSizeCell({ path, scope }: { path: string; scope: string }) {
  const ds = useDirSizeStore((s) => s.sizes[`${scope}:${path}`]);
  if (ds?.status === 'done') {
    return (
      <span className="block text-right whitespace-nowrap text-(--tx-text-primary)">
        {ds.incomplete ? `≥ ${formatSize(ds.size)}` : formatSize(ds.size)}
      </span>
    );
  }
  return <span className="block text-right whitespace-nowrap text-(--tx-text-tertiary)">{ds?.status === 'error' ? '—' : '…'}</span>;
});

export const SftpFileList: React.FC<SftpFileListProps> = ({
  sorted, filtered, loading, error, loadedOnce, colW, onColWChange,
  sortKey, sortAsc, onSortChange, mode, dirScope = 'default',
  editing, editValue, setEditValue, doConfirmEdit, cancelEdit, inputRef, activeEdits,
  loadDir, onContextMenu,
}) => {
  const { t, locale } = useI18n();
  const showExtraCols = mode !== 'side';

  // 排序 prop 用 useMemo 保持引用稳定（inline 对象会让 DataTable 的
  // useTable options 每渲染变化，触发 v9 baseAtoms 重算 → 整表重铸）
  const sortingProp = useMemo<{ key: typeof sortKey; asc: boolean }>(
    () => ({ key: sortKey, asc: sortAsc }),
    [sortKey, sortAsc],
  );

  // t 在 useI18n 中每次渲染都是新函数；columns useMemo 若依赖 t 则每次渲染
  // 都会重建列定义（表格全量重建 → 闪烁）。用 ref 获取最新 t，
  // 以 locale（t 的唯一输入依赖）作为 useMemo 依赖。
  const tRef = useRef(t);
  tRef.current = t;

  // 新建文件/目录的虚拟条目
  const prependRows = useMemo<FileEntry[]>(() => {
    if (editing && (editing.type === 'newFile' || editing.type === 'newDir')) {
      return [{ name: '', path: NEW_ITEM_KEY, is_dir: editing.type === 'newDir', size: 0, mtime: 0, permissions: null, uid: null, gid: null, user: null, group: null }];
    }
    return [];
  }, [editing]);

  const handleRowDoubleClick = useCallback((row: FileEntry) => {
    if (row.is_dir && row.path !== NEW_ITEM_KEY) loadDir(row.path);
  }, [loadDir]);

  const handleRowContextMenu = useCallback((e: React.MouseEvent, row?: FileEntry) => {
    if (row) {
      onContextMenu?.(e, row);
    } else {
      onContextMenu?.(e, undefined, true);
    }
  }, [onContextMenu]);

  const columns = useMemo<ColumnDef<AppTableFeatures, FileEntry, unknown>[]>(() => {
    const cols: ColumnDef<AppTableFeatures, FileEntry, unknown>[] = [
      {
        id: 'name',
        header: tRef.current('fileBrowser.name'),
        size: colW.name,
        enableSorting: true,
        enableResizing: true,
        cell: ({ row }) => {
          const entry = row.original;
          const isEditingNew = entry.path === NEW_ITEM_KEY;
          const isRenaming = editing?.type === 'rename' && editing.target?.name === entry.name;

          // 文件图标 + 编辑中状态点（合并进名称列）
          const iconCell = (
            <div className="flex items-center gap-0.5 shrink-0">
              <Icon icon={isEditingNew
                ? (editing?.type === 'newDir' ? 'solar:folder-linear' : 'solar:file-linear')
                : fileIcon(entry.name, entry.is_dir)
              } width={16} height={16} color="var(--tx-text-tertiary)" />
              {activeEdits.some((ae) => ae.path === entry.path) && (
                <div className="w-1.25 h-1.25 rounded-full bg-(--tx-green)" />
              )}
            </div>
          );

          if (isEditingNew) {
            return (
              <div className="flex items-center gap-1.5">
                {iconCell}
                <input ref={inputRef} value={editValue} onChange={(e) => setEditValue(e.target.value)}
                  onKeyDown={(e) => { if (e.key === 'Enter' && editValue.trim()) doConfirmEdit(); if (e.key === 'Escape') cancelEdit(); }}
                  autoFocus placeholder={editing?.type === 'newDir' ? tRef.current('fileBrowser.newFolder') : tRef.current('fileBrowser.newFile')}
                  className="flex-1 min-w-0 px-1 py-px rounded-sm border border-(--tx-accent-default) bg-(--tx-bg-base) text-(--tx-text-primary) text-sm outline-none"
                />
              </div>
            );
          }

          if (isRenaming) {
            return (
              <div className="flex items-center gap-1.5">
                {iconCell}
                <input ref={inputRef} value={editValue} onChange={(e) => setEditValue(e.target.value)}
                  onKeyDown={(e) => { if (e.key === 'Enter' && editValue.trim()) doConfirmEdit(); if (e.key === 'Escape') cancelEdit(); }}
                  onBlur={cancelEdit} autoFocus
                  className="flex-1 min-w-0 px-1 py-px rounded-sm border border-(--tx-accent-default) bg-(--tx-bg-base) text-(--tx-text-primary) text-sm outline-none"
                />
              </div>
            );
          }

          return (
            <div className="flex items-center gap-1.5">
              {iconCell}
              <span className="block truncate text-(--tx-text-primary)">{entry.name}</span>
            </div>
          );
        },
        meta: { headerClassName: '' } as DataTableColumnMeta,
      },
      {
        id: 'size',
        header: tRef.current('fileBrowser.size'),
        size: colW.size,
        enableSorting: true,
        enableResizing: true,
        cell: ({ row }) => {
          const entry = row.original;
          if (entry.path === NEW_ITEM_KEY) return null;
          // 目录：原子订阅各自的大小状态（其它目录/面板更新不触发本单元格）
          if (entry.is_dir) {
            return <DirSizeCell path={entry.path} scope={dirScope} />;
          }
          return <span className="block text-right whitespace-nowrap text-(--tx-text-primary)">{formatSize(entry.size)}</span>;
        },
        meta: { cellClassName: 'text-right' } as DataTableColumnMeta,
      },
      {
        id: 'date',
        header: tRef.current('fileBrowser.date'),
        size: colW.date,
        enableSorting: true,
        enableResizing: true,
        cell: ({ row }) => {
          const entry = row.original;
          if (entry.path === NEW_ITEM_KEY) return null;
          return <span className="block text-right whitespace-nowrap text-(--tx-text-primary)">{formatTime(entry.mtime)}</span>;
        },
        meta: { cellClassName: 'text-right' } as DataTableColumnMeta,
      },
    ];

    if (showExtraCols) {
      cols.push(
        {
          id: 'permissions',
          header: tRef.current('fileBrowser.permissions'),
          size: colW.perms,
          enableSorting: true,
          enableResizing: true,
          cell: ({ row }) => {
            if (row.original.path === NEW_ITEM_KEY) return null;
            return <span className="block text-center text-(--tx-text-primary)">{formatMode(row.original.permissions)}</span>;
          },
          meta: { cellClassName: 'text-center' } as DataTableColumnMeta,
        },
        {
          id: 'owner',
          header: tRef.current('fileBrowser.owner'),
          size: colW.owner,
          enableSorting: true,
          enableResizing: true,
          cell: ({ row }) => {
            if (row.original.path === NEW_ITEM_KEY) return null;
            return <span className="block text-center text-(--tx-text-primary)">{formatOwner(row.original.uid)}</span>;
          },
          meta: { cellClassName: 'text-center' } as DataTableColumnMeta,
        },
        {
          id: 'group',
          header: tRef.current('fileBrowser.group'),
          size: colW.group,
          enableSorting: true,
          enableResizing: true,
          cell: ({ row }) => {
            if (row.original.path === NEW_ITEM_KEY) return null;
            return <span className="block text-center text-(--tx-text-primary)">{formatOwner(row.original.gid)}</span>;
          },
          meta: { cellClassName: 'text-center' } as DataTableColumnMeta,
        },
      );
    }

    return cols;
  }, [colW, showExtraCols, editing, editValue, activeEdits, inputRef, doConfirmEdit, cancelEdit, setEditValue, locale, dirScope]);

  // colW 转 Record<string, number>（用 column id 作为 key）
  const columnWidths = useMemo(() => colW, [colW]);

  return (
    <DataTable
      columns={columns}
      data={filtered.length > 0 || loadedOnce ? sorted : []}
      getRowId={(row) => row.path}
      sorting={sortingProp}
      onSortingChange={(key, asc) => {
        const mappedKey = key === 'owner' ? 'uid' : key === 'group' ? 'gid' : key;
        onSortChange(mappedKey as typeof sortKey, asc);
      }}
      columnWidths={columnWidths}
      onColumnWidthsChange={onColWChange}
      onRowDoubleClick={handleRowDoubleClick}
      onRowContextMenu={handleRowContextMenu}
      loading={loading && sorted.length === 0}
      loadingRowCount={12}
      emptyText={tRef.current('fileBrowser.emptyDirectory')}
      error={error}
      prependRows={prependRows}
    />
  );
};
