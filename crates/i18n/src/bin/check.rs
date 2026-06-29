fn main() {
    let strict = std::env::args().any(|arg| arg == "--strict");
    match foundry_i18n::governance::check_embedded(strict) {
        Ok(report) if report.is_clean() => {
            println!(
                "i18n governance passed: production_locales={}, total_locales={}",
                report.production_locales, report.total_locales
            );
        }
        Ok(report) => {
            eprintln!("i18n governance failed:");
            for failure in report.failures {
                eprintln!("- {failure}");
            }
            std::process::exit(1);
        }
        Err(error) => {
            eprintln!("i18n governance failed: {error}");
            std::process::exit(1);
        }
    }
}
