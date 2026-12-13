use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("md2f-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn md2f() -> Command {
    Command::new(env!("CARGO_BIN_EXE_md2f"))
}

#[test]
fn converts_to_default_output_path() {
    let dir = temp_dir("default");
    let input = dir.join("doc.md");
    fs::write(
        &input,
        "# Title & More\n\n## Notes\n\n## Notes\n\n| a | b |\n|---|---|\n| 1 | 2 |\n",
    )
    .unwrap();

    let status = md2f().arg(&input).status().unwrap();
    assert!(status.success());

    let html = fs::read_to_string(dir.join("doc.html")).unwrap();
    assert!(html.starts_with("<!DOCTYPE html>"));
    assert!(html.contains("<title>Title &amp; More</title>"));
    assert!(html.contains(r#"<article class="markdown-body">"#));
    assert!(html.contains(r#"<h2 id="notes">"#));
    assert!(html.contains(r#"<h2 id="notes-1">"#));
    assert!(html.contains("<table>"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn uses_output_flag_and_file_stem_title() {
    let dir = temp_dir("output");
    let input = dir.join("readme.md");
    let output = dir.join("out.html");
    fs::write(&input, "Just text.\n").unwrap();

    let status = md2f().arg(&input).arg("-o").arg(&output).status().unwrap();
    assert!(status.success());

    let html = fs::read_to_string(&output).unwrap();
    assert!(html.contains("<title>readme</title>"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn rejects_missing_and_non_markdown_input() {
    let out = md2f().arg("does-not-exist.md").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("failed to read"));

    let out = md2f().arg("notes.txt").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains(".md"));
}
