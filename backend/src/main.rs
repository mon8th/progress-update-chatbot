mod routes;
mod services;
use services::supabase::Supabase;

#[tokio::main]
async fn main() {
    let supabase = Supabase::new();

    let app = routes::routes().with_state(supabase);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}