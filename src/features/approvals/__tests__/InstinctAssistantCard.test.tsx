import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { describe, expect, it, vi, beforeEach } from 'vitest';
import { InstinctAssistantCard } from '../InstinctAssistantCard';
import type { ApprovalItemView } from '../../../types/api';

vi.mock('../../../components/FluentAlert', () => ({
  confirmSendReply: vi.fn().mockResolvedValue(true),
  confirmRejectDraft: vi.fn().mockResolvedValue(true),
}));

import { confirmSendReply } from '../../../components/FluentAlert';

const sampleItem: ApprovalItemView = {
  id: 1,
  shortCode: '#A104',
  contactId: 10,
  contactName: 'أحمد محمد',
  contactPhone: '+201012345678',
  promptId: 1,
  aiProvider: 'gemini',
  aiModel: 'gemini-2.5-flash',
  sourcePreview: 'السلام عليكم، بكام باقة الشركة؟',
  summaryText: 'العميل يسأل عن سعر باقة الشركة وتفاصيل التفعيل.',
  suggestedReply: 'وعليكم السلام يا أستاذ أحمد! يسعدني توضيح تفاصيل الباقة لحضرتك.',
  finalReply: null,
  summaryWaMsgId: '3EB0SUMMARY',
  status: 'PENDING',
  approvedVia: null,
  errorMessage: null,
  createdAt: 1798660000,
  resolvedAt: null,
};

describe('InstinctAssistantCard', () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it('displays summary, forwarded badge, suggested reply, and handles actions', async () => {
    const onApprove = vi.fn().mockResolvedValue(undefined);
    const onReject = vi.fn().mockResolvedValue(undefined);
    const onEdit = vi.fn();
    const onClarify = vi.fn().mockResolvedValue('العميل مهتم بالسعر النهائي ومدة التنفيذ.');
    const onRegenerate = vi.fn().mockResolvedValue(undefined);

    render(
      <InstinctAssistantCard
        item={sampleItem}
        confirmBeforeSend={true}
        onApprove={onApprove}
        onReject={onReject}
        onEdit={onEdit}
        onClarify={onClarify}
        onRegenerate={onRegenerate}
      />
    );

    expect(screen.getByText(sampleItem.summaryText)).toBeInTheDocument();
    expect(screen.getByText(/تم إرسال الملخص لرقمك/)).toBeInTheDocument();
    expect(screen.getByText(sampleItem.suggestedReply)).toBeInTheDocument();

    fireEvent.click(screen.getByRole('button', { name: /تعديل/ }));
    expect(onEdit).toHaveBeenCalledWith(sampleItem.suggestedReply, sampleItem.id);

    fireEvent.click(screen.getByRole('button', { name: /توضيح أكتر/ }));
    await waitFor(() => {
      expect(onClarify).toHaveBeenCalledWith(sampleItem.id);
      expect(
        screen.getByText('العميل مهتم بالسعر النهائي ومدة التنفيذ.')
      ).toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: /اعتماد وإرسال/ }));
    await waitFor(() => {
      expect(confirmSendReply).toHaveBeenCalledWith(
        sampleItem.contactName,
        sampleItem.contactPhone,
        sampleItem.suggestedReply
      );
      expect(onApprove).toHaveBeenCalledWith(sampleItem.id, sampleItem.suggestedReply);
    });
  });
});
