mod routes;
mod services;
use services::supabase::Supabase;
use tower_http::cors::CorsLayer;
use axum::http::{header, HeaderValue, Method};

#[tokio::main]
async fn main() {
    let supabase = Supabase::new();
    let cors = CorsLayer::new()
        .allow_origin([
            "http://localhost:3000".parse::<HeaderValue>().unwrap(),
        ])
        .allow_methods([Method::POST, Method::DELETE])
        .allow_headers([header::CONTENT_TYPE]);

    let app = routes::routes().with_state(supabase).layer(cors);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}