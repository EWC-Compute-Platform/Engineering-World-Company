// Runs the compiled program and checks its built-in self-test line and the output table.
use std::process::Command;

#[test]
fn program_self_test_passes_and_output_matches_article() {
    let out = Command::new(env!("CARGO_BIN_EXE_mercury_unmixing"))
        .output()
        .expect("failed to run mercury_unmixing");
    assert!(out.status.success(), "program exited with an error");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("self-test passed"), "self-test line missing");
    let expected = std::fs::read_to_string(
        concat!(env!("CARGO_MANIFEST_DIR"), "/Issue030_mercury_unmixing_output.txt"),
    );
    if let Ok(exp) = expected {
        assert_eq!(stdout.trim(), exp.trim(), "output differs from the article's output");
    }
}
