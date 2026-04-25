use axum::extract::Query;
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tonal::{
    analyze_progression, circle_of_fifths, diatonic_triads, generate_exercise, grade_exercise,
    transpose_progression, AnalyzeRequest, ExerciseRequest, GradeRequest, Key, TonalError,
    TransposeRequest,
};

#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

#[derive(Debug, Deserialize)]
struct KeyQuery {
    key: Option<String>,
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind Tonal server");
    println!("Tonal harmony web app listening on http://{addr}");
    axum::serve(listener, app()).await.expect("serve Tonal app");
}

pub fn app() -> Router {
    Router::new()
        .route("/", get(home))
        .route("/health", get(health))
        .route("/api/circle", get(api_circle))
        .route("/api/key", get(api_key))
        .route("/api/analyze", post(api_analyze))
        .route("/api/transpose", post(api_transpose))
        .route("/api/exercise", post(api_exercise))
        .route("/api/grade", post(api_grade))
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"ok": true, "service": "tonal"}))
}

async fn home() -> Html<&'static str> {
    Html(HOME_HTML)
}

async fn api_circle() -> Json<tonal::CircleMap> {
    Json(circle_of_fifths())
}

async fn api_key(
    Query(query): Query<KeyQuery>,
) -> Result<Json<Vec<tonal::DiatonicChord>>, ApiError> {
    let key = Key::parse(query.key.as_deref().unwrap_or("C"))?;
    Ok(Json(diatonic_triads(&key)))
}

async fn api_analyze(
    Json(req): Json<AnalyzeRequest>,
) -> Result<Json<tonal::ProgressionAnalysis>, ApiError> {
    Ok(Json(analyze_progression(&req.key, &req.progression)?))
}

async fn api_transpose(
    Json(req): Json<TransposeRequest>,
) -> Result<Json<tonal::Transposition>, ApiError> {
    Ok(Json(transpose_progression(
        &req.from_key,
        &req.to_key,
        &req.progression,
    )?))
}

async fn api_exercise(Json(req): Json<ExerciseRequest>) -> Result<Json<tonal::Exercise>, ApiError> {
    Ok(Json(generate_exercise(req)?))
}

async fn api_grade(Json(req): Json<GradeRequest>) -> Result<Json<tonal::GradeResult>, ApiError> {
    Ok(Json(grade_exercise(req)?))
}

#[derive(Debug)]
struct ApiError(TonalError);

impl From<TonalError> for ApiError {
    fn from(value: TonalError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self.0 {
            TonalError::InvalidPitch(_)
            | TonalError::InvalidChord(_)
            | TonalError::InvalidKey(_)
            | TonalError::InvalidMode(_)
            | TonalError::EmptyProgression => StatusCode::BAD_REQUEST,
        };
        (
            status,
            Json(ErrorBody {
                error: self.0.to_string(),
            }),
        )
            .into_response()
    }
}

