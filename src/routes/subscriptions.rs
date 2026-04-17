use axum::{
    extract::{rejection::FormRejection, Form, State},
    http::StatusCode,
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
    form_result: Result<Form<FormData>, FormRejection>,
) -> StatusCode {
    let Form(form) = match form_result {
        Ok(form) => form,
        Err(_) => return StatusCode::BAD_REQUEST,
    };

    match sqlx::query(
        r#"
        INSERT INTO subscriptions (id, email, name, subscribed_at)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(Uuid::new_v7(Timestamp::now(NoContext)))
    .bind(&form.email)
    .bind(&form.name)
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
