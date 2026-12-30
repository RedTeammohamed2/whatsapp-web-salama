import { describe, expect, it } from 'vitest';
import { settingsSchema } from '../settingsSchema';

describe('settingsSchema', () => {
  const validBase = {
    aiProvider: 'gemini' as const,
    geminiModel: 'gemini-2.5-flash',
    openaiModel: 'gpt-4o-mini',
    deepseekModel: 'deepseek-chat',
    targetSummaryPhone: '+201098765412',
    debounceWindowSecs: 12,
    ignoreGroups: true,
    filterPolicy: 'default_allow' as const,
    confirmBeforeSend: true,
    theme: 'dark' as const,
  };

  it('accepts valid E.164 phone and debounce bounds', () => {
    const res = settingsSchema.safeParse(validBase);
    expect(res.success).toBe(true);
  });

  it('allows empty targetSummaryPhone before initial setup', () => {
    const res = settingsSchema.safeParse({ ...validBase, targetSummaryPhone: '' });
    expect(res.success).toBe(true);
  });

  it('rejects invalid phone number with Arabic message', () => {
    const res = settingsSchema.safeParse({ ...validBase, targetSummaryPhone: '01098' });
    expect(res.success).toBe(false);
    if (!res.success) {
      expect(res.error.issues[0]?.message).toMatch(/رقم|دولي/);
    }
  });

  it('rejects debounce outside 3..=60 seconds', () => {
    expect(
      settingsSchema.safeParse({ ...validBase, debounceWindowSecs: 1 }).success
    ).toBe(false);
    expect(
      settingsSchema.safeParse({ ...validBase, debounceWindowSecs: 120 }).success
    ).toBe(false);
  });
});
