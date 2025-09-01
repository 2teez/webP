use zero2prod::site::run;

#[tokio::test]
async fn test_health_check() {
    spawn_app();

    let client = reqwest::Client::new();
    let response = client
        .get("http://127.0.0.1:0/health_check")
        .send()
        .await
        .expect("failure to excute the request");

    assert!(response.status().is_success());
    assert_eq!(Some(0), response.content_length())
}

fn spawn_app() {
    let server = run("127.0.0.1:0").expect("Failed to bind to server");
    let _ = tokio::spawn(server);
}
