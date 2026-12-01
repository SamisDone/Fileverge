//! Exclusion rules (PRD §7.3): entries the user chose not to compare.
//!
//! The syntax is small and total, so no rule is ever rejected:
//!
//! - `name` matches a file or folder called `name` at any depth.
//! - A trailing `/` (`build/`) matches folders only.
//! - A rule with a `/` anywhere else (`docs/build`, `/target`) is anchored at the compared folder.
//! - `*` matches any run of characters within a name and `?` matches one character. In an anchored
//!   rule, a `**` segment matches any number of folders.
//! - `\` is read as `/`, surrounding spaces are ignored, and blank rules are dropped.
//!
//! Names are matched under the comparison's case policy, so an entry is excluded on both sides or on
//! neither. An excluded folder is not listed at all; it is reported as one excluded entry.

use crate::model::CasePolicy;

/// The rules the developer preset starts with (PRD §7.3).
pub const DEVELOPER_EXCLUSIONS: [&str; 6] = [".git/", "node_modules/", "dist/", "build/", ".next/", "coverage/"];

#[derive(Debug, Clone)]
struct Rule {
    /// As the user wrote it (normalised), for reports.
    text: String,
    /// Name patterns, case-folded under the policy. One segment unless anchored.
    segments: Vec<String>,
    anchored: bool,
    folders_only: bool,
}

#[derive(Debug, Clone)]
pub struct ExclusionRules {
    rules: Vec<Rule>,
    policy: CasePolicy,
}

impl ExclusionRules {
    pub fn new(rules: &[String], policy: CasePolicy) -> Self {
        let rules = normalize_rules(rules).into_iter().filter_map(|text| Rule::parse(text, policy)).collect();
        Self { rules, policy }
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// The first rule that excludes the entry at `relative` (`/`-separated), if any.
    pub fn matching(&self, relative: &str, is_folder: bool) -> Option<&str> {
        if self.rules.is_empty() {
            return None;
        }
        let folded = fold(relative, self.policy);
        let path: Vec<&str> = folded.split('/').filter(|s| !s.is_empty()).collect();
        let name = *path.last()?;
        self.rules
            .iter()
            .find(|rule| {
                (is_folder || !rule.folders_only)
                    && if rule.anchored { match_segments(&rule.segments, &path) } else { glob(&rule.segments[0], name) }
            })
            .map(|rule| rule.text.as_str())
    }
}

/// Trims each rule, reads `\` as `/`, and drops repeated rules and rules that name nothing
/// (blank, or only slashes), keeping the order.
pub fn normalize_rules(rules: &[String]) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::with_capacity(rules.len());
    for rule in rules {
        let rule = rule.trim().replace('\\', "/");
        if !rule.trim_matches('/').is_empty() && !normalized.contains(&rule) {
            normalized.push(rule);
        }
    }
    normalized
}

impl Rule {
    fn parse(text: String, policy: CasePolicy) -> Option<Self> {
        let folders_only = text.ends_with('/');
        let body = text.trim_end_matches('/');
        let anchored = body.contains('/');
        let segments: Vec<String> =
            fold(body, policy).split('/').filter(|s| !s.is_empty()).map(str::to_owned).collect();
        if segments.is_empty() {
            return None; // Only slashes.
        }
        Some(Self { text, segments, anchored, folders_only })
    }
}

fn fold(text: &str, policy: CasePolicy) -> String {
    match policy {
        CasePolicy::Sensitive => text.to_owned(),
        CasePolicy::Insensitive => text.to_lowercase(),
    }
}

/// Matches path segments against rule segments, where a `**` segment matches zero or more.
fn match_segments(rule: &[String], path: &[&str]) -> bool {
    match rule.split_first() {
        None => path.is_empty(),
        Some((first, rest)) if first == "**" => (0..=path.len()).any(|skip| match_segments(rest, &path[skip..])),
        Some((first, rest)) => {
            path.split_first().is_some_and(|(name, path_rest)| glob(first, name) && match_segments(rest, path_rest))
        }
    }
}

