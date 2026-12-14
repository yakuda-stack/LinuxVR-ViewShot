use std::path::Path;

fn main() {
    slint_build::compile_with_config("ui/app.slint", slint_build::CompilerConfiguration::new().with_style("fluent".into()))
        .expect("Slint");
    let mut merged = serde_json::Map::new();
    let mut files: Vec<_> = std::fs::read_dir("texts").expect("texts/").flatten().map(|e| e.path()).collect();
    files.sort();
    for file in files.iter().filter(|f| f.extension().is_some_and(|e| e == "json")) {
        println!("cargo:rerun-if-changed={}", file.display());
        let text = std::fs::read_to_string(file).expect("texts");
        let value: serde_json::Value = serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        for (key, entry) in value.as_object().expect("object") {
            merged.insert(key.clone(), entry.clone());
        }
    }
    println!("cargo:rerun-if-changed=texts");
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("texts.json");
    std::fs::write(out, serde_json::to_string(&merged).unwrap()).unwrap();
}
