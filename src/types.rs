use serde::{Deserialize, Serialize};

// ── Filing Status ──

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilingStatus {
    Single,
    MarriedFilingJointly,
    MarriedFilingSeparately,
    HeadOfHousehold,
}

// ── Income ──

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IncomeType {
    W2,
    SelfEmployment,
    Investment,
    Rental,
    Retirement,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeSource {
    pub name: String,
    pub amount: f64,
    pub income_type: IncomeType,
}

// ── Deductions ──

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeductionCategory {
    MortgageInterest,
    SALT,
    Charitable,
    Medical,
    StudentLoan,
    HomeOffice,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Deduction {
    pub name: String,
    pub amount: f64,
    pub category: DeductionCategory,
}

// ── Retirement Contributions ──

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RetirementContribs {
    pub traditional_401k: f64,
    pub roth_401k: f64,
    pub traditional_ira: f64,
    pub roth_ira: f64,
    pub hsa: f64,
}

// ── Input ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxInput {
    pub filing_status: FilingStatus,
    pub income: Vec<IncomeSource>,
    pub deductions: Vec<Deduction>,
    pub dependents: u32,
    pub dependent_ages: Vec<u32>,
    pub retirement_contributions: RetirementContribs,
    pub has_health_insurance: bool,
    pub is_self_employed: bool,
    pub estimated_taxes_paid: f64,
    pub age: u32,
    pub state: String,
}

// ── Output structs ──

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomeAnalysis {
    pub total_gross: f64,
    pub total_w2: f64,
    pub total_se: f64,
    pub total_investment: f64,
    pub agi: f64,
    pub se_tax: f64,
    pub se_deduction: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeductionItem {
    pub name: String,
    pub amount: f64,
    pub capped: bool,
    pub cap_applied: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeductionAnalysis {
    pub standard_deduction: f64,
    pub total_itemized: f64,
    pub recommended_method: String,
    pub itemized_breakdown: Vec<DeductionItem>,
    pub savings_vs_other_method: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxCredit {
    pub name: String,
    pub amount: f64,
    pub refundable: bool,
    pub phase_out_warning: Option<String>,
    pub kg_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Strategy {
    pub name: String,
    pub estimated_savings: f64,
    pub difficulty: String,
    pub description: String,
    pub kg_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxRisk {
    pub severity: String,
    pub title: String,
    pub description: String,
    pub recommendation: String,
    pub kg_source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAction {
    pub priority: u32,
    pub action: String,
    pub estimated_savings: f64,
    pub timeline: String,
    pub impact: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxSummary {
    pub total_income: f64,
    pub agi: f64,
    pub taxable_income: f64,
    pub estimated_tax: f64,
    pub effective_rate: f64,
    pub marginal_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaxAnalysis {
    pub income_analysis: IncomeAnalysis,
    pub deduction_analysis: DeductionAnalysis,
    pub credits: Vec<TaxCredit>,
    pub strategies: Vec<Strategy>,
    pub risks: Vec<TaxRisk>,
    pub action_plan: Vec<TaxAction>,
    pub tax_summary: TaxSummary,
}
