use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd, html};

use crate::slug::Slugger;

pub struct Rendered {
    pub body: String,
    /// Plain text of the first H1, if any.
    pub title: Option<String>,
}

pub fn render(markdown: &str) -> Rendered {
    let options = Options::ENABLE_TABLES | Options::ENABLE_HEADING_ATTRIBUTES;
    let mut events: Vec<Event> = Parser::new_ext(markdown, options).collect();

    let mut slugger = Slugger::default();
    let mut title = None;

    // Reserve explicit `{#id}`s first so generated slugs never collide with them.
    for event in &events {
        if let Event::Start(Tag::Heading { id: Some(id), .. }) = event {
            slugger.reserve(id);
        }
    }

    let mut i = 0;
    while i < events.len() {
        if let Event::Start(Tag::Heading { level, id, .. }) = &events[i] {
            let level = *level;
            let has_id = id.is_some();
            let (text, end) = heading_text(&events, i + 1);

            if level == HeadingLevel::H1 && title.is_none() && !text.trim().is_empty() {
                title = Some(text.trim().to_string());
            }
            if !has_id {
                let slug = slugger.slug(&text);
                if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
                    *id = Some(slug.into());
                }
            }
            i = end;
        }
        i += 1;
    }

    let mut body = String::with_capacity(markdown.len() * 3 / 2);
    html::push_html(&mut body, events.into_iter());
    Rendered { body, title }
}

/// Collects the plain text of a heading starting at `start`; returns it with the index of its end tag.
fn heading_text(events: &[Event], start: usize) -> (String, usize) {
    let mut text = String::new();
    for (offset, event) in events[start..].iter().enumerate() {
        match event {
            Event::End(TagEnd::Heading(_)) => return (text, start + offset),
            Event::Text(t) | Event::Code(t) => text.push_str(t),
            _ => {}
        }
    }
    (text, events.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_heading_ids_and_title() {
        let r = render("# My `Doc`\n\n## Setup\n\n## Setup\n");
        assert_eq!(r.title.as_deref(), Some("My Doc"));
        assert!(r.body.contains(r#"<h1 id="my-doc">"#));
        assert!(r.body.contains(r#"<h2 id="setup">"#));
        assert!(r.body.contains(r#"<h2 id="setup-1">"#));
    }

    #[test]
    fn keeps_explicit_ids() {
        let r = render("# Intro {#custom}\n\n## Custom\n");
        assert!(r.body.contains(r#"<h1 id="custom">"#));
        assert!(r.body.contains(r#"<h2 id="custom-1">"#));
    }

    #[test]
    fn renders_tables() {
        let r = render("| a | b |\n|---|:-:|\n| 1 | 2 |\n");
        assert!(r.body.contains("<table>"));
        assert!(r.body.contains(r#"<td style="text-align: center">2</td>"#));
    }
}
