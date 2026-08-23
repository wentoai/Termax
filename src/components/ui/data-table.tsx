import React, { useState, useCallback, useMemo } from "react"
import {
  useTable,
  tableFeatures,
  createSortedRowModel,
  rowSortingFeature,
  columnSizingFeature,
  columnResizingFeature,
  type ColumnDef,
  type RowData,
  type SortingState,
  type ColumnSizingState,
  flexRender,
} from "@tanstack/react-table"
import { Icon } from "@iconify/react"
import { cn } from "@/lib/utils"
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
} from "./table"

/* ═══ v9 功能注册：排序 + 列宽（SftpFileList 共用的固定特征集） ═══ */

const features = tableFeatures({
  rowSortingFeature,
  sortedRowModel: createSortedRowModel(),
  columnSizingFeature,
  columnResizingFeature,
})

/** DataTable 固定特征类型（供外部 ColumnDef 泛型引用） */
export type AppTableFeatures = typeof features

/* ═══ 扩展列定义：附加 UI 元信息 ═══ */

export interface DataTableColumnMeta {
  headerClassName?: string
  cellClassName?: string
}

/* ═══ Props ═══ */

export interface DataTableProps<TData extends RowData> {
  columns: ColumnDef<AppTableFeatures, TData, unknown>[] & { meta?: DataTableColumnMeta }
  data: TData[]
  /** 行唯一键 */
  getRowId: (row: TData) => string
  /** 排序状态（外部受控） */
  sorting?: { key: string; asc: boolean }
  onSortingChange?: (key: string, asc: boolean) => void
  /** 列宽状态（外部受控，key → px） */
  columnWidths?: Record<string, number>
  onColumnWidthsChange?: (widths: Record<string, number>) => void
  /** 行交互 */
  onRowClick?: (row: TData) => void
  onRowDoubleClick?: (row: TData) => void
  onRowContextMenu?: (e: React.MouseEvent, row: TData | undefined) => void
  /** 状态 */
  loading?: boolean
  loadingRowCount?: number
  emptyText?: string
  error?: string | null
  /** 额外行（插入到 data 前面） */
  prependRows?: TData[]
}

/* ═══ 骨架行 ═══ */

function SkeletonRow({ cols }: { cols: number }) {
  return (
    <TableRow>
      {Array.from({ length: cols }).map((_, i) => (
        <TableCell key={i}>
          <div className="h-4 w-full rounded-(--tx-radius-sm) bg-(--tx-bg-hover) animate-pulse" />
        </TableCell>
      ))}
    </TableRow>
  )
}

/* ═══ 行组件（memo）：父级重渲染时整行短路，防止列表闪烁 ═══ */

interface RowViewProps<TData extends RowData> {
  row: import("@tanstack/react-table").Row<AppTableFeatures, TData>
  isPrepend?: boolean
  onRowClick?: (row: TData) => void
  onRowDoubleClick?: (row: TData) => void
}

function RowViewInner<TData extends RowData>({
  row, isPrepend = false, onRowClick, onRowDoubleClick,
}: RowViewProps<TData>) {
  return (
    <TableRow
      data-row-id={row.id}
      className={cn(
        !isPrepend && onRowClick && "cursor-pointer",
        isPrepend && "border-b border-(--tx-border-light)"
      )}
      onClick={() => { if (!isPrepend) onRowClick?.(row.original); }}
      onDoubleClick={() => { if (!isPrepend) onRowDoubleClick?.(row.original); }}
    >
      {row.getAllCells().map((cell) => {
        const meta = (cell.column.columnDef.meta || {}) as DataTableColumnMeta
        return (
          <TableCell
            key={cell.id}
            className={meta.cellClassName}
            style={{ width: cell.column.getSize() }}
          >
            {flexRender(cell.column.columnDef.cell, cell.getContext())}
          </TableCell>
        )
      })}
    </TableRow>
  )
}

const RowView = React.memo(RowViewInner) as <TData extends RowData>(props: RowViewProps<TData>) => React.JSX.Element

/* ═══ 组件 ═══ */

