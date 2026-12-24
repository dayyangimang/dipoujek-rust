use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
    Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Shortcut {
    id: String,
    label: String,
    url: String,
    icon: String,
    category: String,
    order: u32,
    created_at: String,
}

#[derive(Clone)]
struct AppState {
    shortcuts: Arc<Mutex<HashMap<String, Shortcut>>>,
}

fn default_shortcuts() -> Vec<Shortcut> {
    vec![
        Shortcut {
            id: "1".to_string(),
            label: "GitHub".to_string(),
            url: "https://github.com".to_string(),
            icon: "ti-brand-github".to_string(),
            category: "work".to_string(),
            order: 1,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "2".to_string(),
            label: "YouTube".to_string(),
            url: "https://youtube.com".to_string(),
            icon: "ti-brand-youtube".to_string(),
            category: "learning".to_string(),
            order: 2,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "3".to_string(),
            label: "Gmail".to_string(),
            url: "https://mail.google.com".to_string(),
            icon: "ti-mail".to_string(),
            category: "work".to_string(),
            order: 3,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "4".to_string(),
            label: "ChatGPT".to_string(),
            url: "https://chat.openai.com".to_string(),
            icon: "ti-sparkles".to_string(),
            category: "tools".to_string(),
            order: 4,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "5".to_string(),
            label: "Stack Overflow".to_string(),
            url: "https://stackoverflow.com".to_string(),
            icon: "ti-brand-stackoverflow".to_string(),
            category: "learning".to_string(),
            order: 5,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "6".to_string(),
            label: "MDN Docs".to_string(),
            url: "https://developer.mozilla.org".to_string(),
            icon: "ti-book".to_string(),
            category: "learning".to_string(),
            order: 6,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "7".to_string(),
            label: "Rust Docs".to_string(),
            url: "https://doc.rust-lang.org".to_string(),
            icon: "ti-book".to_string(),
            category: "learning".to_string(),
            order: 7,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
        Shortcut {
            id: "8".to_string(),
            label: "Twitter/X".to_string(),
            url: "https://x.com".to_string(),
            icon: "ti-brand-x".to_string(),
            category: "social".to_string(),
            order: 8,
            created_at: chrono::Utc::now().to_rfc3339(),
        },
    ]
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "uptime_seconds": 0
    }))
}

async fn get_shortcuts(State(state): State<AppState>) -> Json<serde_json::Value> {
    let shortcuts = state.shortcuts.lock().unwrap();
    let mut shortcuts_vec: Vec<Shortcut> = shortcuts.values().cloned().collect();
    shortcuts_vec.sort_by_key(|s| s.order);

    Json(serde_json::json!({
        "shortcuts": shortcuts_vec,
        "count": shortcuts_vec.len()
    }))
}

#[derive(Deserialize)]
struct CreateShortcutPayload {
    label: String,
    url: String,
    icon: String,
    category: Option<String>,
}

async fn create_shortcut(
    State(state): State<AppState>,
    Json(payload): Json<CreateShortcutPayload>,
) -> Result<(StatusCode, Json<Shortcut>), (StatusCode, Json<serde_json::Value>)> {
    if payload.label.is_empty() || payload.label.len() > 50 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Label is required and must be 1-50 characters"})),
        ));
    }

    if !payload.url.starts_with("http://") && !payload.url.starts_with("https://") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid URL format", "field": "url"})),
        ));
    }

    let mut shortcuts = state.shortcuts.lock().unwrap();

    if shortcuts.len() >= 20 {
        return Err((
            StatusCode::CONFLICT,
            Json(serde_json::json!({"error": "Maximum 20 shortcuts reached"})),
        ));
    }

    let id = format!("uuid-{}", shortcuts.len() + 1);
    let order = shortcuts.len() as u32 + 1;

    let shortcut = Shortcut {
        id: id.clone(),
        label: payload.label,
        url: payload.url,
        icon: payload.icon,
        category: payload.category.unwrap_or_else(|| "other".to_string()),
        order,
        created_at: chrono::Utc::now().to_rfc3339(),
    };

    shortcuts.insert(id, shortcut.clone());
    Ok((StatusCode::CREATED, Json(shortcut)))
}

#[derive(Deserialize)]
struct UpdateShortcutPayload {
    label: Option<String>,
    url: Option<String>,
    icon: Option<String>,
    category: Option<String>,
}

async fn update_shortcut(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateShortcutPayload>,
) -> Result<Json<Shortcut>, (StatusCode, Json<serde_json::Value>)> {
    let mut shortcuts = state.shortcuts.lock().unwrap();

    let shortcut = shortcuts.get_mut(&id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Shortcut not found", "id": id})),
        )
    })?;

    if let Some(label) = payload.label {
        if label.is_empty() || label.len() > 50 {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Label must be 1-50 characters"})),
            ));
        }
        shortcut.label = label;
    }

    if let Some(url) = payload.url {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Invalid URL format"})),
            ));
        }
        shortcut.url = url;
    }

    if let Some(icon) = payload.icon {
        shortcut.icon = icon;
    }

    if let Some(category) = payload.category {
        shortcut.category = category;
    }

    Ok(Json(shortcut.clone()))
}

async fn delete_shortcut(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<serde_json::Value>)> {
    let mut shortcuts = state.shortcuts.lock().unwrap();

    shortcuts.remove(&id).ok_or_else(|| {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Shortcut not found", "id": id})),
        )
    })?;

    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() {
    let port = env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    let addr = format!("0.0.0.0:{}", port);

    let initial_shortcuts: HashMap<String, Shortcut> = default_shortcuts()
        .into_iter()
        .map(|s| (s.id.clone(), s))
        .collect();

    let state = AppState {
        shortcuts: Arc::new(Mutex::new(initial_shortcuts)),
    };

    let app = Router::new()
        .route("/api/health", get(health_check))
        .route("/api/shortcuts", get(get_shortcuts).post(create_shortcut))
        .route("/api/shortcuts/:id", put(update_shortcut).delete(delete_shortcut))
        .nest_service("/", ServeDir::new("public"))
        .layer(CorsLayer::permissive())
        .with_state(state);

    println!("[{}] Server listening on {}", chrono::Local::now(), addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
