use axum::{routing::post, Json, Router, http::StatusCode};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tokio::time::sleep;

#[derive(Deserialize)]
struct CalculationTask {
    mm_id: i32,M
    area: f64,
    factor: f64,
}

#[derive(Serialize)]
struct CalculationResponse {
    mm_id: i32,
    calculated_population: f64,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new().route("/calculate", post(start_calculation));

    println!("🦀 Rust-сервис запущен на http://localhost:8081");
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8081").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn start_calculation(Json(payload): Json<CalcTask>) -> StatusCode {
    tokio::spawn(async move {
        println!("⚙️ Начинаем долгий расчет для ID: {}", payload.mm_id);

        sleep(Duration::from_secs(10)).await;

        let result = payload.area * payload.factor;

        let client = reqwest::Client::new();
        let res = client.post("http://localhost:8080/api/callback/async-result")
            .header("X-Secret-Key", "TOKEN123")
            .json(&CalcResult {
                mm_id: payload.mm_id,
                calculated_population: result_value,
            })
            .send()
            .await;

        match res {
            Ok(_) => println!("✅ Результат для {} отправлен в Go", payload.mm_id),
            Err(e) => eprintln!("❌ Ошибка отправки: {}", e),
        }
    });

    StatusCode::ACCEPTED
}