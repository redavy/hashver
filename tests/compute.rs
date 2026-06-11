use hashver::Version;
use tempfile::TempDir;

#[test]
fn hash_is_deterministic_with_same_files() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    std::fs::write(
        root.join("Cargo.toml"),
        r#"[package] name = "a" version = "0.1.0""#,
    )
    .unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    std::fs::write(root.join("src/lib.rs"), "fn f() {}").unwrap();

    let hash1 = Version::from_project(root).unwrap().to_string();
    let hash2 = Version::from_project(root).unwrap().to_string();

    assert_eq!(hash1, hash2);
}

#[test]
fn hash_changes_when_src_file_modified() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();

    std::fs::write(
        root.join("Cargo.toml"),
        r#"[package] name = "b" version = "0.1.0""#,
    )
    .unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let src_path = root.join("src/lib.rs");
    std::fs::write(&src_path, "pub fn one() {}").unwrap();

    let hash_before = Version::from_project(root).unwrap().to_string();

    std::fs::write(&src_path, "pub fn two() {}").unwrap();

    let hash_after = Version::from_project(root).unwrap().to_string();

    assert_ne!(hash_before, hash_after);
}
