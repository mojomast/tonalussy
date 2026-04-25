use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tower::ServiceExt;

#[path = "../src/main.rs"]
mod server;

#[tokio::test]
async fn circle_endpoint_returns_twelve_nodes() {
    let response = server::app()
        .oneshot(
            Request::builder()
                .uri("/api/circle")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(value["nodes"].as_array().unwrap().len(), 12);
}

#[tokio::test]
async fn analyze_endpoint_maps_roman_numerals() {
    let body = json!({"key":"C", "progression":["C","G","Am","F"]}).to_string();
    let response = server::app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/analyze")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    let romans: Vec<_> = value["chords"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["roman"].as_str().unwrap())
        .collect();
    assert_eq!(romans, vec!["I", "V", "vi", "IV"]);
}

#[tokio::test]
async fn transpose_endpoint_preserves_function() {
    let body = json!({"from_key":"C", "to_key":"Eb", "progression":["C","G","Am","F"]}).to_string();
    let response = server::app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/transpose")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["transposed"], json!(["Eb", "Bb", "Cm", "Ab"]));
    assert_eq!(value["roman"], json!(["I", "V", "vi", "IV"]));
}

#[tokio::test]
async fn grade_endpoint_accepts_cadence_answer() {
    let body = json!({"exercise_type":"cadence", "key":"C", "progression":["Dm","G","C"], "answer":["authentic"]}).to_string();
    let response = server::app()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/grade")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(value["correct"], true);
}
