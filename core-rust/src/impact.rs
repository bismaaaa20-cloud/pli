use crate::dependency_graph::DependencyGraph;

#[derive(Debug, Clone)]
pub struct ChangeImpact {
    pub changed_file: String,
    pub dependent_files: Vec<String>,
    pub public_api_changed: bool,
    pub removed_lines: usize,
    pub added_lines: usize,
    pub unified_diff: String,
}

pub struct ImpactAnalyzer;

impl ImpactAnalyzer {
    fn public_signatures(source: &str) -> Vec<String> {
        source.lines()
            .map(str::trim)
            .filter(|line| {
                line.starts_with("pub fn ")
                    || line.starts_with("pub struct ")
                    || line.starts_with("pub enum ")
                    || line.starts_with("pub trait ")
                    || line.starts_with("def ")
                    || line.starts_with("export ")
                    || line.starts_with("interface ")
            })
            .map(str::to_string)
            .collect()
    }

    pub fn unified_diff(path: &str, old: &str, new: &str) -> (String, usize, usize) {
        if old == new {
            return (String::new(), 0, 0);
        }
        let old_lines: Vec<&str> = old.lines().collect();
        let new_lines: Vec<&str> = new.lines().collect();
        let mut prefix = 0usize;
        while prefix < old_lines.len() && prefix < new_lines.len()
            && old_lines[prefix] == new_lines[prefix]
        {
            prefix += 1;
        }
        let mut suffix = 0usize;
        while suffix < old_lines.len().saturating_sub(prefix)
            && suffix < new_lines.len().saturating_sub(prefix)
            && old_lines[old_lines.len() - 1 - suffix] == new_lines[new_lines.len() - 1 - suffix]
        {
            suffix += 1;
        }

        let old_end = old_lines.len().saturating_sub(suffix);
        let new_end = new_lines.len().saturating_sub(suffix);
        let removed = &old_lines[prefix..old_end];
        let added = &new_lines[prefix..new_end];
        let mut diff = format!("--- a/{path}\n+++ b/{path}\n");
        diff.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            prefix + 1, removed.len(), prefix + 1, added.len()
        ));
        for line in removed { diff.push('-'); diff.push_str(line); diff.push('\n'); }
        for line in added { diff.push('+'); diff.push_str(line); diff.push('\n'); }
        (diff, removed.len(), added.len())
    }

    pub fn analyze(
        path: &str,
        old: &str,
        new: &str,
        graph: &DependencyGraph,
    ) -> ChangeImpact {
        let (unified_diff, removed_lines, added_lines) = Self::unified_diff(path, old, new);
        let mut dependent_files = graph.edges.iter()
            .filter(|edge| edge.to == path)
            .map(|edge| edge.from.clone())
            .collect::<Vec<_>>();
        dependent_files.sort();
        dependent_files.dedup();

        ChangeImpact {
            changed_file: path.to_string(),
            dependent_files,
            public_api_changed: Self::public_signatures(old) != Self::public_signatures(new),
            removed_lines,
            added_lines,
            unified_diff,
        }
    }
}
