mod agents;
mod audit;
mod types;

use axum::{
    extract::Json,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use std::path::Path;
use tower_http::cors::{Any, CorsLayer};

use agents::*;
use audit::*;
use types::*;

// ── Handlers ──

async fn serve_ui() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, r#"{"status":"healthy","tier":"0","cost_per_run":"$0.00"}"#)
}

#[derive(serde::Serialize)]
struct AnalyzeResponse {
    analysis: TaxAnalysis,
    audit: AuditLog,
}

async fn analyze(Json(input): Json<TaxInput>) -> impl IntoResponse {
    let mut auditor = AuditBuilder::new();

    // Agent 1: classify income
    let t0 = std::time::Instant::now();
    let income = classify_income(&input);
    auditor.log_agent("classify_income", "Income Classifier", 1, t0.elapsed().as_millis() as u64);

    // Agent 2: optimize deductions
    let t1 = std::time::Instant::now();
    let deductions = optimize_deductions(&input, &income);
    auditor.log_agent(
        "optimize_deductions",
        "Deduction Optimizer",
        deductions.itemized_breakdown.len(),
        t1.elapsed().as_millis() as u64,
    );

    // Agent 3: scan credits
    let t2 = std::time::Instant::now();
    let credits = scan_credits(&input, &income);
    auditor.log_agent("scan_credits", "Credit Scanner", credits.len(), t2.elapsed().as_millis() as u64);

    // Agent 4: recommend strategies
    let t3 = std::time::Instant::now();
    let strategies = recommend_strategies(&input, &income, &deductions);
    auditor.log_agent(
        "recommend_strategies",
        "Strategy Advisor",
        strategies.len(),
        t3.elapsed().as_millis() as u64,
    );

    // Agent 5: flag risks
    let t4 = std::time::Instant::now();
    let risks = flag_risks(&input, &income);
    auditor.log_agent("flag_risks", "Risk Flagger", risks.len(), t4.elapsed().as_millis() as u64);

    // Agent 6: plan actions
    let t5 = std::time::Instant::now();
    let action_plan = plan_actions(&income, &deductions, &credits, &strategies, &risks);
    auditor.log_agent("plan_actions", "Action Planner", action_plan.len(), t5.elapsed().as_millis() as u64);

    // Build summary
    let tax_summary = build_summary(&input, &income, &deductions);

    let analysis = TaxAnalysis {
        income_analysis: income,
        deduction_analysis: deductions,
        credits,
        strategies,
        risks,
        action_plan,
        tax_summary,
    };

    let audit_log = auditor.finalize();
    save_audit(&audit_log, Path::new("output"));

    (StatusCode::OK, Json(AnalyzeResponse {
        analysis,
        audit: audit_log,
    }))
}

// ── Main ──

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info".into()),
        )
        .init();

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(serve_ui))
        .route("/analyze", post(analyze))
        .route("/health", get(health))
        .layer(cors);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3202);

    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("Tax Optimizer Swarm listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
