use std::fs;
use std::path::Path;

use rich_rs::Console;
use rich_rst_rs::RestructuredText;

fn render_fixture(path: &Path) -> String {
    let input = fs::read_to_string(path).expect("read fixture");
    let mut console = Console::capture();
    // Match python baseline width
    console.options_mut().size.0 = 80;
    console.options_mut().max_width = 80;
    console.options_mut().min_width = 1;
    console.set_color_system(None);
    console.set_force_terminal(Some(false));
    console.set_markup_enabled(false);
    console.set_emoji_enabled(false);
    console.set_highlight_enabled(false);

    let source_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("input");
    let rst = RestructuredText::new(input)
        .with_code_theme("monokai")
        .with_guess_lexer(false)
        .with_default_lexer("python")
        .with_show_errors(false)
        .with_source(source_name);

    console
        .print(&rst, None, None, None, false, "")
        .expect("render");
    console.get_captured()
}

#[test]
fn renders_demo_files_nonempty() {
    let fixtures = Path::new("tests/fixtures");
    for entry in fs::read_dir(fixtures).expect("fixtures dir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rst") {
            continue;
        }
        let output = render_fixture(&path);
        assert!(!output.trim().is_empty(), "empty output for {:?}", path);
    }
}

#[test]
#[ignore]
fn compare_with_python_rich_rst() {
    let fixtures = Path::new("tests/fixtures");
    let expected_dir = Path::new("tests/expected");
    for entry in fs::read_dir(fixtures).expect("fixtures dir") {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("rst") {
            continue;
        }
        let stem = path.file_stem().unwrap().to_string_lossy();
        let expected_path = expected_dir.join(format!("{}.txt", stem));
        let expected = fs::read_to_string(&expected_path)
            .unwrap_or_else(|_| panic!("missing expected for {}", stem));
        let actual = render_fixture(&path);
        assert_eq!(actual, expected, "mismatch for {}", stem);
    }
}
