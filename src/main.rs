use anyhow::Result;
use axum::{
    Router,
    extract::Request,
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
    routing::get,
};
use tower_http::{
    services::ServeDir,
    trace::TraceLayer,
};
use tracing::Span;
use tracing_subscriber::EnvFilter;

trait ToServerError<T> {
    fn server_err(self, msg: &'static str) -> Result<T, AppError>;
}

impl<T, E: Into<anyhow::Error>> ToServerError<T> for Result<T, E> {
    fn server_err(self, msg: &'static str) -> Result<T, AppError> {
        self.map_err(|err| AppError::ServerError {
            msg,
            err: err.into(),
        })
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/books", get(books))
        .nest_service("/book", ServeDir::new("book"))
        .nest_service("/static", ServeDir::new("static"))
        .layer(
            // Tracing
            TraceLayer::new_for_http()
                // Uh huh oh yeah we logging. Make span tells requesting. On response responding!
                .make_span_with(|req: &Request| {
                    let request = format!(
                        "{} {}?{} {:?}",
                        req.method(),
                        req.uri().path(),
                        req.uri().query().unwrap_or(""),
                        req.version()
                    );
                    tracing::info_span!("", message = &request)
                })
                .on_response(
                    |res: &Response, latency: std::time::Duration, _span: &Span| {
                        let status = res.status();
                        if status.is_client_error() || status.is_server_error() {
                            tracing::warn!("{status} - {latency:?}");
                        } else {
                            tracing::info!("{status} - {latency:?}");
                        }
                    },
                ),
        );

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info,bibliothecula=debug"))
        .init();

    let listener = tokio::net::TcpListener::bind("localhost:3000")
        .await
        .unwrap();
    axum::serve(listener, app).await.unwrap();
}

enum AppError {
    NotFound,
    ServerError {
        msg: &'static str,
        err: anyhow::Error,
    },
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found"),
            AppError::ServerError { msg, err } => {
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
