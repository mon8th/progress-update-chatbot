use crate::services::supabase::Supabase;
use axum::{
    Router,
    routing::{delete, post},
};

pub mod notes;

pub fn routes() -> Router<Supabase> {
    Router::new()
        .route("/notes", post(notes::create))
        .route("/notes/{id}", delete(notes::remove))
}