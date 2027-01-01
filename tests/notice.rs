//! The wheel ships its own copy of licenses/: it must be the one of the source tree (`cp licenses/* bindings/python/python/polyg2p/data/licenses/`).
#[test]
fn wheel_notice_is_current() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &str| std::fs::read_to_string(root.join(p)).unwrap();
    let names = |p: &str| -> std::collections::BTreeSet<String> {
        std::fs::read_dir(root.join(p)).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| !n.starts_with('.')).collect()
    };
    let copy = "bindings/python/python/polyg2p/data/licenses";
    assert!(names("licenses").contains("NOTICE"));
    assert_eq!(names("licenses"), names(copy));
    for n in names("licenses") {
        assert!(read(&format!("licenses/{n}")) == read(&format!("{copy}/{n}")), "the two {n} files differ");
    }
    // PyPI shows the copy
    assert!(read("README.md") == read("bindings/python/README.md"), "the two README files differ");
}
