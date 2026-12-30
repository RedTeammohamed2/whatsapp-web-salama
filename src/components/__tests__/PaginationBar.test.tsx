import { render, screen, fireEvent } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { PaginationBar } from '../PaginationBar';

describe('PaginationBar', () => {
  it('renders Arabic range text and disables previous buttons on page 1', () => {
    const onPageChange = vi.fn();
    render(
      <PaginationBar
        page={1}
        pageSize={10}
        totalItems={32}
        totalPages={4}
        onPageChange={onPageChange}
      />
    );

    expect(screen.getByText('عرض 1–10 من 32')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'السابق' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'التالي' })).toBeEnabled();
  });

  it('calls onPageChange(2) when clicking Next', () => {
    const onPageChange = vi.fn();
    render(
      <PaginationBar
        page={1}
        pageSize={10}
        totalItems={32}
        totalPages={4}
        onPageChange={onPageChange}
      />
    );

    fireEvent.click(screen.getByRole('button', { name: 'التالي' }));
    expect(onPageChange).toHaveBeenCalledWith(2);
  });

  it('calls onPageSizeChange when selecting a new page size', () => {
    const onPageSizeChange = vi.fn();
    render(
      <PaginationBar
        page={1}
        pageSize={10}
        totalItems={32}
        totalPages={4}
        onPageChange={vi.fn()}
        onPageSizeChange={onPageSizeChange}
      />
    );

    fireEvent.change(screen.getByLabelText('عدد العناصر في الصفحة'), {
      target: { value: '20' },
    });
    expect(onPageSizeChange).toHaveBeenCalledWith(20);
  });
});
