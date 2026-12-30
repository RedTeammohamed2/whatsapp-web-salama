pub mod phone;
pub mod short_code;

pub use phone::{e164_to_jid, jid_to_contact_identifier, jid_to_e164, normalize_e164};
pub use short_code::generate_short_code;
