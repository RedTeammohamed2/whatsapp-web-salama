INSERT OR IGNORE INTO system_prompts (id, title, category, prompt_body, tone, is_default, is_active, created_at, updated_at)
VALUES (
    1,
    'ردود عامة احترافية',
    'عام',
    'أنت مساعد عربي محترف وودود يرد على رسائل العملاء باللهجة المصرية المهذبة أو العربية الواضحة.
قواعد الرد:
- كن مختصراً ومباشراً وواضحاً (جملتين إلى 3 جمل).
- لا تخترع أسعاراً أو مواعيد غير مذكورة في الرسالة.
- إذا كان السؤال يحتاج تفصيلاً إضافياً، اطلبه بلباقة.
- اختم بسؤال مساعد أو خطوة تالية واضحة.',
    'احترافي وودود',
    1,
    1,
    strftime('%s', 'now'),
    strftime('%s', 'now')
);

INSERT OR IGNORE INTO app_settings (key, value, updated_at) VALUES
    ('ai_provider', 'gemini', strftime('%s', 'now')),
    ('gemini_model', 'gemini-2.5-flash', strftime('%s', 'now')),
    ('openai_model', 'gpt-4o-mini', strftime('%s', 'now')),
    ('deepseek_model', 'deepseek-chat', strftime('%s', 'now')),
    ('target_summary_phone', '', strftime('%s', 'now')),
    ('debounce_window_secs', '12', strftime('%s', 'now')),
    ('ignore_groups', 'true', strftime('%s', 'now')),
    ('filter_policy', 'default_allow', strftime('%s', 'now')),
    ('confirm_before_send', 'true', strftime('%s', 'now')),
    ('theme', 'dark', strftime('%s', 'now'));
