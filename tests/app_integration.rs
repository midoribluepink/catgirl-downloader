use std::path::PathBuf;

use catgirl_downloader::App;

#[test]
fn application_lifecycle() {
    let mut app = App::new(
        String::from("https://example.invalid"),
        PathBuf::from("test-downloads"),
    );

    assert!(app.is_running());
    assert!(app.current_catgirl().is_none());
    assert!(matches!(app.save_current(), Ok(None)));
    assert!(matches!(app.current_preview(), Ok(None)));

    app.quit();

    assert!(!app.is_running());
}
