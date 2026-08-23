/**
 * 窗口状态记忆：统一的窗口尺寸/位置保存与恢复模块
 *
 * 设计要点（消除多重标准）：
 * - 全链路逻辑像素：物理像素按 "保存时窗口所在显示器的 scaleFactor" 换算，
 *   避免 125%/150% DPI 缩放下 physical/logical 混用导致的尺寸漂移
 * - 所有窗口（main / sftp-standalone）共用本模块，key 按 window label 隔离，
 *   SFTP 独立窗口不会再污染主窗口记录
 * - 恢复时匹配保存时所在显示器（找不到则回退主屏），并钳制在工作区范围内，
 *   解决跨显示器分辨率变化后窗口超界的问题
 * - 最大化状态单独记忆（恢复时先设尺寸再 maximize，保证后续还原行为正确）
 */
import { LogicalPosition, LogicalSize } from '@tauri-apps/api/dpi';
import {
  availableMonitors,
  currentMonitor,
  primaryMonitor,
  type Monitor,
  type Window,
} from '@tauri-apps/api/window';

/** 保存的窗口状态（全部为逻辑像素） */
interface WindowState {
  x: number;
  y: number;
  w: number;
  h: number;
  /** 保存时窗口所在显示器的 scaleFactor（用于与监视器匹配） */
  scaleFactor: number;
  maximized: boolean;
  /** 保存时所在显示器（逻辑坐标与逻辑尺寸），恢复时用它匹配目标屏幕 */
  monitor: { x: number; y: number; w: number; h: number; scaleFactor: number } | null;
}

const STATE_PREFIX = 'termax_window_state_';
const MIN_W = 640;
const MIN_H = 400;

const stateKey = (label: string) => `${STATE_PREFIX}${label}`;

/** Monitor 的物理值 → 逻辑值（时间点独立换算，避免绝对坐标跨 DPI 失配） */
function monitorLogical(m: Monitor) {
  return {
    x: m.position.x / m.scaleFactor,
    y: m.position.y / m.scaleFactor,
    w: m.size.width / m.scaleFactor,
    h: m.size.height / m.scaleFactor,
    scaleFactor: m.scaleFactor,
  };
}

/** 从 localStorage 读取窗口状态（缺失/损坏返回 null） */
function readState(win: Window): WindowState | null {
  const raw = localStorage.getItem(stateKey(win.label));
  if (!raw) return null;
  try {
    const s = JSON.parse(raw) as WindowState;
    if (!s.w || !s.h) return null;
    return s;
  } catch {
    return null;
  }
}

/**
 * 恢复窗口状态。应在 win.show() 之前调用，避免用户看到尺寸跳变。
 * 找不到匹配显示器时回退主屏；位置失效时居中目标屏。
 */
export async function restoreWindowState(win: Window): Promise<void> {
  const s = readState(win);
  if (!s) return;

  // 匹配保存时所在显示器（按逻辑尺寸近似匹配），找不到回退主屏
  let target: Monitor | null = null;
  if (s.monitor) {
    const saved = s.monitor;
    const monitors = await availableMonitors().catch(() => [] as Monitor[]);
    target = monitors.find((m) => {
      const lm = monitorLogical(m);
      return Math.abs(lm.w - saved.w) <= 1 && Math.abs(lm.h - saved.h) <= 1;
    }) ?? null;
  }
  const mon = target ?? (await primaryMonitor().catch(() => null));

  if (!mon) {
    // 极端情况：查不到显示器，仅保证最小合理尺寸
    await win.setSize(new LogicalSize(Math.max(MIN_W, s.w), Math.max(MIN_H, s.h)));
    return;
  }

  const lw = mon.size.width / mon.scaleFactor;
  const lh = mon.size.height / mon.scaleFactor;
  const mX = mon.position.x / mon.scaleFactor;
  const mY = mon.position.y / mon.scaleFactor;

  // 目标尺寸：不低于最小限制，且不超出目标屏（含任务栏的区域用屏幕高度保守钳制）
  const w = Math.round(Math.max(MIN_W, Math.min(s.w, lw)));
  const h = Math.round(Math.max(MIN_H, Math.min(s.h, lh)));

  if (s.maximized) {
    // 最大化状态：先定尺寸再最大化（Tauri 在隐藏窗口上的 maximize 需要有效尺寸）
    await win.setSize(new LogicalSize(w, h));
    await win.maximize();
    return;
  }

  // 位置：保存的位置仍在目标屏范围内则复用，否则居中于目标屏
  let x = Math.round(s.x);
  let y = Math.round(s.y);
  const isInScreen = x >= mX && y >= mY && x + w <= mX + lw && y + h <= mY + lh;
  if (!isInScreen) {
    x = Math.round(mX + (lw - w) / 2);
    y = Math.round(mY + (lh - h) / 2);
  }

  await win.setSize(new LogicalSize(w, h));
  await win.setPosition(new LogicalPosition(x, y));
}

/**
 * 保存当前窗口状态到 localStorage。
 * 调用方负责 debounce（onResized/onMoved 触发频繁）。
 */
export async function saveWindowState(win: Window): Promise<void> {
  try {
    const scale = await win.scaleFactor();
    const pos = await win.outerPosition();
    const size = await win.outerSize();
    const maximized = await win.isMaximized();
    const mon = await currentMonitor();

    const state: WindowState = {
      x: Math.round(pos.x / scale),
      y: Math.round(pos.y / scale),
      w: Math.round(size.width / scale),
      h: Math.round(size.height / scale),
      scaleFactor: scale,
      maximized,
      monitor: mon ? { ...monitorLogical(mon) } : null,
    };
    localStorage.setItem(stateKey(win.label), JSON.stringify(state));
  } catch {
    // 保存失败静默忽略（窗口可能在关闭流程中，localStorage 或窗口 API 不可用）
  }
}
