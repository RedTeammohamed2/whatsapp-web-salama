use once_cell::sync::Lazy;
use regex::Regex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerAction {
    Approve,
    Reject,
    EditAndApprove(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedOwnerCommand {
    pub short_code: Option<String>,
    pub quoted_msg_id: Option<String>,
    pub action: OwnerAction,
}

static SHORT_CODE_PREFIX_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^(#[A-Za-z0-9]{3,6})\s+(.+)$").unwrap());

/// Parses Arabic/numeric quick-reply commands sent from the owner's WhatsApp summary chat.
pub fn parse_owner_command(text: &str, quoted_msg_id: Option<&str>) -> Option<ParsedOwnerCommand> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let (short_code, body) = if let Some(caps) = SHORT_CODE_PREFIX_RE.captures(trimmed) {
        let code = caps.get(1).map(|m| m.as_str().to_uppercase());
        let rest = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");
        (code, rest)
    } else {
        (None, trimmed)
    };

    // Without a quote reference or explicit #CODE, ignore normal freeform chat text.
    if short_code.is_none() && quoted_msg_id.is_none() {
        return None;
    }

    let action = match body {
        "موافق" | "تمام" | "اعتمد" | "ابعت" | "1" | "١" | "ok" | "OK" | "yes" | "YES" => {
            OwnerAction::Approve
        }
        "رفض" | "تجاهل" | "الغاء" | "إلغاء" | "2" | "٢" | "no" | "NO" => OwnerAction::Reject,
        _ => {
            if let Some(rest) = body
                .strip_prefix("تعديل:")
                .or_else(|| body.strip_prefix("تعديل :"))
                .or_else(|| body.strip_prefix("edit:"))
            {
                let edited = rest.trim();
                if edited.is_empty() {
                    return None;
                }
                OwnerAction::EditAndApprove(edited.to_string())
            } else {
                return None;
            }
        }
    };

    Some(ParsedOwnerCommand {
        short_code,
        quoted_msg_id: quoted_msg_id.map(str::to_string),
        action,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parses_quoted_arabic_commands() {
        assert_eq!(
            parse_owner_command("موافق", Some("Q1")),
            Some(ParsedOwnerCommand {
                short_code: None,
                quoted_msg_id: Some("Q1".into()),
                action: OwnerAction::Approve,
            })
        );
        assert_eq!(
            parse_owner_command(" 1 ", Some("Q1")).unwrap().action,
            OwnerAction::Approve
        );
        assert_eq!(
            parse_owner_command("رفض", Some("Q1")).unwrap().action,
            OwnerAction::Reject
        );
        assert_eq!(
            parse_owner_command("2", Some("Q1")).unwrap().action,
            OwnerAction::Reject
        );
        assert_eq!(
            parse_owner_command("تعديل: أهلاً بك السعر 400", Some("Q1"))
                .unwrap()
                .action,
            OwnerAction::EditAndApprove("أهلاً بك السعر 400".into())
        );
    }

    #[test]
    fn test_parses_explicit_short_code_without_quote() {
        let parsed = parse_owner_command("#A104 موافق", None).unwrap();
        assert_eq!(parsed.short_code.as_deref(), Some("#A104"));
        assert_eq!(parsed.action, OwnerAction::Approve);
    }

    #[test]
    fn test_ignores_arbitrary_chat_text() {
        assert_eq!(parse_owner_command("موافق", None), None);
        assert_eq!(parse_owner_command("ازيك يا هندسة", Some("Q1")), None);
        assert_eq!(parse_owner_command("تعديل:   ", Some("Q1")), None);
    }
}
