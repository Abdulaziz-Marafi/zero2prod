use std::net::TcpListener;

#[tokio::test]
async fn alive_test() {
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
    assert_eq!(Some(0), response.content_length());
}

// Launch our application in the background
// This here is the only part dependant on our implementation which is great
// If app implementation is changed completely (different technology stack), we only need to change the below
fn spawn_app() -> String {
    let listner = TcpListener::bind("127.0.0.1:0").expect("Failed to bind to random port");

    // Retrieve port assigned by OS
    let port = listner.local_addr().unwrap().port();
    let server = zero2prod::run(listner).expect("Failed to bind address");
    let _ = tokio::spawn(server);

    // return app address to the caller
    format!("http://127.0.0 .1:{}", port)
}
