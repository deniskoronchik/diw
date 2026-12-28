use crate::{
    plan::{Plan, Update},
    storage::{Change, Error, Store},
};
use axum::{
    extract::{Path, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, patch},
    Json, Router,
};
use std::sync::Arc;

#[cfg(test)]
mod tests;

pub fn router(store: Store, host: String) -> Router {
    let app = Router::new();
    #[cfg(feature = "dashboard")]
    let app = app
        .route(
            "/",
            get(async || {
                axum::response::Html(include_str!(concat!(
                    env!("OUT_DIR"),
                    "/dashboard/index.html"
                )))
            }),
        )
        .route(
            "/app.js",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/javascript")],
                    include_str!(concat!(env!("OUT_DIR"), "/dashboard/app.js")),
                )
            }),
        )
        .route(
            "/app.css",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "text/css")],
                    include_str!(concat!(env!("OUT_DIR"), "/dashboard/app.css")),
                )
            }),
        )
        .route(
            "/diw.svg",
            get(async || {
                (
                    [(header::CONTENT_TYPE, "image/svg+xml")],
                    include_str!(concat!(env!("OUT_DIR"), "/dashboard/diw.svg")),
                )
            }),
        );
    app.route("/api/plan", get(read))
        .route("/api/tasks/{id}", patch(update))
        .route("/artwork/{kind}", get(artwork))
        .layer(middleware::from_fn_with_state(host, local_only))
        .with_state(Arc::new(store))
}

async fn artwork(State(store): State<Arc<Store>>, Path(kind): Path<String>) -> Response {
    let image = tokio::task::spawn_blocking(move || {
        let settings = store.settings().ok()?;
        let (file, mime) = settings
            .appearance
            .resolve_image(store.selection.root(), &kind)?;
        Some((mime, std::fs::read(file).ok()?))
    })
    .await;
    match image {
        Ok(Some((mime, bytes))) => (
            [
                (header::CONTENT_TYPE, mime),
                (
                    header::CONTENT_SECURITY_POLICY,
                    "default-src 'none'; style-src 'unsafe-inline'; sandbox",
                ),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn local_only(State(host): State<String>, request: Request, next: Next) -> Response {
    let headers = request.headers();
    if !headers
        .get(header::HOST)
        .is_some_and(|value| value == host.as_str())
        || headers
            .get(header::ORIGIN)
            .is_some_and(|origin| origin != &format!("http://{host}"))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    response
}

async fn read(State(store): State<Arc<Store>>) -> Result<Json<Plan>, Error> {
    run(move || store.read()).await
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum TaskEdit {
    Single(Update),
    Directory(Change),
}

async fn update(
    State(store): State<Arc<Store>>,
    Path(id): Path<String>,
    Json(change): Json<TaskEdit>,
) -> Result<Json<Plan>, Error> {
    run(move || match change {
        TaskEdit::Single(change) => store.update(&id, change),
        TaskEdit::Directory(change) => store.change(&id, change),
    })
    .await
}

async fn run(
    action: impl FnOnce() -> Result<Plan, Error> + Send + 'static,
) -> Result<Json<Plan>, Error> {
    tokio::task::spawn_blocking(action)
        .await
        .map_err(|err| Error::Io(std::io::Error::other(err)))?
        .map(Json)
}

impl IntoResponse for Error {
    fn into_response(self) -> Response {
        match self {
            Self::Invalid(reason) => (StatusCode::UNPROCESSABLE_ENTITY, reason).into_response(),
            Self::Conflict => (
                StatusCode::CONFLICT,
                "The plan changed. Refresh before editing again.",
            )
                .into_response(),
            Self::Missing => (StatusCode::NOT_FOUND, "Task not found.").into_response(),
            Self::Io(reason) => {
                eprintln!("Roadmap error: {reason}");
                (StatusCode::INTERNAL_SERVER_ERROR, reason.to_string()).into_response()
            }
        }
    }
}
