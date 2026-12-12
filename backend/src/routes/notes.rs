use crate::services::supabase::Supabase;
use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct CreateNotes {
    pub filename: String,
    pub content: String,
}

pub async fn create(
    State(supabase): State<Supabase>,
    Json(payload): Json<CreateNotes>,
) -> impl IntoResponse {
    let filename = format!(
        "{}.md",
        payload.filename.trim().replace(' ', "-").to_lowercase()
    );
    match supabase
        .upload_file(&payload.content, &filename)
        .await
    {
        Ok(response) => (
            StatusCode::CREATED,
            response.text().await.unwrap_or_default(),
        ),
        Err(error) => (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()),
    }
}

pub async fn remove(State(supabase): State<Supabase>, Path(id): Path<String>) -> impl IntoResponse {
    match supabase.delete_file(&id).await {
        Ok(_) => StatusCode::NO_CONTENT,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
