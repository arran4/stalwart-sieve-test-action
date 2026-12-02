use serde::Deserialize;
use sieve::Compiler;
use stalwart_sieve_test_action::actions_for_script;
use std::{fs, path::PathBuf};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Expected {
    fileinto: Vec<String>,
    #[serde(default)]
    seen: bool,
}

fn main() {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if args.len() != 2 {
        eprintln!("Usage: stalwart-sieve-test-action SCRIPT CASE_DIRECTORY");
        std::process::exit(2);
    }
    let script = args[0].canonicalize().expect("script path");
    let includes = script.parent().expect("script directory");
    let compiled = Compiler::new().compile(&fs::read(&script).expect("read script")).expect("compile script");
    let mut paths: Vec<_> = fs::read_dir(&args[1]).expect("testcase directory")
        .map(|entry| entry.expect("directory entry").path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("eml"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no .eml test cases");
    let mut failed = 0;
    for path in &paths {
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let expected: Expected = serde_json::from_slice(&fs::read(path.with_extension("json")).expect("read expected JSON")).expect("parse expected JSON");
            let message = fs::read_to_string(path).expect("read UTF-8 message");
            let result = actions_for_script(compiled.clone(), &message, includes);
            let seen = result.flags.iter().any(|f| f == "\\Seen");
            assert_eq!(result.fileinto, expected.fileinto, "fileinto");
            assert_eq!(seen, expected.seen, "seen");
        }));
        if outcome.is_err() { failed += 1; eprintln!("FAIL {}", path.display()); }
        else { println!("PASS {}", path.display()); }
    }
    println!("{} of {} cases passed", paths.len() - failed, paths.len());
    if failed != 0 { std::process::exit(1); }
}
