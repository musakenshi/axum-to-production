use axum::{
    body::Bytes,
    extract::State,
    http::{header, StatusCode},
};
use chrono::Utc;
use sqlx::PgPool;
use uuid::{NoContext, Timestamp, Uuid};

#[derive(serde::Deserialize)]
pub struct FormData {
    email: String,
    name: String,
}

pub async fn subscribe(
    State(pool): State<PgPool>,
    headers: header::HeaderMap,
    body: Bytes,
) -> StatusCode {
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    let form_data = if content_type.contains("application/json") {
        match serde_json::from_slice::<FormData>(&body) {
            Ok(data) => data,
            Err(_) => return StatusCode::BAD_REQUEST,
        }
    } else {
        // Fallback to form or check explicitly
        match serde_urlencoded::from_bytes::<FormData>(&body) {
            Ok(data) => data,
            Err(_) => return StatusCode::BAD_REQUEST,
        }
    };

    match sqlx::query(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(Uuid::new_v7(Timestamp::now(NoContext)))
    .bind(&form_data.email)
    .bind(&form_data.name)
    .bind(Utc::now())
    .execute(&pool)
    .await
    {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::error!("Failed to execute query: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}
