use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let catalog_root = manifest_dir.join("../../resources/i18n");
    println!("cargo:rerun-if-changed={}", catalog_root.display());

    let catalogs = collect_catalogs(&catalog_root);
    let en_us_messages = catalogs
        .iter()
        .filter(|catalog| catalog.locale == "en-US")
        .flat_map(|catalog| parse_messages(&catalog.source))
        .collect::<BTreeMap<_, _>>();

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(
        out_dir.join("generated.rs"),
        render_generated(&catalogs, &en_us_messages),
    )
    .expect("write generated i18n bindings");
}

struct Catalog {
    locale: String,
    file_name: String,
    source: String,
}

fn collect_catalogs(catalog_root: &Path) -> Vec<Catalog> {
    let mut catalogs = Vec::new();
    let entries = match fs::read_dir(catalog_root) {
        Ok(entries) => entries,
        Err(_) => return catalogs,
    };

    for locale_entry in entries.flatten() {
        let locale_path = locale_entry.path();
        if !locale_path.is_dir() {
            continue;
        }
        let Some(locale) = locale_path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if locale.starts_with('_') {
            continue;
        }
        let mut files = fs::read_dir(&locale_path)
            .expect("read locale catalog directory")
            .flatten()
            .map(|entry| entry.path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("ftl"))
            .collect::<Vec<_>>();
        files.sort();

        for path in files {
            let file_name = path
                .file_name()
                .and_then(|name| name.to_str())
                .expect("catalog file name")
                .to_owned();
            let source = fs::read_to_string(&path).expect("read Fluent catalog");
            catalogs.push(Catalog {
                locale: locale.to_owned(),
                file_name,
                source,
            });
        }
    }

    catalogs.sort_by(|a, b| {
        a.locale
            .cmp(&b.locale)
            .then_with(|| a.file_name.cmp(&b.file_name))
    });
    catalogs
}

fn parse_messages(source: &str) -> Vec<(String, String)> {
    let mut messages = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('.') {
            continue;
        }
        let Some((id, value)) = trimmed.split_once('=') else {
            continue;
        };
        let id = id.trim();
        if id.is_empty()
            || !id
                .chars()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        {
            continue;
        }
        messages.push((id.to_owned(), value.trim().to_owned()));
    }
    messages
}

fn render_generated(catalogs: &[Catalog], en_us_messages: &BTreeMap<String, String>) -> String {
    let mut output = String::from(
        "#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]\n\
         pub enum MessageKey {\n",
    );

    for key in en_us_messages.keys() {
        output.push_str("    ");
        output.push_str(&to_pascal_case(key));
        output.push_str(",\n");
    }
    output.push_str("    ExperimentalMissingSentinel,\n}\n\n");

    output.push_str("impl MessageKey {\n");
    output.push_str("    pub const ALL: &'static [MessageKey] = &[\n");
    for key in en_us_messages.keys() {
        output.push_str("        MessageKey::");
        output.push_str(&to_pascal_case(key));
        output.push_str(",\n");
    }
    output.push_str("    ];\n\n");
    output.push_str("    pub const fn as_str(self) -> &'static str {\n");
    output.push_str("        match self {\n");
    for key in en_us_messages.keys() {
        output.push_str("            MessageKey::");
        output.push_str(&to_pascal_case(key));
        output.push_str(" => \"");
        output.push_str(key);
        output.push_str("\",\n");
    }
    output.push_str(
        "            MessageKey::ExperimentalMissingSentinel => \"experimental-missing-sentinel\",\n",
    );
    output.push_str("        }\n");
    output.push_str("    }\n");
    output.push_str("}\n\n");

    output.push_str("pub mod en_us {\n");
    for (key, value) in en_us_messages {
        output.push_str("    pub const ");
        output.push_str(&to_screaming_snake_case(key));
        output.push_str(": &str = ");
        output.push_str(&format!("{value:?}"));
        output.push_str(";\n");
    }
    output.push_str("}\n\n");

    output.push_str("pub(crate) static EMBEDDED_CATALOGS: &[EmbeddedCatalog] = &[\n");
    for catalog in catalogs {
        output.push_str("    EmbeddedCatalog { locale: ");
        output.push_str(&format!("{:?}", catalog.locale));
        output.push_str(", file_name: ");
        output.push_str(&format!("{:?}", catalog.file_name));
        output.push_str(", source: ");
        output.push_str(&format!("{:?}", catalog.source));
        output.push_str(" },\n");
    }
    output.push_str("];\n");

    output
}

fn to_pascal_case(key: &str) -> String {
    key.split('-')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn to_screaming_snake_case(key: &str) -> String {
    key.replace('-', "_").to_ascii_uppercase()
}
