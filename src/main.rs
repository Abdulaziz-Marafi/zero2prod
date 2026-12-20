use std::net::TcpListener;
use zero2prod::run;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listner = TcpListener::bind("127.0.0.1:8000").expect("Failed to bind to port 8000");
    run(listner)?.await
}
