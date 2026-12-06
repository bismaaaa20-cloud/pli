#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DependencyEdge {
    pub from: String,
    pub to: String,
    pub kind: String,
}

#[derive(Debug, Clone, Default)]
pub struct DependencyGraph {
    pub nodes: Vec<String>,
    pub edges: Vec<DependencyEdge>,
}

impl DependencyGraph {
    pub fn analyze(files: &[(String, String)]) -> Self {
        let nodes: Vec<String> = files.iter().map(|(path, _)| path.clone()).collect();
        let mut edges = Vec::new();

        for (path, source) in files {
            for line in source.lines() {
                let trimmed = line.trim();
                let parsed = if trimmed.starts_with("import ") && trimmed.contains(" from ") {
                    let spec = trimmed.rsplit(" from ").next().unwrap_or("")
                        .trim_matches(|c| c == '\'' || c == '"' || c == ';');
                    Some((spec, "javascript"))
                } else if let Some(rest) = trimmed.strip_prefix("from ") {
                    Some((rest.split_whitespace().next().unwrap_or("").trim_end_matches('.'), "python"))
                } else if let Some(rest) = trimmed.strip_prefix("import ") {
                    Some((rest.split_whitespace().next().unwrap_or("").trim_end_matches(','), "python"))
                } else if let Some(rest) = trimmed.strip_prefix("use crate::") {
                    Some((rest.split(|c| c == ':' || c == ';' || c == '{').next().unwrap_or(""), "rust"))
                } else if let Some(rest) = trimmed.strip_prefix("mod ") {
                    Some((rest.trim_end_matches(';'), "rust"))
                } else if let Some(pos) = trimmed.find("require(") {
                    let tail = trimmed[pos + 8..].trim();
                    let specifier = tail.split(')').next().unwrap_or("")
                        .trim_matches(|c: char| c == '\'' || c == '"' || c.is_whitespace());
                    Some((specifier, "javascript"))
                } else {
                    None
                };

                let Some((specifier, kind)) = parsed else { continue; };
                if specifier.is_empty() { continue; }
                if let Some(target) = Self::resolve(specifier, kind, &nodes) {
                    edges.push(DependencyEdge {
                        from: path.clone(),
                        to: target,
                        kind: kind.to_string(),
                    });
                }
            }
        }

        Self { nodes, edges }
    }

    fn resolve(specifier: &str, kind: &str, nodes: &[String]) -> Option<String> {
        let normalized = specifier.replace('.', "/").replace("::", "/");
        nodes.iter().find(|candidate| {
            let stem = candidate.rsplit_once('.').map(|(s, _)| s).unwrap_or(candidate);
            match kind {
                "python" => stem == normalized || candidate.ends_with(&format!("{normalized}.py")),
                "rust" => stem.ends_with(&normalized) || candidate.ends_with(&format!("{normalized}.rs")),
                _ => candidate.ends_with(&specifier.replace("./", ""))
                    || candidate.ends_with(&format!("{}.js", specifier.trim_start_matches("./")))
                    || candidate.ends_with(&format!("{}.ts", specifier.trim_start_matches("./"))),
            }
        }).cloned()
    }

    /// Exports a simple Mermaid graph for renderers that support Mermaid.
    pub fn to_mermaid(&self) -> String {
        let mut output = String::from("flowchart LR\n");
        for (index, node) in self.nodes.iter().enumerate() {
            let label = node.replace('"', "'").replace('\n', " ");
            output.push_str(&format!("  n{index}[\"{label}\"]\n"));
        }
        for edge in &self.edges {
            let from = self.nodes.iter().position(|node| node == &edge.from);
            let to = self.nodes.iter().position(|node| node == &edge.to);
            if let (Some(from), Some(to)) = (from, to) {
                output.push_str(&format!("  n{from} --> n{to}\n"));
            }
        }
        output
    }
}
