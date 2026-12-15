use actix_web::{App, HttpRequest, HttpServer, Responder, web};

async fn ping(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", &name)
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(ping))
            .route("/{name}", web::get().to(ping))
    })
    .bind("127.0.0.1:8000")?
    .run()
    .await
}
