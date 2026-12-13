use pulldown_cmark_escape::escape_html;

const GITHUB_CSS: &str = include_str!("../assets/github-markdown.css");

const PAGE_CSS: &str = r#"
body { margin: 0; }
.markdown-body {
  box-sizing: border-box;
  min-width: 200px;
  max-width: 980px;
  margin: 0 auto;
  padding: 45px;
}
.markdown-body pre,
.markdown-body pre code {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
@media print {
  .markdown-body {
    max-width: none;
    margin: 0;
    padding: 20px;
  }
}
@media (max-width: 767px) {
  .markdown-body { padding: 15px; }
}
"#;

pub fn page(title: &str, body: &str) -> String {
    let mut escaped_title = String::new();
    escape_html(&mut escaped_title, title).expect("writing to String cannot fail");

    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escaped_title}</title>
<style>
{GITHUB_CSS}
{PAGE_CSS}
</style>
</head>
<body>
<article class="markdown-body">
{body}</article>
</body>
</html>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_title_and_embeds_css() {
        let html = page("<a & b>", "<p>hi</p>\n");
        assert!(html.contains("<title>&lt;a &amp; b&gt;</title>"));
        assert!(html.contains(".markdown-body {"));
        assert!(html.contains("<article class=\"markdown-body\">\n<p>hi</p>\n</article>"));
    }
}
