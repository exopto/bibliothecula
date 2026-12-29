use axum::{
    Router,
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
    routing::get,
};
use tower_http::services::ServeDir;
use tracing_subscriber::EnvFilter;
use anyhow::{Error, Result};


trait ToServerError<T> {
    fn server_err(self, msg: &'static str) -> Result<T, AppError>;
}

impl<T, E: Into<anyhow::Error>> ToServerError<T> for Result<T, E> {
    fn server_err(self, msg: &'static str) -> Result<T, AppError> {
        self.map_err(|err| AppError::ServerError {msg, err: err.into()})
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/books", get(books))
        .nest_service("/book", ServeDir::new("book"))
        .nest_service("/static", ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("localhost:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

enum AppError {
    NotFound,
    ServerError {msg: &'static str, err: anyhow::Error},
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found"),
            AppError::ServerError {msg, err} => {
                tracing::error!("{err:?}");
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
        };
        (status, Json(serde_json::json!({ "error": msg }))).into_response()
    }
}

use askama::Template;

#[derive(Template)]
#[template(path = "books.html")]
struct BooksTemplate;

async fn books() -> Result<Html<String>, AppError> {
    let rendered = BooksTemplate
        .render()
        .server_err("Could not render books library webpage. This is an issue with Bibliothecula, so please report to https://github.com/exopto/bibliothecula/issues.")?;
    Ok(Html(rendered))
}
// async fn root() -> Result<Html<String>, AppError> {
//     let contents = std::fs::read_to_string("epub/text/chapter-1.xhtml")?;
//     Ok(Html(contents))
// }
