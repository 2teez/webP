use actix_web::{App, HttpRequest, HttpResponse, HttpServer, Responder, dev::Server, web};
use std::io::Error;

pub async fn _greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello, {}!", &name)
}

pub async fn health_check(_: HttpRequest) -> impl Responder {
    HttpResponse::Ok()
}

pub fn run(address: &str) -> Result<Server, Error> {
    let server = HttpServer::new(|| {
        App::new()
            //.route("/", web::get().to(greet))
            //.route("/{name}", web::get().to(greet))
            .route("/health_check", web::get().to(health_check))
    })
    .bind(address)?
    .run();
    //.await
    Ok(server)
}

#[cfg(test)]
mod unittest;
