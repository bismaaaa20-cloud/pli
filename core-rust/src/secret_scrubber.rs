#[derive(Debug, Clone)]
pub struct ScrubReport {
    pub text: String,
    pub redactions: usize,
    pub warnings: Vec<String>,
}

pub struct SecretScrubber;

impl SecretScrubber {
    fn secret_key(key: &str) -> bool {
        let key = key.to_ascii_lowercase();
        ["api_key", "apikey", "api-token", "api_token", "token", "secret",
         "password", "passwd", "private_key", "client_secret", "access_key"]
            .iter().any(|needle| key.contains(needle))
    }

    fn looks_like_email(token: &str) -> bool {
        let cleaned = token.trim_matches(|c: char| matches!(c, '<' | '>' | '(' | ')' | '[' | ']' | ',' | ';' | '"' | '\''));
        match cleaned.split_once('@') {
            Some((local, domain)) => !local.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.'),
            None => false,
        }
    }

    fn redact_emails(line: &str) -> (String, usize) {
        let mut output = String::with_capacity(line.len());
        let mut count = 0usize;
        let mut first = 0usize;
        for (index, ch) in line.char_indices() {
            if ch.is_whitespace() {
                let token = &line[first..index];
                if Self::looks_like_email(token) {
                    let leading = token.len() - token.trim_start_matches(|c: char| matches!(c, '<' | '(' | '[' | '"' )).len();
                    let trailing = token.len() - token.trim_end_matches(|c: char| matches!(c, '>' | ')' | ']' | ',' | ';' | '"' )).len();
                    output.push_str(&token[..leading]);
                    output.push_str("[REDACTED_EMAIL]");
                    if trailing > 0 { output.push_str(&token[token.len()-trailing..]); }
                    count += 1;
                } else {
                    output.push_str(token);
                }
                output.push(ch);
                first = index + ch.len_utf8();
            }
        }
        let token = &line[first..];
        if Self::looks_like_email(token) {
            let leading = token.len() - token.trim_start_matches(|c: char| matches!(c, '<' | '(' | '[' | '"' )).len();
            let trailing = token.len() - token.trim_end_matches(|c: char| matches!(c, '>' | ')' | ']' | ',' | ';' | '"' )).len();
            output.push_str(&token[..leading]);
            output.push_str("[REDACTED_EMAIL]");
            if trailing > 0 { output.push_str(&token[token.len()-trailing..]); }
            count += 1;
        } else {
            output.push_str(token);
        }
        (output, count)
    }

    pub fn scrub(input: &str) -> ScrubReport {
        let mut output = String::with_capacity(input.len());
        let mut redactions = 0usize;
        for line in input.lines() {
            let lower = line.to_ascii_lowercase();
            let mut redacted_line = line.to_string();

            if lower.starts_with("authorization: bearer ") {
                let prefix_len = lower.find("bearer ").unwrap_or(line.len()) + 7;
                redacted_line = format!("{}[REDACTED]", &line[..prefix_len]);
                redactions += 1;
            } else if let Some(index) = line.find('=').or_else(|| line.find(':')) {
                let key = line[..index].trim();
                let value = &line[index + 1..];
                if Self::secret_key(key) && !value.trim().is_empty() {
                    redacted_line = format!("{} [REDACTED]", &line[..=index]);
                    redactions += 1;
                }
            }

            if redacted_line == line {
                let (email_scrubbed, count) = Self::redact_emails(line);
                redacted_line = email_scrubbed;
                redactions += count;
            }
            output.push_str(&redacted_line);
            output.push('\n');
        }

        ScrubReport {
            text: output,
            redactions,
            warnings: vec![
                "Heuristic detector: false positives and false negatives are possible.".to_string(),
                "Email detection is partial; phone numbers, names, and all forms of PII are not comprehensively identified.".to_string(),
                "Review output before external transmission; this is not a security guarantee.".to_string(),
            ],
        }
    }
}
