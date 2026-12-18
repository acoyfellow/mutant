use std::process::{Command, Output};

fn run(lines: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mutant"))
        .args([
            "run",
            "--repo",
            "../../examples/access-check",
            "--file",
            "src/access.ts",
            "--operators",
            "cond-boundary-lt,return-true-to-false,return-false-to-true",
            "--test",
            "true",
            "--json",
            "--lines",
            lines,
        ])
        .output()
        .unwrap()
}

#[test]
fn explicit_empty_scope_never_expands() {
    let out = run("");
    assert!(out.status.success(), "{:?}", out.stderr);
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("\"mutants\":[]"));
}

#[test]
fn sparse_scope_preserves_edit_metadata() {
    let out = run("28,10,28");
    assert!(out.status.success());
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(json.contains("\"total\":2,"));
    assert!(json.contains("\"line\":10,"));
    assert!(json.contains("\"line\":28,"));
    assert!(json.contains("\"original\":\"<\",\"replacement\":\"<=\""));
    assert_eq!(json.matches("\"span_start\":").count(), 2);
}

#[test]
fn malformed_scope_is_an_error() {
    for lines in ["0", "2,", "3-5", "1,,4", "4294967296"] {
        assert_eq!(run(lines).status.code(), Some(1));
    }
}
