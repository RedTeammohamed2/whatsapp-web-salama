import { z } from 'zod';

const e164Regex = /^\+[1-9][0-9]{7,14}$/;

export const settingsSchema = z.object({
  aiProvider: z.enum(['gemini', 'openai', 'deepseek']),
  geminiModel: z.string().trim().min(1, 'أدخل اسم موديل Gemini'),
  openaiModel: z.string().trim().min(1, 'أدخل اسم موديل OpenAI'),
  deepseekModel: z.string().trim().min(1, 'أدخل اسم موديل DeepSeek'),
  targetSummaryPhone: z
    .string()
    .trim()
    .refine(
      (val) => val === '' || e164Regex.test(val.replace(/\s+/g, '')),
      'أدخل رقم واتساب بالصيغة الدولية الصحيحة (مثال: +201098765412)'
    ),
  debounceWindowSecs: z
    .number()
    .int()
    .min(3, 'الحد الأدنى لتجميع الرسائل 3 ثوانٍ')
    .max(60, 'الحد الأقصى لتجميع الرسائل 60 ثانية'),
  ignoreGroups: z.boolean(),
  filterPolicy: z.enum(['default_allow', 'whitelist_only']),
  confirmBeforeSend: z.boolean(),
  theme: z.enum(['dark', 'light']),
});

export type SettingsFormValues = z.infer<typeof settingsSchema>;