export function DataTable<TData extends RowData>({
  columns: rawColumns,
  data,
  getRowId,
  sorting: externalSorting,
  onSortingChange,
  columnWidths: externalWidths,
  onColumnWidthsChange,
  onRowClick,
  onRowDoubleClick,
  onRowContextMenu,
  loading = false,
  loadingRowCount = 8,
  emptyText = "暂无数据",
  error,
  prependRows,
}: DataTableProps<TData>) {
  // CPU 关键：所有 state 需保持引用稳定 ——
  // v9 table_publishExternalState 的 sync compare 是引用相等，
  // 若每次 render 新建 sorting/columnSizing 引用，会反复写入 baseAtoms，
  // 触发列尺寸重算与行模型重排（整表闪烁）。此处的 useMemo 防止该路径。
  const [internalSorting, setInternalSorting] = useState<SortingState>(() => {
    if (externalSorting) return [{ id: externalSorting.key, desc: !externalSorting.asc }]
    return []
  })
  const sorting = useMemo<SortingState>(
    () => (externalSorting ? [{ id: externalSorting.key, desc: !externalSorting.asc }] : internalSorting),
    // 只用 primitive 依赖：外部传入的 sorting 对象大概率每次 render 新建，
    // 引用依赖会让受控排序下 memo 失效，重新走 baseAtoms 写入路径
    [externalSorting?.key, externalSorting?.asc, internalSorting],
  )

  const [internalSizing, setInternalSizing] = useState<ColumnSizingState>(() => {
    if (externalWidths) {
      return { ...externalWidths }
    }
    return {}
  })
  const columnSizing = useMemo<ColumnSizingState>(
    () => (externalWidths ? { ...externalWidths } : internalSizing),
    [externalWidths, internalSizing],
  )

  const tableState = useMemo(
    () => ({ sorting, columnSizing }),
    [sorting, columnSizing],
  )

  // 合并 prepend 行
  const resolvedData = React.useMemo(() => {
    if (!prependRows?.length) return data
    return [...prependRows, ...data]
  }, [data, prependRows])

  const columns = React.useMemo(
    () => rawColumns as ColumnDef<AppTableFeatures, TData, unknown>[],
    [rawColumns],
  )

  const table = useTable({
    features,
    data: resolvedData,
    columns,
    getRowId,
    state: tableState,
    onSortingChange: (updater) => {
      const next = typeof updater === "function" ? updater(sorting) : updater
      if (onSortingChange) {
        const col = next[0]
        if (col) onSortingChange(col.id, !col.desc)
      } else {
        setInternalSorting(next)
      }
    },
    onColumnSizingChange: (updater) => {
      const next = typeof updater === "function" ? updater(columnSizing) : updater
      if (onColumnWidthsChange) {
        const record: Record<string, number> = {}
        for (const [k, v] of Object.entries(next)) record[k] = v as number
        onColumnWidthsChange(record)
      } else {
        setInternalSizing(next)
      }
    },
    enableColumnResizing: true,
    columnResizeMode: "onChange",
    enableSorting: true,
    enableMultiSort: false,
    manualSorting: !!externalSorting,
  })

  const onContextMenu = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault()
      if (!onRowContextMenu) return
      // 检查是否在行上
      const target = e.target as HTMLElement
      const rowEl = target.closest("tr[data-row-id]") as HTMLElement | null
      if (rowEl) {
        const id = rowEl.dataset.rowId
        // 跳过 prepend 行
        if (id && !prependRows?.some((r) => getRowId(r) === id)) {
          const row = data.find((r) => getRowId(r) === id)
          if (row) onRowContextMenu(e, row)
          return
        }
      }
      // 点击在空白区域 → 传递 isBlank
      onRowContextMenu(e, undefined)
    },
    [data, getRowId, onRowContextMenu, prependRows]
  )

  return (
    <div className="w-full h-full" onContextMenu={onContextMenu}>
      <Table>
        <TableHeader className="sticky top-0 z-10">
          {table.getHeaderGroups().map((headerGroup) => (
            <TableRow
              key={headerGroup.id}
              className="hover:bg-transparent [&>th]:bg-(--tx-bg-elevated) [&>th]:transition-colors [&>th:hover]:bg-(--tx-bg-hover) [&>th:first-child]:rounded-l-md [&>th:last-child]:rounded-r-md"
            >
              {headerGroup.headers.map((header) => {
                const canSort = header.column.getCanSort()
                const sorted = header.column.getIsSorted()
                const meta = (header.column.columnDef.meta || {}) as DataTableColumnMeta
                return (
                  <TableHead
                    key={header.id}
                    className={cn(
                      canSort && "cursor-pointer",
                      meta.headerClassName
                    )}
                    style={{ width: header.getSize(), position: "relative" }}
                    onClick={canSort ? header.column.getToggleSortingHandler() : undefined}
                  >
                    <div className="flex items-center gap-1">
                      <span className="truncate">
                        {flexRender(header.column.columnDef.header, header.getContext())}
                      </span>
                      {sorted && (
                        <Icon
                          icon={sorted === "asc" ? "solar:alt-arrow-up-linear" : "solar:alt-arrow-down-linear"}
                          width={10} height={10} color="var(--tx-accent-default)"
                          className="shrink-0"
                        />
                      )}
                    </div>
                    {header.column.getCanResize() && (
                      <div
                        onMouseDown={header.getResizeHandler()}
                        onTouchStart={header.getResizeHandler()}
                        className="absolute right-0 top-0 bottom-0 w-1 cursor-col-resize hover:bg-(--tx-accent-default) z-10"
                      />
                    )}
                  </TableHead>
                )
              })}
            </TableRow>
          ))}
        </TableHeader>
        <TableBody>
          {loading && data.length === 0
            ? Array.from({ length: loadingRowCount }).map((_, i) => (
                <SkeletonRow key={i} cols={columns.length} />
              ))
            : error
            ? (
                <TableRow>
                  <TableCell colSpan={columns.length} className="h-24 text-center text-(--tx-red) text-xs">
                    {error}
                  </TableCell>
                </TableRow>
              )
            : resolvedData.length === 0
            ? (
                <TableRow>
                  <TableCell colSpan={columns.length} className="h-24 text-center text-(--tx-text-tertiary) text-xs">
                    {emptyText}
                  </TableCell>
                </TableRow>
              )
            : table.getRowModel().rows.map((row) => {
                const isPrepend = prependRows?.some((r) => getRowId(r) === row.id)
                return (
                  <RowView
                    key={row.id}
                    row={row}
                    isPrepend={isPrepend}
                    onRowClick={onRowClick}
                    onRowDoubleClick={onRowDoubleClick}
                  />
                )
              })}
        </TableBody>
      </Table>
    </div>
  )
}