/// `*` matches any run of characters (`**` behaves the same within a name), `?` exactly one.
fn glob(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    let (mut p, mut n) = (0, 0);
    // Where the last `*` was, and how much of the name it has consumed so far.
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => match star {
                Some((star_p, star_n)) => {
                    p = star_p + 1;
                    n = star_n + 1;
                    star = Some((star_p, star_n + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(list: &[&str], policy: CasePolicy) -> ExclusionRules {
        ExclusionRules::new(&list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(), policy)
    }

    fn excluded(list: &[&str], path: &str, is_folder: bool) -> Option<String> {
        rules(list, CasePolicy::Sensitive).matching(path, is_folder).map(str::to_owned)
    }

    #[test]
    fn a_plain_name_matches_at_any_depth() {
        assert_eq!(excluded(&["node_modules"], "node_modules", true).as_deref(), Some("node_modules"));
        assert_eq!(excluded(&["node_modules"], "web/node_modules", true).as_deref(), Some("node_modules"));
        assert_eq!(excluded(&["Thumbs.db"], "a/b/Thumbs.db", false).as_deref(), Some("Thumbs.db"));
        assert_eq!(excluded(&["node_modules"], "node_modules_old", true), None);
        assert_eq!(excluded(&["node_modules"], "x/node_modules/y", false), None);
    }

    #[test]
    fn a_trailing_slash_matches_folders_only() {
        assert_eq!(excluded(&["build/"], "build", true).as_deref(), Some("build/"));
        assert_eq!(excluded(&["build/"], "build", false), None);
        assert_eq!(excluded(&["build"], "build", false).as_deref(), Some("build"));
    }

    #[test]
    fn wildcards_match_within_a_name() {
        assert!(excluded(&["*.log"], "logs/app.log", false).is_some());
        assert!(excluded(&["*.log"], "app.log.txt", false).is_none());
        assert!(excluded(&["~$*"], "docs/~$report.docx", false).is_some());
        assert!(excluded(&["file?.txt"], "file1.txt", false).is_some());
        assert!(excluded(&["file?.txt"], "file10.txt", false).is_none());
        assert!(excluded(&["*"], "anything", false).is_some());
        assert!(excluded(&["a*b*c"], "aXbYbZc", false).is_some());
        assert!(excluded(&["a*b*c"], "aXbYbZ", false).is_none());
    }

    #[test]
    fn a_rule_with_a_slash_is_anchored_at_the_compared_folder() {
        assert!(excluded(&["docs/build"], "docs/build", true).is_some());
        assert!(excluded(&["docs/build"], "src/docs/build", true).is_none());
        assert!(excluded(&["/target"], "target", true).is_some());
        assert!(excluded(&["/target"], "crates/target", true).is_none());
        assert!(excluded(&["src/*.tmp"], "src/a.tmp", false).is_some());
        assert!(excluded(&["src/*.tmp"], "src/deep/a.tmp", false).is_none());
    }

    #[test]
    fn a_double_star_segment_matches_any_number_of_folders() {
        assert!(excluded(&["**/cache/"], "cache", true).is_some());
        assert!(excluded(&["**/cache/"], "a/b/cache", true).is_some());
        assert!(excluded(&["src/**/*.snap"], "src/a.snap", false).is_some());
        assert!(excluded(&["src/**/*.snap"], "src/x/y/a.snap", false).is_some());
        assert!(excluded(&["src/**/*.snap"], "lib/a.snap", false).is_none());
    }

    #[test]
    fn letter_case_follows_the_case_policy() {
        let insensitive = rules(&["Node_Modules/"], CasePolicy::Insensitive);
        assert_eq!(insensitive.matching("web/node_modules", true), Some("Node_Modules/"));
        let sensitive = rules(&["Node_Modules/"], CasePolicy::Sensitive);
        assert_eq!(sensitive.matching("web/node_modules", true), None);
    }

    #[test]
    fn rules_are_normalised_and_blank_ones_dropped() {
        let input: Vec<String> =
            ["  dist/ ", "", "a\\b", "dist/", "   ", "/"].iter().map(|s| (*s).to_owned()).collect();
        // "/" names nothing; it is dropped rather than excluding everything.
        assert_eq!(normalize_rules(&input), vec!["dist/", "a/b"]);
        let compiled = ExclusionRules::new(&input, CasePolicy::Sensitive);
        assert_eq!(compiled.rules.len(), 2);
        assert_eq!(compiled.matching("a/b", false), Some("a/b"));
        assert_eq!(compiled.matching("x", false), None);
    }

    #[test]
    fn the_first_matching_rule_is_reported() {
        assert_eq!(excluded(&["*.tmp", "cache.tmp"], "cache.tmp", false).as_deref(), Some("*.tmp"));
    }
}
