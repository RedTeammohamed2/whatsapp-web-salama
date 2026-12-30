use crate::models::AppSettings;
use crate::utils::jid_to_e164;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilterDecision {
    Ignore,
    OwnerCommand,
    ProcessCustomer,
}

#[derive(Debug, Clone)]
pub struct IncomingFilterInput<'a> {
    pub sender_jid: &'a str,
    pub is_group: bool,
    pub from_me: bool,
    pub text: &'a str,
    pub contact_filter_mode: &'a str,
}

/// Evaluates whether an incoming WhatsApp message should be ignored, parsed as an owner command, or processed.
pub fn evaluate_message(input: &IncomingFilterInput<'_>, settings: &AppSettings) -> FilterDecision {
    if input.sender_jid == "status@broadcast" || input.text.trim().is_empty() {
        return FilterDecision::Ignore;
    }

    let sender_e164 = jid_to_e164(input.sender_jid);

    // Owner quick-reply command check runs BEFORE self/from_me ignore when target phone is configured.
    if !settings.target_summary_phone.trim().is_empty() {
        if let Some(ref sender_phone) = sender_e164 {
            if sender_phone == &settings.target_summary_phone && !input.is_group {
                return FilterDecision::OwnerCommand;
            }
        }
    }

    // Strict anti-loop exclusion for bot/self outbound echoes.
    if input.from_me {
        return FilterDecision::Ignore;
    }

    if input.is_group && settings.ignore_groups {
        return FilterDecision::Ignore;
    }

    if input.contact_filter_mode == "BLACKLIST" {
        return FilterDecision::Ignore;
    }

    if settings.filter_policy == "whitelist_only" && input.contact_filter_mode != "WHITELIST" {
        return FilterDecision::Ignore;
    }

    FilterDecision::ProcessCustomer
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_settings() -> AppSettings {
        AppSettings {
            target_summary_phone: "+201099999999".into(),
            ignore_groups: true,
            filter_policy: "default_allow".into(),
            ..AppSettings::default()
        }
    }

    #[test]
    fn test_ignores_groups_status_and_from_me() {
        let s = default_settings();
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "status@broadcast",
                    is_group: false,
                    from_me: false,
                    text: "hi",
                    contact_filter_mode: "DEFAULT",
                },
                &s
            ),
            FilterDecision::Ignore
        );
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "120363000@g.us",
                    is_group: true,
                    from_me: false,
                    text: "hello",
                    contact_filter_mode: "DEFAULT",
                },
                &s
            ),
            FilterDecision::Ignore
        );
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "201011111111@s.whatsapp.net",
                    is_group: false,
                    from_me: true,
                    text: "echo",
                    contact_filter_mode: "DEFAULT",
                },
                &s
            ),
            FilterDecision::Ignore
        );
    }

    #[test]
    fn test_routes_owner_phone_as_command() {
        let s = default_settings();
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "201099999999@s.whatsapp.net",
                    is_group: false,
                    from_me: false,
                    text: "موافق",
                    contact_filter_mode: "DEFAULT",
                },
                &s
            ),
            FilterDecision::OwnerCommand
        );
    }

    #[test]
    fn test_enforces_whitelist_and_blacklist() {
        let mut s = default_settings();
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "201022222222@s.whatsapp.net",
                    is_group: false,
                    from_me: false,
                    text: "hi",
                    contact_filter_mode: "BLACKLIST",
                },
                &s
            ),
            FilterDecision::Ignore
        );

        s.filter_policy = "whitelist_only".into();
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "201022222222@s.whatsapp.net",
                    is_group: false,
                    from_me: false,
                    text: "hi",
                    contact_filter_mode: "DEFAULT",
                },
                &s
            ),
            FilterDecision::Ignore
        );
        assert_eq!(
            evaluate_message(
                &IncomingFilterInput {
                    sender_jid: "201022222222@s.whatsapp.net",
                    is_group: false,
                    from_me: false,
                    text: "hi",
                    contact_filter_mode: "WHITELIST",
                },
                &s
            ),
            FilterDecision::ProcessCustomer
        );
    }
}
