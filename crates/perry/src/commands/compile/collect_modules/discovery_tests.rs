use super::*;

fn app_with_server(root: &Path, dist_dir: &str) -> PathBuf {
    let server = root.join(dist_dir).join("server");
    fs::create_dir_all(&server).unwrap();
    server.canonicalize().unwrap()
}

fn write_manifest(root: &Path, dist_dir: &str, body: &str) {
    fs::write(root.join(dist_dir).join(NEXT_REQUIRED_SERVER_FILES), body).unwrap();
}

#[test]
fn custom_dist_dir_is_read_from_required_server_files() {
    let app = tempfile::tempdir().unwrap();
    let server = app_with_server(app.path(), "build-out");
    write_manifest(
        app.path(),
        "build-out",
        r#"{"version":1,"config":{"distDir":"./build-out"},"files":[]}"#,
    );
    // A stray `.next/server` without a manifest is not the build output.
    app_with_server(app.path(), ".next");

    assert_eq!(nextjs_server_dirs(app.path()).unwrap(), vec![server]);
}

#[test]
fn missing_manifest_falls_back_to_dot_next() {
    let app = tempfile::tempdir().unwrap();
    let server = app_with_server(app.path(), ".next");

    assert_eq!(nextjs_server_dirs(app.path()).unwrap(), vec![server]);
}

#[test]
fn default_dist_dir_manifest_names_dot_next_once() {
    let app = tempfile::tempdir().unwrap();
    let server = app_with_server(app.path(), ".next");
    write_manifest(app.path(), ".next", r#"{"config":{"distDir":"./.next"}}"#);

    assert_eq!(nextjs_server_dirs(app.path()).unwrap(), vec![server]);
}

#[test]
fn no_build_output_discovers_nothing() {
    let app = tempfile::tempdir().unwrap();
    fs::create_dir_all(app.path().join("node_modules/pkg")).unwrap();

    assert!(nextjs_server_dirs(app.path()).unwrap().is_empty());
}

#[test]
fn malformed_manifest_is_an_error_naming_the_file() {
    let app = tempfile::tempdir().unwrap();
    app_with_server(app.path(), "build-out");
    write_manifest(app.path(), "build-out", "{ not json");

    let error = nextjs_server_dirs(app.path()).unwrap_err().to_string();
    assert!(error.contains("required-server-files.json"), "{error}");
    assert!(error.contains("not valid JSON"), "{error}");
}

#[test]
fn manifest_without_dist_dir_is_an_error() {
    let app = tempfile::tempdir().unwrap();
    app_with_server(app.path(), "build-out");
    write_manifest(app.path(), "build-out", r#"{"config":{"distDir":7}}"#);

    let error = nextjs_server_dirs(app.path()).unwrap_err().to_string();
    assert!(error.contains("config.distDir"), "{error}");
}
