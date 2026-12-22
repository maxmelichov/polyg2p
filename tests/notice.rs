//! The wheel ships its own copy of NOTICE: it must be the one of the source tree (`cp NOTICE bindings/python/python/polyg2p/data/`).
#[test]
fn wheel_notice_is_current() {
    let read = |p: &str| std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(p)).unwrap();
    assert!(read("NOTICE") == read("bindings/python/python/polyg2p/data/NOTICE"), "the two NOTICE files differ");
}
