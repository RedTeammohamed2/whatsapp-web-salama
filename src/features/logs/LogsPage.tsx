import { useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import { PaginationBar } from '../../components/PaginationBar';
import { tauriApi } from '../../services/tauriApi';

const levelStyle: Record<string, string> = {
  INFO: 'bg-emerald-500/12 text-[var(--accent-primary)]',
  WARN: 'bg-[var(--accent-warning-bg)] text-[var(--accent-warning)]',
  ERROR: 'bg-[var(--accent-danger-bg)] text-[var(--accent-danger)]',
};

function formatDate(unixSec: number): string {
  return new Date(unixSec * 1000).toLocaleString('ar-EG', {
    dateStyle: 'short',
    timeStyle: 'short',
  });
}

export function LogsPage() {
  const [page, setPage] = useState(1);
  const [pageSize, setPageSize] = useState(10);
  const [level, setLevel] = useState<string>('');

  const logsQuery = useQuery({
    queryKey: ['logs', page, pageSize, level],
    queryFn: () =>
      tauriApi.listAuditLogs({ page, pageSize }, level || null),
  });

  return (
    <div className="flex h-full flex-1 flex-col overflow-hidden bg-[var(--bg-mica)]">
      <header className="flex items-center justify-between border-b border-[var(--border-stroke)] bg-[var(--bg-surface)] px-6 py-3.5">
        <div>
          <h1 className="m-0 text-lg font-semibold text-[var(--text-primary)]">
            سجل العمليات
          </h1>
          <p className="m-0 mt-0.5 text-xs text-[var(--text-secondary)]">
            متابعة التلخيصات والردود المعتمدة والأخطاء بشكل مرقّم.
          </p>
        </div>

        <select
          aria-label="تصفية حسب المستوى"
          value={level}
          onChange={(e) => {
            setLevel(e.target.value);
            setPage(1);
          }}
          className="rounded-lg border border-[var(--border-stroke)] bg-[var(--bg-subtle)] px-3 py-1.5 text-xs text-[var(--text-primary)] outline-none"
        >
          <option value="">كل المستويات</option>
          <option value="INFO">معلومات (INFO)</option>
          <option value="WARN">تحذيرات (WARN)</option>
          <option value="ERROR">أخطاء (ERROR)</option>
        </select>
      </header>

      <div className="flex-1 overflow-y-auto p-5">
        <div className="overflow-hidden rounded-xl border border-[var(--border-stroke)] bg-[var(--bg-surface)]">
          <table className="w-full border-collapse text-start text-xs">
            <thead>
              <tr className="border-b border-[var(--border-stroke)] bg-[var(--bg-subtle)] text-[var(--text-secondary)]">
                <th className="px-4 py-2.5 text-start font-medium">الوقت</th>
                <th className="px-4 py-2.5 text-start font-medium">المستوى</th>
                <th className="px-4 py-2.5 text-start font-medium">الوحدة</th>
                <th className="px-4 py-2.5 text-start font-medium">التفاصيل</th>
              </tr>
            </thead>
            <tbody>
              {logsQuery.data?.items.map((row) => (
                <tr
                  key={row.id}
                  className="border-b border-[var(--border-stroke)] last:border-none hover:bg-[var(--bg-subtle)]/50"
                >
                  <td className="tabular-nums whitespace-nowrap px-4 py-2.5 text-[var(--text-secondary)]">
                    {formatDate(row.createdAt)}
                  </td>
                  <td className="px-4 py-2.5">
                    <span
                      className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${
                        levelStyle[row.level] ?? ''
                      }`}
                    >
                      {row.level}
                    </span>
                  </td>
                  <td className="px-4 py-2.5 text-[var(--text-secondary)]">
                    {row.module}
                  </td>
                  <td className="px-4 py-2.5 text-[var(--text-primary)]">
                    {row.message}
                  </td>
                </tr>
              ))}
              {!logsQuery.isLoading && (logsQuery.data?.items.length ?? 0) === 0 && (
                <tr>
                  <td
                    colSpan={4}
                    className="px-4 py-10 text-center text-[var(--text-muted)]"
                  >
                    لا توجد سجلات حتى الآن.
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>

      <PaginationBar
        page={logsQuery.data?.page ?? page}
        pageSize={logsQuery.data?.pageSize ?? pageSize}
        totalItems={logsQuery.data?.totalItems ?? 0}
        totalPages={logsQuery.data?.totalPages ?? 1}
        onPageChange={setPage}
        onPageSizeChange={(next) => {
          setPageSize(next);
          setPage(1);
        }}
      />
    </div>
  );
}
