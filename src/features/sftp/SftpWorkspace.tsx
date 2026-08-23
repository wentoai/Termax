/**
 * SFTP 传输工作区
 * 双面板布局：左侧默认本地文件（可加远程标签），右侧远程主机标签。
 * 面板顶部使用标签栏（仿 TitleBar 风格），不再使用下拉选择器。
 */
import React, { useState, useEffect, useCallback, useMemo, useRef } from 'react';
import { Icon } from '@iconify/react';
import { Server } from 'lucide-react';
import { ipc, events } from '@/lib/ipc';
import type { ConnectionConfig } from '@/lib/ipc';
import { useI18n } from '@/i18n';
import { Empty, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { useTerminalStore, type TerminalStore } from '@/stores/terminalStore';
import { useTransferHistoryStore } from '@/stores/transferHistoryStore';
import { useSftpStore, type PaneTab, type SftpStoreState } from '@/stores/sftpStore';
import { SftpPane } from './SftpPane';
import { TransferHistoryPanel } from './TransferHistoryPanel';
import type { TransferItem } from './SftpTransferPanel';

interface FileEntry { name: string; path: string; is_dir: boolean; size: number; mtime: number; permissions: number | null; uid: number | null; gid: number | null; user: string | null; group: string | null; }

export interface SftpWorkspaceProps {
  config?: ConnectionConfig; // 可选：初始远程主机配置
  visible: boolean;
  tabId?: string;
}

export const SftpWorkspace: React.FC<SftpWorkspaceProps> = ({ config: initialConfig, visible, tabId }) => {
  const { t } = useI18n();
  const setConnected = useTerminalStore((s: TerminalStore) => s.setConnected);
  const leftTabs = useSftpStore((s: SftpStoreState) => s.leftTabs);
  const leftActiveId = useSftpStore((s: SftpStoreState) => s.leftActiveId);
  const rightTabs = useSftpStore((s: SftpStoreState) => s.rightTabs);
  const rightActiveId = useSftpStore((s: SftpStoreState) => s.rightActiveId);
  const removeLeftTab = useSftpStore((s: SftpStoreState) => s.removeLeftTab);
  const setLeftActive = useSftpStore((s: SftpStoreState) => s.setLeftActive);
  const addRightTab = useSftpStore((s: SftpStoreState) => s.addRightTab);
  const removeRightTab = useSftpStore((s: SftpStoreState) => s.removeRightTab);
  const setRightActive = useSftpStore((s: SftpStoreState) => s.setRightActive);

  const [transfers, setTransfers] = useState<TransferItem[]>([]);
  const [showTransferHistory, setShowTransferHistory] = useState(false);
  const [activeEdits, setActiveEdits] = useState<Array<{ id: string; path: string }>>([]);
  const [savedConfigs, setSavedConfigs] = useState<ConnectionConfig[]>([]);

  // ── 双面板 props 稳定回调（SftpPane 已 memo：widget props 引用必须稳定，否则面板逃逸 memo） ──
  const handleShowHistory = useCallback(() => setShowTransferHistory(true), []);
  const handleCwdChange = useCallback((side: 'left' | 'right', cwd: string) => {
    // 同值不更新引用：避免 loadDir 重播时 paneCwd 引用变化 → getOtherPane 重建
    // → otherPane prop 引用变 → 对侧面板 memo 逃逸（整链重渲染/闪烁）
    setPaneCwd((prev) => (prev[side] === cwd ? prev : { ...prev, [side]: cwd }));
  }, []);
  const handleConnected = useCallback((ok: boolean) => { if (tabId) setConnected(tabId, ok); }, [tabId]);

  // 双面板 cwd（state，渲染安全）与刷新函数记录（ref，仅写入）
  const [paneCwd, setPaneCwd] = useState<Record<'left' | 'right', string>>({ left: '', right: '' });
  const paneReloadRef = useRef<Record<'left' | 'right', (() => void) | null>>({ left: null, right: null });

  /** 取对侧面板的激活标签信息（互传目标） */
  const getOtherPane = useCallback((side: 'left' | 'right') => {
    const otherSide = side === 'left' ? 'right' : 'left';
    const otherTabs = otherSide === 'left' ? leftTabs : rightTabs;
    const otherActiveId = otherSide === 'left' ? leftActiveId : rightActiveId;
    const otherTab = otherTabs.find((t) => t.id === otherActiveId);
    if (!otherTab || (!otherTab.isLocal && !otherTab.config)) return null;
    return {
      config: otherTab.config ?? null,
      cwd: paneCwd[otherSide] || '',
      isLocal: !!otherTab.isLocal,
    };
  }, [leftTabs, leftActiveId, rightTabs, rightActiveId, paneCwd]);

  /** 文件互传到对侧：本地面板→上传到远程；远程面板→下载到对侧本地 */
  const handleInterTransfer = useCallback(async (side: 'left' | 'right', entry: FileEntry) => {
    const other = getOtherPane(side);
    if (!other || !other.cwd) return;
    const otherSide = side === 'left' ? 'right' : 'left';
    const selfTabs = side === 'left' ? leftTabs : rightTabs;
    const selfTab = selfTabs.find((t) => t.id === (side === 'left' ? leftActiveId : rightActiveId));
    const targetPath = other.cwd.replace(/\/+$/, '') + '/' + entry.name;
    try {
      if (selfTab?.isLocal) {
        // 本地文件 → 上传到对侧远程
        if (!other.config) return;
        await ipc.sftp.uploadFile(other.config, entry.path, targetPath);
      } else {
        // 远程文件 → 下载到对侧本地（非转义远程路径直接使用）
        if (!selfTab?.config) return;
        await ipc.sftp.downloadFile(selfTab.config, entry.path, targetPath);
      }
      // 完成后刷新对侧面板
      paneReloadRef.current[otherSide]?.();
    } catch (err) { console.error('互传失败', err); }
  }, [getOtherPane, leftTabs, leftActiveId, rightTabs, rightActiveId]);

  const otherLeft = useMemo(() => getOtherPane('left'), [getOtherPane]);
  const otherRight = useMemo(() => getOtherPane('right'), [getOtherPane]);
  const interLeft = useCallback((e: FileEntry) => { handleInterTransfer('left', e); }, [handleInterTransfer]);
  const interRight = useCallback((e: FileEntry) => { handleInterTransfer('right', e); }, [handleInterTransfer]);
  const registerLeft = useCallback((fn: () => void) => { paneReloadRef.current.left = fn; }, []);
  const registerRight = useCallback((fn: () => void) => { paneReloadRef.current.right = fn; }, []);
  // 下载文件
  const handleDownload = useCallback(async (entry: FileEntry) => {
    const tab = rightTabs.find(t => t.id === rightActiveId) ?? leftTabs.find(t => t.id === leftActiveId);
    const sinkConfig = tab?.config;
    if (!sinkConfig) return;
    try {
      const transferId = crypto.randomUUID();
      setTransfers(prev => [...prev, {
        id: transferId, name: entry.name, direction: 'download' as const,
        bytesWritten: 0, totalBytes: entry.size, speedBps: 0,
        status: 'transferring' as const, startedAt: Date.now(),
      }]);
      setShowTransferHistory(true);
      const localPath = await ipc.sftp.downloadChunked(sinkConfig, entry.path, '', transferId);
      useTransferHistoryStore.getState().addRecord({
        id: transferId, name: entry.name, direction: 'download',
        totalBytes: entry.size, status: 'completed', localPath,
        startedAt: Date.now(), completedAt: Date.now(),
      });
    } catch {}
  }, [rightTabs, rightActiveId, leftTabs, leftActiveId]);
  const [showConfigPicker, setShowConfigPicker] = useState(false);
  const addRecord = useTransferHistoryStore((s) => s.addRecord);
  const archiveTimers = useRef<Map<string, ReturnType<typeof setTimeout>>>(new Map());

  // ── 打开配置选择器时加载已保存的远程配置 ──
  useEffect(() => {
    if (showConfigPicker) ipc.config.load().then(setSavedConfigs);
  }, [showConfigPicker]);

  // ── 初始化：有新远程配置时加到右侧面板 ──
  useEffect(() => {
    if (!visible || !initialConfig) return;
    const store = useSftpStore.getState();
    // 右侧去重
    const exists = store.rightTabs.some((t) => t.config?.id === initialConfig.id);
    if (!exists) store.addRightTab(initialConfig);
  }, [visible, initialConfig]);


  // ── 传输进度事件 ──
  useEffect(() => {
    let unlisten: (() => void) | null = null;
    events.onSftpTransferProgress((payload) => {
      setTransfers(prev => prev.map(x =>
        x.id === payload.transfer_id ? {
          ...x,
          bytesWritten: payload.bytes_written, totalBytes: payload.total_bytes,
          speedBps: payload.speed_bps,
          status: payload.done ? (payload.error ? 'failed' : 'completed') : 'transferring',
          completedAt: payload.done ? Date.now() : undefined,
          error: payload.error ?? undefined,
        } : x,
      ));
    }).then((fn) => { unlisten = fn; });
    return () => { unlisten?.(); };
  }, []);

  // ── 传输归档 ──
  useEffect(() => {
    for (const tr of transfers) {
      if ((tr.status === 'completed' || tr.status === 'failed') && !archiveTimers.current.has(tr.id)) {
        const timer = setTimeout(() => {
          addRecord({ id: tr.id, name: tr.name, direction: tr.direction, totalBytes: tr.totalBytes, status: tr.status, error: tr.error, localPath: tr.localPath, startedAt: tr.startedAt, completedAt: tr.completedAt ?? Date.now() });
          setTransfers((prev) => prev.filter((x) => x.id !== tr.id));
        }, 3000);
        archiveTimers.current.set(tr.id, timer);
      }
    }
    for (const [id, timer] of archiveTimers.current) {
      if (!transfers.some((x) => x.id === id)) { clearTimeout(timer); archiveTimers.current.delete(id); }
    }
  }, [transfers, addRecord]);

  // ── 卸载时清理 ──
  useEffect(() => () => { activeEdits.forEach((edit) => { ipc.edit.stop(edit.id).catch(() => {}); }); }, []);

  // ── 传输操作 ──
  const handleTransferCancel = useCallback(async (id: string) => {
    try { await ipc.sftp.cancelTransfer(id); } catch {}
    setTransfers(prev => prev.map(x => x.id === id ? { ...x, status: 'cancelled' as const, completedAt: Date.now() } : x));
  }, []);

  const handleTransferDismiss = useCallback((id: string) => setTransfers(prev => prev.filter(x => x.id !== id)), []);

  // ── 标签栏渲染 ──
  const renderPaneTabBar = (tabs: PaneTab[], activeId: string | null, onSelect: (id: string) => void, onRemove: (id: string) => void, onAdd: (() => void) | null) => (
    <div style={{ display: 'flex', gap: 1, padding: '2px 4px', borderBottom: '1px solid var(--tx-border-light)', flexShrink: 0, alignItems: 'center', overflow: 'hidden' }}>
      {tabs.map((tab) => {
        const isActive = tab.id === activeId;
        return (
          <div key={tab.id} onClick={() => onSelect(tab.id)}
            style={{
              display: 'flex', alignItems: 'center', gap: 6,
              padding: '0 8px', height: 28, borderRadius: 'var(--tx-radius-sm)',
              background: isActive ? 'var(--tx-bg-base)' : 'transparent',
              color: isActive ? 'var(--tx-text-primary)' : 'var(--tx-text-tertiary)',
              cursor: 'pointer', fontSize: 'var(--tx-font-size-sm)', fontWeight: isActive ? 500 : 400,
              whiteSpace: 'nowrap', maxWidth: 120, flexShrink: 0,
              overflow: 'hidden', transition: 'background 0.12s, color 0.12s',
            }}
            onMouseEnter={(e) => { if (!isActive) e.currentTarget.style.color = 'var(--tx-text-primary)'; }}
            onMouseLeave={(e) => { if (!isActive) e.currentTarget.style.color = 'var(--tx-text-tertiary)'; }}>
            {/* 状态指示器 */}
            <div style={{
              width: 6, height: 6, borderRadius: '50%', flexShrink: 0,
              background: tab.isLocal ? 'var(--tx-green)' : tab.config ? 'var(--tx-yellow)' : 'var(--tx-text-tertiary)',
            }} />
            <span style={{ overflow: 'hidden', textOverflow: 'ellipsis' }}>{tab.title}</span>
            {tab.closable && (
              <span onClick={(e) => { e.stopPropagation(); onRemove(tab.id); }} style={{ cursor: 'pointer', display: 'flex', flexShrink: 0 }}>
                <Icon icon="solar:close-square-outline" width={13} height={13} color="var(--tx-text-tertiary)" />
              </span>
            )}
          </div>
        );
      })}
      {onAdd && tabs.length < 10 && (
        <button onClick={onAdd} style={{ display: 'flex', alignItems: 'center', justifyContent: 'center', width: 28, height: 28, border: 'none', background: 'transparent', color: 'var(--tx-text-tertiary)', cursor: 'pointer', borderRadius: 'var(--tx-radius-sm)', flexShrink: 0 }}
          onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--tx-bg-hover)'; }} onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}>
          <Icon icon="solar:add-square-linear" width={16} height={16} />
        </button>
      )}
    </div>
  );

  if (!visible) return null;

  return (
    <div style={{ width: '100%', height: '100%', display: 'flex', flexDirection: 'column', background: 'var(--tx-bg-elevated)', fontSize: 'var(--tx-font-size-sm)', overflow: 'hidden' }}>
      {/* 左右面板容器 */}
      <div style={{ flex: 1, display: 'flex', minHeight: 0 }}>
        {/* 左侧面板（标签栏 + 内容） */}
                  <div style={{ flex: 1, display: 'flex', flexDirection: 'column', minWidth: 0, minHeight: 0, overflow: 'hidden', borderRight: '1px solid var(--tx-border-light)' }}>
            {renderPaneTabBar(leftTabs, leftActiveId, setLeftActive, removeLeftTab, null)}
            <SftpPane
              tabs={leftTabs} activeTabId={leftActiveId} side="left"
              activeTransfers={transfers} setActiveTransfers={setTransfers}
              onShowHistory={handleShowHistory}
              activeEdits={activeEdits} setActiveEdits={setActiveEdits}
              onConnected={handleConnected}
              onDownload={handleDownload}
              onCwdChange={handleCwdChange}
              otherPane={otherLeft}
              onInterTransfer={interLeft}
              registerReload={registerLeft}
            />
          </div>
        {/* 右侧面板（标签栏 + 内容） */}
                  <div style={{ flex: 1, display: 'flex', flexDirection: 'column', minWidth: 0, minHeight: 0, overflow: 'hidden' }}>
            {renderPaneTabBar(rightTabs, rightActiveId, setRightActive, removeRightTab, () => setShowConfigPicker(true))}
            <SftpPane
              tabs={rightTabs} activeTabId={rightActiveId} side="right"
              activeTransfers={transfers} setActiveTransfers={setTransfers}
              onShowHistory={handleShowHistory}
              activeEdits={activeEdits} setActiveEdits={setActiveEdits}
              onDownload={handleDownload}
              onCwdChange={handleCwdChange}
              otherPane={otherRight}
              onInterTransfer={interRight}
              registerReload={registerRight}
            />
          </div>
      </div>

      {/* 传输历史 */}
      <TransferHistoryPanel
        activeTransfers={transfers} visible={showTransferHistory}
        onClose={() => setShowTransferHistory(false)}
        onRetry={() => {}} onDismiss={handleTransferDismiss} onCancel={handleTransferCancel}
      />

      {/* 已保存配置选择器 */}
      {showConfigPicker && (
        <>
          <div onClick={() => setShowConfigPicker(false)} style={{ position: 'fixed', inset: 0, zIndex: 40 }} />
          <div style={{ position: 'fixed', top: '50%', left: '50%', transform: 'translate(-50%, -50%)', zIndex: 40 }}>
            <div style={{
              background: 'var(--tx-bg-elevated)', border: '1px solid var(--tx-border-light)',
              borderRadius: 'var(--tx-radius-lg)', boxShadow: 'var(--tx-shadow-lg)',
              width: 320, maxHeight: 400, display: 'flex', flexDirection: 'column', overflow: 'hidden',
              animation: 'tx-scale-in 0.12s ease-out',
            }}>
              <div style={{ padding: '12px 16px 8px', fontSize: 'var(--tx-font-size-base)', fontWeight: 600, color: 'var(--tx-text-primary)' }}>选择远程主机</div>
              <div style={{ flex: 1, overflowY: 'auto', padding: '4px 8px' }}>
                {savedConfigs.length === 0 && (
                  <Empty className="py-8">
                    <EmptyHeader>
                      <EmptyMedia variant="icon"><Server size={28} /></EmptyMedia>
                      <EmptyTitle className="text-xs">{t('sftpWorkspace.noSavedConfigs')}</EmptyTitle>
                    </EmptyHeader>
                  </Empty>
                )}
                {savedConfigs.map((cfg) => (
                  <div key={cfg.id} onClick={() => { addRightTab(cfg); setShowConfigPicker(false); }}
                    style={{ display: 'flex', alignItems: 'center', gap: 8, padding: '6px 10px', borderRadius: 'var(--tx-radius-sm)', cursor: 'pointer', fontSize: 'var(--tx-font-size-sm)', transition: 'background 0.12s', color: 'var(--tx-text-primary)' }}
                    onMouseEnter={(e) => { e.currentTarget.style.background = 'var(--tx-bg-hover)'; }}
                    onMouseLeave={(e) => { e.currentTarget.style.background = 'transparent'; }}>
                    <Icon icon="solar:server-square-linear" width={16} height={16} color="var(--tx-text-tertiary)" style={{ flexShrink: 0 }} />
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ fontWeight: 500, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', lineHeight: 1.4 }}>{cfg.name}</div>
                      <div style={{ fontSize: 'var(--tx-font-size-xs)', color: 'var(--tx-text-tertiary)', marginTop: 1, lineHeight: 1.4 }}>{cfg.username}@{cfg.host}:{cfg.port}</div>
                    </div>
                  </div>
                ))}
              </div>
            </div>
          </div>
        </>
      )}
    </div>
  );
};
