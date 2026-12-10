mod services;
use services::supabase::Supabase;


#[tokio::main]
async fn main() {
    let supabase = Supabase::new();
    supabase.check_connection().await;
}