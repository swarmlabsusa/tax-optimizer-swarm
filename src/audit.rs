use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLog {
    pub run_id: String,
    pub timestamp: String,
    pub agents: Vec<AgentAuditEntry>,
    pub summary: AuditSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentAuditEntry {
    pub agent_name: String,
    pub role: String,
    pub tier: String,
    pub model_used: String,
    pub elapsed_ms: u64,
    pub findings_count: usize,
    pub escalated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditSummary {
    pub total_findings: usize,
    pub total_elapsed_ms: u64,
    pub total_cost: String,
    pub zero_finding_agents: Vec<String>,
    pub tier: String,
}

pub struct AuditBuilder {
    run_id: String,
    start: std::time::Instant,
    entries: Vec<AgentAuditEntry>,
}

impl AuditBuilder {
    pub fn new() -> Self {
        Self {
            run_id: uuid::Uuid::new_v4().to_string(),
            start: std::time::Instant::now(),
            entries: Vec::new(),
        }
    }

    pub fn log_agent(&mut self, name: &str, role: &str, findings_count: usize, elapsed_ms: u64) {
        self.entries.push(AgentAuditEntry {
            agent_name: name.into(),
            role: role.into(),
            tier: "Tier 0".into(),
            model_used: "none (deterministic)".into(),
            elapsed_ms,
            findings_count,
            escalated: false,
        });
    }

    pub fn finalize(self) -> AuditLog {
        let total_findings: usize = self.entries.iter().map(|e| e.findings_count).sum();
        let total_elapsed = self.start.elapsed().as_millis() as u64;
        let zero_agents: Vec<String> = self
            .entries
            .iter()
            .filter(|e| e.findings_count == 0)
            .map(|e| e.agent_name.clone())
            .collect();

        AuditLog {
            run_id: self.run_id,
            timestamp: chrono_now(),
            agents: self.entries,
            summary: AuditSummary {
                total_findings,
                total_elapsed_ms: total_elapsed,
                total_cost: "$0.00".into(),
                zero_finding_agents: zero_agents,
                tier: "Tier 0 (Deterministic)".into(),
            },
        }
    }
}

pub fn save_audit(log: &AuditLog, output_dir: &Path) {
    let _ = std::fs::create_dir_all(output_dir);
    let path = output_dir.join(format!("{}_audit.json", log.run_id));
    if let Ok(json) = serde_json::to_string_pretty(log) {
        let _ = std::fs::write(path, json);
    }
}

fn chrono_now() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{}", now)
}
