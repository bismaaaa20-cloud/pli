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

    pub fn scrub(input: &str) -> ScrubReport {
        let mut output = String::with_capacity(input.len());
        let mut redactions = 0usize;
        for line in input.lines() {
            let trimmed = line.trim_start();
            let separator = line.find('=').or_else(|| line.find(':'));
            let mut redacted_line = line.to_string();

            if let Some(index) = separator {
                let key = trimmed.split(['=', ':']).next().unwrap_or("");
                let value = &line[index + 1..];
                if Self::secret_key(key) && !value.trim().is_empty() {
                    redacted_line = format!("{}{} [REDACTED]", &line[..=index], "");
                    redactions += 1;
                }
            } else if trimmed.to_ascii_lowercase().starts_with("authorization: bearer ") {
                let prefix_len = line.to_ascii_lowercase().find("bearer ").unwrap_or(line.len());
                redacted_line = format!("{}[REDACTED]", &line[..prefix_len + 7]);
                redactions += 1;
            }

            output.push_str(&redacted_line);
            output.push('\n');
        }

        ScrubReport {
            text: output,
            redactions,
            warnings: vec![
                "Heuristic detector: false positives and false negatives are possible.".to_string(),
                "Review output before external transmission; this does not guarantee complete PII removal.".to_string(),
            ],
        }
    }
}
