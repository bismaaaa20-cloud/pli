use crate::{CodeBoostError, Result};

#[derive(Debug, Clone)]
pub struct PackedContext {
    pub text: String,
    pub input_bytes: usize,
    pub output_bytes: usize,
    pub omitted_lines: usize,
}

pub struct ContextPacker;

impl ContextPacker {
    /// Conservative line-aware context selection. This is not a full parser or true zero-copy AST.
    pub fn pack(source: &str, max_bytes: usize, focus_terms: &[String]) -> PackedContext {
        let lines: Vec<&str> = source.lines().collect();
        let mut scores = vec![0u8; lines.len()];

        for (index, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if trimmed.starts_with("use ")
                || trimmed.starts_with("import ")
                || trimmed.starts_with("from ")
                || trimmed.starts_with("#include")
                || trimmed.starts_with("mod ")
            {
                scores[index] = scores[index].max(3);
            }
            if ["fn ", "pub fn ", "def ", "class ", "struct ", "enum ", "interface ", "function "]
                .iter()
                .any(|prefix| trimmed.starts_with(prefix))
            {
                scores[index] = scores[index].max(4);
            }
            if focus_terms.iter().any(|term| !term.is_empty() && line.contains(term)) {
                scores[index] = scores[index].max(5);
                if index > 0 { scores[index - 1] = scores[index - 1].max(2); }
                if index + 1 < lines.len() { scores[index + 1] = scores[index + 1].max(2); }
            }
        }

        let mut selected = vec![false; lines.len()];
        let mut used = 0usize;
        // Priority passes prevent large early blocks from crowding out declarations and focus lines.
        for priority in (1..=5).rev() {
            for index in 0..lines.len() {
                if scores[index] != priority || selected[index] { continue; }
                let cost = lines[index].len().saturating_add(1);
                if used.saturating_add(cost) <= max_bytes {
                    selected[index] = true;
                    used += cost;
                }
            }
        }

        let mut output = String::new();
        let mut omitted = 0usize;
        let mut gap = false;
        for (index, line) in lines.iter().enumerate() {
            if selected[index] {
                if gap {
                    let marker = "// ... omitted unrelated lines ...\n";
                    if output.len() + marker.len() <= max_bytes { output.push_str(marker); }
                    gap = false;
                }
                let cost = line.len().saturating_add(1);
                if output.len().saturating_add(cost) <= max_bytes {
                    output.push_str(line);
                    output.push('\n');
                } else {
                    omitted += 1;
                }
            } else {
                omitted += 1;
                gap = true;
            }
        }

        PackedContext {
            input_bytes: source.len(),
            output_bytes: output.len(),
            text: output,
            omitted_lines: omitted,
        }
    }

    pub fn pack_checked(source: &str, max_bytes: usize, focus_terms: &[String]) -> Result<PackedContext> {
        if max_bytes == 0 {
            return Err(CodeBoostError::new("Context budget must be greater than zero"));
        }
        Ok(Self::pack(source, max_bytes, focus_terms))
    }
}
