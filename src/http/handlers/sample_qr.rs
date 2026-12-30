// Both legacy and new labels are looked up by the entire stored code.
pub(super) fn valid(qr: &str, prefix: &str) -> bool {
    let Some(raw) = qr.strip_prefix(prefix) else {
        return false;
    };
    let id = match raw.split_once('-') {
        Some((id, token))
            if token.len() == 32
                && token
                    .bytes()
                    .all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F')) =>
        {
            id
        }
        Some(_) => return false,
        None => raw,
    };
    id.parse::<i64>()
        .is_ok_and(|n| n > 0 && n.to_string() == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accept_canonical_sample_labels_for_the_requested_role() {
        for prefix in ["QA-", "OTK-"] {
            for raw in ["7", "7-23EA1782B7084B41942AD03668677177"] {
                assert!(valid(&format!("{prefix}{raw}"), prefix));
            }
            for raw in [
                "0",
                "+7",
                "07",
                "7-",
                "7-ABC",
                "7-23EA1782B7084B41942AD0366867717X",
            ] {
                assert!(!valid(&format!("{prefix}{raw}"), prefix));
            }
        }
        assert!(!valid("OTK-7", "QA-"));
        assert!(!valid("QA-7", "OTK-"));
    }
}
