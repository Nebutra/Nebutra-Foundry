use std::process::Command;

#[test]
fn strict_governance_check_passes_for_embedded_catalogs() {
    let output = Command::new(env!("CARGO_BIN_EXE_foundry-i18n-check"))
        .arg("--strict")
        .output()
        .expect("run foundry-i18n-check");

    assert!(
        output.status.success(),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("production_locales"));
}
