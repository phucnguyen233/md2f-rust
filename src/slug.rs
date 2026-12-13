use std::collections::HashSet;

/// Generates GitHub-compatible heading slugs, de-duplicating repeats
/// with `-1`, `-2`, ... suffixes.
#[derive(Default)]
pub struct Slugger {
    seen: HashSet<String>,
}

impl Slugger {
    pub fn slug(&mut self, text: &str) -> String {
        let base = slugify(text);
        let mut candidate = base.clone();
        let mut n = 1;
        while self.seen.contains(&candidate) {
            candidate = format!("{base}-{n}");
            n += 1;
        }
        self.seen.insert(candidate.clone());
        candidate
    }

    /// Records an explicitly provided id so generated slugs won't collide with it.
    pub fn reserve(&mut self, id: &str) {
        self.seen.insert(id.to_string());
    }
}

fn slugify(text: &str) -> String {
    text.trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_github_rules() {
        let mut s = Slugger::default();
        assert_eq!(s.slug("Hello, World!"), "hello-world");
        assert_eq!(s.slug("snake_case & kebab-case"), "snake_case--kebab-case");
        assert_eq!(s.slug("Ünïcödé Héading"), "ünïcödé-héading");
    }

    #[test]
    fn dedupes_repeats() {
        let mut s = Slugger::default();
        assert_eq!(s.slug("Usage"), "usage");
        assert_eq!(s.slug("Usage"), "usage-1");
        assert_eq!(s.slug("Usage"), "usage-2");
    }

    #[test]
    fn avoids_reserved_ids() {
        let mut s = Slugger::default();
        s.reserve("intro");
        assert_eq!(s.slug("Intro"), "intro-1");
    }
}
