use super::marker;

#[test]
fn is_unseen_until_marked() {
    let dir = std::env::temp_dir().join(format!("noto-tutorial-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(!marker::is_seen(&dir));
    marker::mark_seen(&dir).unwrap();
    assert!(marker::is_seen(&dir));
    std::fs::remove_dir_all(&dir).unwrap();
}
