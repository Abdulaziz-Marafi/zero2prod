use std::net::TcpListener;

#[tokio::test]
async fn greet_test() {
    // Arrange
    let address = spawn_app();
    let client = reqwest::Client::new();

    // Act
    let response = client
        .get(&format!("{}/alive", &address))
        .send()
        .await
        .expect("Failed to execute request");

    // Assert
    assert!(response.status().is_success());
    let body = response.text().await.expect("Failed to read response body");
    assert_eq!("Hello World!", body);
}

fn spawn_app() -> String {
    let listner = TcpListener::bind("127.0.0.1:0").expect("Failed to bind to random port");

    // Retrieve port assigned by OS
    let port = listner.local_addr().unwrap().port();
    let server = zero2prod::run(listner).expect("Failed to bind address");
    let _ = tokio::spawn(server);

    // return app address to the caller
    format!("http://127.0.0 .1:{}", port)
}
