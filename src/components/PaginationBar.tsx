import { ChevronLeft16Regular, ChevronRight16Regular } from '@fluentui/react-icons';

interface PaginationBarProps {
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  onPageChange: (page: number) => void;
  onPageSizeChange?: (pageSize: number) => void;
  compact?: boolean;
}

export function PaginationBar({
  page,
  pageSize,
  totalItems,
  totalPages,
  onPageChange,
  onPageSizeChange,
  compact = false,
}: PaginationBarProps) {
  const safeTotalPages = Math.max(1, totalPages);
  const start = totalItems === 0 ? 0 : (page - 1) * pageSize + 1;
  const end = Math.min(page * pageSize, totalItems);

  return (
    <nav
      aria-label="التنقل بين الصفحات"
      className={`flex items-center justify-between gap-2 border-t border-[var(--border-stroke)] bg-[var(--bg-surface)] text-xs text-[var(--text-secondary)] ${
        compact ? 'px-3 py-2' : 'px-4 py-2.5'
      }`}
    >
      <span className="tabular-nums whitespace-nowrap">
        عرض {start}–{end} من {totalItems}
      </span>

      <div className="flex items-center gap-1.5">
        {onPageSizeChange && !compact && (
          <select
            aria-label="عدد العناصر في الصفحة"
            value={pageSize}
            onChange={(e) => onPageSizeChange(Number(e.target.value))}
            className="me-2 rounded-md border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-2 py-1 text-xs text-[var(--text-primary)] outline-none"
          >
            <option value={10}>10</option>
            <option value={20}>20</option>
            <option value={50}>50</option>
          </select>
        )}

        <button
          type="button"
          aria-label="السابق"
          disabled={page <= 1}
          onClick={() => onPageChange(page - 1)}
          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-stroke)] bg-[var(--bg-subtle)] text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:cursor-not-allowed disabled:opacity-40"
        >
          <ChevronRight16Regular />
        </button>

        <span className="tabular-nums px-1.5 text-[var(--text-primary)]">
          {page} / {safeTotalPages}
        </span>

        <button
          type="button"
          aria-label="التالي"
          disabled={page >= safeTotalPages}
          onClick={() => onPageChange(page + 1)}
          className="flex h-7 w-7 cursor-pointer items-center justify-center rounded-md border border-[var(--border-stroke)] bg-[var(--bg-subtle)] text-[var(--text-primary)] transition-colors hover:bg-[var(--bg-hover)] disabled:cursor-not-allowed disabled:opacity-40"
        >
          <ChevronLeft16Regular />
        </button>
      </div>
    </nav>
  );
}