const HOME_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
  <title>Tonal — Functional Harmony Practice</title>
  <style>
    :root { color-scheme: dark; --bg:#0d1021; --card:#171b35; --ink:#f5f7ff; --muted:#aeb7d9; --accent:#8fd3ff; --tonic:#54d68a; --sub:#61a8ff; --dom:#ff6b79; }
    body { margin:0; font-family: ui-sans-serif, system-ui, -apple-system, Segoe UI, sans-serif; background: radial-gradient(circle at top, #202654, var(--bg)); color:var(--ink); }
    main { max-width:1100px; margin:auto; padding:42px 20px; }
    h1 { font-size: clamp(2.4rem, 6vw, 5rem); margin:0 0 8px; letter-spacing:-.05em; }
    h2 { margin-top:0; }
    .hero { display:grid; grid-template-columns:1.2fr .8fr; gap:24px; align-items:center; }
    .card { background: rgba(23,27,53,.88); border:1px solid rgba(255,255,255,.12); border-radius:24px; padding:24px; box-shadow:0 18px 50px rgba(0,0,0,.3); }
    .muted { color:var(--muted); line-height:1.6; }
    .wheel { display:grid; grid-template-columns: repeat(4, 1fr); gap:10px; }
    .key { border:1px solid rgba(143,211,255,.28); background:#11162f; padding:12px; border-radius:14px; text-align:center; }
    .pill { display:inline-block; padding:5px 10px; border-radius:999px; margin:4px; font-weight:700; }
    .tonic { background: color-mix(in srgb, var(--tonic), transparent 75%); color:var(--tonic); }
    .sub { background: color-mix(in srgb, var(--sub), transparent 75%); color:var(--sub); }
    .dom { background: color-mix(in srgb, var(--dom), transparent 75%); color:var(--dom); }
    input, textarea, button { font:inherit; border-radius:12px; border:1px solid rgba(255,255,255,.16); padding:10px 12px; }
    input, textarea { width:100%; box-sizing:border-box; background:#0b0f24; color:var(--ink); }
    button { background:linear-gradient(135deg,#8fd3ff,#b69cff); color:#091022; font-weight:800; cursor:pointer; border:0; }
    pre { white-space:pre-wrap; background:#090d1f; padding:16px; border-radius:16px; overflow:auto; }
    .grid { display:grid; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); gap:18px; margin-top:20px; }
    @media (max-width: 760px) { .hero { grid-template-columns: 1fr; } }
  </style>
</head>
<body>
<main>
  <section class="hero">
    <div>
      <h1>Tonal</h1>
      <p class="muted">A Rust web app for learning functional harmony as a map: tonic is home, dominant is gravity, subdominant is departure, and Roman numerals are the blueprint that survives transposition.</p>
      <p><span class="pill tonic">I / vi = tonic</span><span class="pill sub">ii / IV = subdominant</span><span class="pill dom">V / vii° = dominant</span></p>
    </div>
    <div class="card">
      <h2>Circle of fifths</h2>
      <div id="wheel" class="wheel"></div>
    </div>
  </section>

  <section class="grid">
    <div class="card">
      <h2>Analyze a progression</h2>
      <label>Key <input id="key" value="C" /></label><br><br>
      <label>Chords <input id="prog" value="C G Am F" /></label><br><br>
      <button onclick="analyze()">Analyze</button>
      <pre id="analysis">Try I–V–vi–IV or D7 G C.</pre>
    </div>
    <div class="card">
      <h2>Transpose</h2>
      <label>From <input id="from" value="C" /></label><br><br>
      <label>To <input id="to" value="Eb" /></label><br><br>
      <button onclick="transpose()">Transpose current chords</button>
      <pre id="transposed"></pre>
    </div>
    <div class="card">
      <h2>Practice</h2>
      <button onclick="exercise()">Generate cadence exercise</button>
      <pre id="exercise"></pre>
    </div>
  </section>
</main>
<script>
async function json(url, body) {
  const res = await fetch(url, {method:'POST', headers:{'content-type':'application/json'}, body:JSON.stringify(body)});
  return JSON.stringify(await res.json(), null, 2);
}
function chords() { return document.getElementById('prog').value.split(/[\s,]+/).filter(Boolean); }
async function analyze() { analysis.textContent = await json('/api/analyze', {key:key.value, progression:chords()}); }
async function transpose() { transposed.textContent = await json('/api/transpose', {from_key:from.value, to_key:to.value, progression:chords()}); }
async function exercise() { document.getElementById('exercise').textContent = await json('/api/exercise', {exercise_type:'cadence', key:key.value, seed:Math.floor(Math.random()*4)}); }
fetch('/api/circle').then(r=>r.json()).then(c => { wheel.innerHTML = c.nodes.map(n => `<div class="key"><b>${n.major}</b><br><small>${n.relative_minor}</small></div>`).join(''); });
</script>
</body>
</html>"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_can_be_built_without_panic() {
        let _ = app();
    }
}
