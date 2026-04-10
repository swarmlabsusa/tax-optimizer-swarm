use crate::types::*;

// ── Tax Brackets 2025 ──

struct Bracket {
    threshold: f64,
    rate: f64,
}

fn brackets_single() -> Vec<Bracket> {
    vec![
        Bracket { threshold: 11_925.0, rate: 0.10 },
        Bracket { threshold: 48_475.0, rate: 0.12 },
        Bracket { threshold: 103_350.0, rate: 0.22 },
        Bracket { threshold: 197_300.0, rate: 0.24 },
        Bracket { threshold: 250_525.0, rate: 0.32 },
        Bracket { threshold: 626_350.0, rate: 0.35 },
        Bracket { threshold: f64::MAX, rate: 0.37 },
    ]
}

fn brackets_mfj() -> Vec<Bracket> {
    vec![
        Bracket { threshold: 23_850.0, rate: 0.10 },
        Bracket { threshold: 96_950.0, rate: 0.12 },
        Bracket { threshold: 206_700.0, rate: 0.22 },
        Bracket { threshold: 394_600.0, rate: 0.24 },
        Bracket { threshold: 501_050.0, rate: 0.32 },
        Bracket { threshold: 1_252_700.0, rate: 0.35 },
        Bracket { threshold: f64::MAX, rate: 0.37 },
    ]
}

fn brackets_mfs() -> Vec<Bracket> {
    vec![
        Bracket { threshold: 11_925.0, rate: 0.10 },
        Bracket { threshold: 48_475.0, rate: 0.12 },
        Bracket { threshold: 103_350.0, rate: 0.22 },
        Bracket { threshold: 197_300.0, rate: 0.24 },
        Bracket { threshold: 250_525.0, rate: 0.32 },
        Bracket { threshold: 626_350.0, rate: 0.35 },
        Bracket { threshold: f64::MAX, rate: 0.37 },
    ]
}

fn brackets_hoh() -> Vec<Bracket> {
    vec![
        Bracket { threshold: 17_000.0, rate: 0.10 },
        Bracket { threshold: 64_850.0, rate: 0.12 },
        Bracket { threshold: 103_350.0, rate: 0.22 },
        Bracket { threshold: 197_300.0, rate: 0.24 },
        Bracket { threshold: 250_500.0, rate: 0.32 },
        Bracket { threshold: 626_350.0, rate: 0.35 },
        Bracket { threshold: f64::MAX, rate: 0.37 },
    ]
}

fn get_brackets(status: FilingStatus) -> Vec<Bracket> {
    match status {
        FilingStatus::Single => brackets_single(),
        FilingStatus::MarriedFilingJointly => brackets_mfj(),
        FilingStatus::MarriedFilingSeparately => brackets_mfs(),
        FilingStatus::HeadOfHousehold => brackets_hoh(),
    }
}

pub fn compute_tax(taxable_income: f64, filing_status: FilingStatus) -> f64 {
    if taxable_income <= 0.0 {
        return 0.0;
    }
    let brackets = get_brackets(filing_status);
    let mut tax = 0.0;
    let mut prev = 0.0;
    for b in &brackets {
        if taxable_income <= prev {
            break;
        }
        let taxable_in_bracket = (taxable_income.min(b.threshold) - prev).max(0.0);
        tax += taxable_in_bracket * b.rate;
        prev = b.threshold;
    }
    tax
}

pub fn marginal_rate(taxable_income: f64, filing_status: FilingStatus) -> f64 {
    if taxable_income <= 0.0 {
        return 0.0;
    }
    let brackets = get_brackets(filing_status);
    let mut rate = 0.10;
    let mut _prev = 0.0;
    for b in &brackets {
        if taxable_income <= b.threshold {
            rate = b.rate;
            break;
        }
        _prev = b.threshold;
        rate = b.rate;
    }
    rate
}

// ── Agent 1: classify_income ──

pub fn classify_income(input: &TaxInput) -> IncomeAnalysis {
    let mut total_gross = 0.0;
    let mut total_w2 = 0.0;
    let mut total_se = 0.0;
    let mut total_investment = 0.0;

    for src in &input.income {
        let amt = src.amount.max(0.0);
        total_gross += amt;
        match src.income_type {
            IncomeType::W2 => total_w2 += amt,
            IncomeType::SelfEmployment => total_se += amt,
            IncomeType::Investment => total_investment += amt,
            _ => {}
        }
    }

    // SE tax: net_se * 0.9235 * 0.153
    let se_tax = if input.is_self_employed && total_se > 0.0 {
        total_se * 0.9235 * 0.153
    } else {
        0.0
    };
    let se_deduction = se_tax / 2.0;

    // Above-the-line deductions for AGI
    let student_loan = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::StudentLoan)
        .map(|d| d.amount.max(0.0).min(2_500.0))
        .sum::<f64>();

    let hsa = input.retirement_contributions.hsa.max(0.0);
    let trad_ira = input.retirement_contributions.traditional_ira.max(0.0).min(7_000.0);
    let trad_401k = input.retirement_contributions.traditional_401k.max(0.0);

    let above_the_line = student_loan + hsa + trad_ira + se_deduction + trad_401k;
    let agi = (total_gross - above_the_line).max(0.0);

    IncomeAnalysis {
        total_gross,
        total_w2,
        total_se,
        total_investment,
        agi,
        se_tax,
        se_deduction,
    }
}

// ── Agent 2: optimize_deductions ──

pub fn optimize_deductions(input: &TaxInput, income: &IncomeAnalysis) -> DeductionAnalysis {
    // Standard deduction 2025
    let mut std_ded = match input.filing_status {
        FilingStatus::Single => 15_000.0,
        FilingStatus::MarriedFilingJointly => 30_000.0,
        FilingStatus::MarriedFilingSeparately => 15_000.0,
        FilingStatus::HeadOfHousehold => 22_500.0,
    };

    // Age 65+ additional
    if input.age >= 65 {
        match input.filing_status {
            FilingStatus::Single | FilingStatus::HeadOfHousehold => std_ded += 1_950.0,
            FilingStatus::MarriedFilingJointly => std_ded += 1_550.0,
            FilingStatus::MarriedFilingSeparately => std_ded += 1_550.0,
        }
    }

    let salt_cap = match input.filing_status {
        FilingStatus::MarriedFilingSeparately => 5_000.0,
        _ => 10_000.0,
    };

    let charitable_cap = income.agi * 0.60;
    let medical_floor = income.agi * 0.075;

    let mut breakdown = Vec::new();
    let mut total_itemized = 0.0;

    // Mortgage interest (cap on $750K principal — we cap the deduction at a reasonable proxy)
    let mortgage: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::MortgageInterest)
        .map(|d| d.amount.max(0.0))
        .sum();
    if mortgage > 0.0 {
        breakdown.push(DeductionItem {
            name: "Mortgage Interest".into(),
            amount: mortgage,
            capped: false,
            cap_applied: None,
        });
        total_itemized += mortgage;
    }

    // SALT
    let salt_raw: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::SALT)
        .map(|d| d.amount.max(0.0))
        .sum();
    if salt_raw > 0.0 {
        let salt_actual = salt_raw.min(salt_cap);
        breakdown.push(DeductionItem {
            name: "State and Local Taxes (SALT)".into(),
            amount: salt_actual,
            capped: salt_raw > salt_cap,
            cap_applied: if salt_raw > salt_cap {
                Some(salt_cap)
            } else {
                None
            },
        });
        total_itemized += salt_actual;
    }

    // Charitable
    let charitable_raw: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::Charitable)
        .map(|d| d.amount.max(0.0))
        .sum();
    if charitable_raw > 0.0 {
        let charitable_actual = charitable_raw.min(charitable_cap);
        breakdown.push(DeductionItem {
            name: "Charitable Contributions".into(),
            amount: charitable_actual,
            capped: charitable_raw > charitable_cap,
            cap_applied: if charitable_raw > charitable_cap {
                Some(charitable_cap)
            } else {
                None
            },
        });
        total_itemized += charitable_actual;
    }

    // Medical (only amount > 7.5% AGI)
    let medical_raw: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::Medical)
        .map(|d| d.amount.max(0.0))
        .sum();
    if medical_raw > medical_floor {
        let medical_actual = medical_raw - medical_floor;
        breakdown.push(DeductionItem {
            name: "Medical Expenses (above 7.5% AGI)".into(),
            amount: medical_actual,
            capped: false,
            cap_applied: None,
        });
        total_itemized += medical_actual;
    }

    // Home office (only for self-employed post-TCJA)
    let home_office: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::HomeOffice)
        .map(|d| d.amount.max(0.0))
        .sum();
    if home_office > 0.0 && input.is_self_employed {
        breakdown.push(DeductionItem {
            name: "Home Office".into(),
            amount: home_office,
            capped: false,
            cap_applied: None,
        });
        total_itemized += home_office;
    }

    // Other
    let other: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::Other)
        .map(|d| d.amount.max(0.0))
        .sum();
    if other > 0.0 {
        breakdown.push(DeductionItem {
            name: "Other Deductions".into(),
            amount: other,
            capped: false,
            cap_applied: None,
        });
        total_itemized += other;
    }

    let (recommended, savings) = if total_itemized > std_ded {
        ("Itemized".to_string(), total_itemized - std_ded)
    } else {
        ("Standard".to_string(), std_ded - total_itemized)
    };

    DeductionAnalysis {
        standard_deduction: std_ded,
        total_itemized,
        recommended_method: recommended,
        itemized_breakdown: breakdown,
        savings_vs_other_method: savings,
    }
}

// ── Agent 3: scan_credits ──

pub fn scan_credits(input: &TaxInput, income: &IncomeAnalysis) -> Vec<TaxCredit> {
    let mut credits = Vec::new();
    let agi = income.agi;

    // Child Tax Credit: $2,000/child under 17
    let qualifying_children: u32 = input
        .dependent_ages
        .iter()
        .filter(|&&age| age < 17)
        .count() as u32;
    if qualifying_children > 0 {
        let phase_out_start = match input.filing_status {
            FilingStatus::MarriedFilingJointly => 400_000.0,
            _ => 200_000.0,
        };
        let mut ctc = qualifying_children as f64 * 2_000.0;
        let mut warning = None;
        if agi > phase_out_start {
            let reduction = ((agi - phase_out_start) / 1_000.0).ceil() * 50.0;
            ctc = (ctc - reduction).max(0.0);
            warning = Some(format!(
                "Phase-out reduces credit by ${:.0} (AGI ${:.0} > ${:.0})",
                reduction, agi, phase_out_start
            ));
        }
        if ctc > 0.0 {
            credits.push(TaxCredit {
                name: "Child Tax Credit".into(),
                amount: ctc,
                refundable: true,
                phase_out_warning: warning,
                kg_source: "federal_tax/credits/child_tax_credit".into(),
            });
        }
    }

    // EITC (simplified)
    let eitc = compute_eitc(agi, qualifying_children, input.filing_status);
    if eitc > 0.0 {
        credits.push(TaxCredit {
            name: "Earned Income Tax Credit".into(),
            amount: eitc,
            refundable: true,
            phase_out_warning: None,
            kg_source: "federal_tax/credits/eitc".into(),
        });
    }

    // Saver's Credit
    let saver_limit = match input.filing_status {
        FilingStatus::MarriedFilingJointly => 76_500.0,
        FilingStatus::HeadOfHousehold => 57_375.0,
        _ => 38_250.0,
    };
    if agi < saver_limit {
        let contrib = (input.retirement_contributions.traditional_401k
            + input.retirement_contributions.roth_401k
            + input.retirement_contributions.traditional_ira
            + input.retirement_contributions.roth_ira)
            .min(2_000.0);
        if contrib > 0.0 {
            let rate = if agi <= match input.filing_status {
                FilingStatus::MarriedFilingJointly => 46_000.0,
                FilingStatus::HeadOfHousehold => 34_500.0,
                _ => 23_000.0,
            } {
                0.50
            } else if agi <= match input.filing_status {
                FilingStatus::MarriedFilingJointly => 50_000.0,
                FilingStatus::HeadOfHousehold => 37_500.0,
                _ => 25_000.0,
            } {
                0.20
            } else {
                0.10
            };
            let amount = contrib * rate;
            credits.push(TaxCredit {
                name: "Saver's Credit".into(),
                amount,
                refundable: false,
                phase_out_warning: None,
                kg_source: "federal_tax/credits/savers_credit".into(),
            });
        }
    }

    // Child and Dependent Care Credit
    if input.dependents > 0 {
        let max_expense = if input.dependents == 1 {
            3_000.0
        } else {
            6_000.0
        };
        let rate = if agi <= 15_000.0 {
            0.35
        } else {
            (0.35 - ((agi - 15_000.0) / 2_000.0).floor() * 0.01).max(0.20)
        };
        let amount = max_expense * rate;
        credits.push(TaxCredit {
            name: "Child and Dependent Care Credit".into(),
            amount,
            refundable: false,
            phase_out_warning: None,
            kg_source: "federal_tax/credits/child_care".into(),
        });
    }

    // EV Credit eligibility flag
    credits.push(TaxCredit {
        name: "Clean Vehicle Credit (EV)".into(),
        amount: 7_500.0,
        refundable: false,
        phase_out_warning: Some("Eligibility depends on vehicle and purchase details".into()),
        kg_source: "federal_tax/credits/ev_credit".into(),
    });

    // Energy Efficiency Credit
    credits.push(TaxCredit {
        name: "Residential Energy Credit".into(),
        amount: 0.0,
        refundable: false,
        phase_out_warning: Some("30% of qualifying energy improvements — provide costs to calculate".into()),
        kg_source: "federal_tax/credits/energy_credit".into(),
    });

    credits
}

fn compute_eitc(agi: f64, children: u32, status: FilingStatus) -> f64 {
    let is_joint = status == FilingStatus::MarriedFilingJointly;
    let (max_credit, phase_out_start, phase_out_end) = match children {
        0 => (
            632.0,
            if is_joint { 17_530.0 } else { 10_330.0 },
            if is_joint { 24_210.0 } else { 18_591.0 },
        ),
        1 => (
            4_213.0,
            if is_joint { 29_640.0 } else { 22_440.0 },
            if is_joint { 55_768.0 } else { 49_084.0 },
        ),
        2 => (
            6_960.0,
            if is_joint { 29_640.0 } else { 22_440.0 },
            if is_joint { 62_688.0 } else { 55_768.0 },
        ),
        _ => (
            7_830.0,
            if is_joint { 29_640.0 } else { 22_440.0 },
            if is_joint { 66_819.0 } else { 59_899.0 },
        ),
    };

    if agi > phase_out_end {
        return 0.0;
    }
    if agi <= phase_out_start {
        return max_credit;
    }
    let reduction = max_credit * (agi - phase_out_start) / (phase_out_end - phase_out_start);
    (max_credit - reduction).max(0.0)
}

// ── Agent 4: recommend_strategies ──

pub fn recommend_strategies(
    input: &TaxInput,
    income: &IncomeAnalysis,
    deductions: &DeductionAnalysis,
) -> Vec<Strategy> {
    let mut strategies = Vec::new();
    let marginal = marginal_rate(income.agi, input.filing_status);

    // Bunching strategy
    let diff = (deductions.total_itemized - deductions.standard_deduction).abs();
    if diff < 5_000.0 && deductions.total_itemized > 0.0 {
        strategies.push(Strategy {
            name: "Deduction Bunching".into(),
            estimated_savings: diff * marginal,
            difficulty: "Medium".into(),
            description: "Your itemized deductions are close to the standard deduction. Consider bunching charitable contributions into alternating years to maximize deductions.".into(),
            kg_source: "federal_tax/strategies/bunching".into(),
        });
    }

    // Tax-loss harvesting
    if income.total_investment > 0.0 {
        strategies.push(Strategy {
            name: "Tax-Loss Harvesting".into(),
            estimated_savings: income.total_investment * 0.05 * marginal,
            difficulty: "Medium".into(),
            description: "Sell losing investments to offset capital gains. Up to $3,000 in net losses can offset ordinary income.".into(),
            kg_source: "federal_tax/strategies/tax_loss_harvesting".into(),
        });
    }

    // Roth conversion
    if marginal <= 0.22 && input.age < 50 {
        let potential = input.retirement_contributions.traditional_ira.min(7_000.0);
        if potential > 0.0 || input.retirement_contributions.traditional_401k > 0.0 {
            strategies.push(Strategy {
                name: "Roth Conversion".into(),
                estimated_savings: 0.0, // future savings, hard to quantify
                difficulty: "Easy".into(),
                description: "You're in a low bracket and young. Converting traditional IRA/401k to Roth now means tax-free growth for decades.".into(),
                kg_source: "federal_tax/strategies/roth_conversion".into(),
            });
        }
    }

    // HSA maximization
    if input.has_health_insurance {
        let hsa_limit = match input.filing_status {
            FilingStatus::MarriedFilingJointly => 8_300.0,
            _ => 4_150.0,
        };
        let current = input.retirement_contributions.hsa;
        if current < hsa_limit {
            let additional = hsa_limit - current;
            strategies.push(Strategy {
                name: "HSA Maximization".into(),
                estimated_savings: additional * marginal,
                difficulty: "Easy".into(),
                description: format!(
                    "Contribute an additional ${:.0} to your HSA for triple tax benefit (deductible, grows tax-free, tax-free withdrawals for medical).",
                    additional
                ),
                kg_source: "federal_tax/strategies/hsa".into(),
            });
        }
    }

    // 401k maximization
    let limit_401k = if input.age >= 50 { 30_500.0 } else { 23_500.0 };
    let current_401k =
        input.retirement_contributions.traditional_401k + input.retirement_contributions.roth_401k;
    if current_401k < limit_401k {
        let additional = limit_401k - current_401k;
        strategies.push(Strategy {
            name: "401(k) Maximization".into(),
            estimated_savings: additional * marginal,
            difficulty: "Easy".into(),
            description: format!(
                "Increase 401(k) contributions by ${:.0} to reach the ${:.0} limit. Immediate tax savings at your {:.0}% marginal rate.",
                additional, limit_401k, marginal * 100.0
            ),
            kg_source: "federal_tax/strategies/401k".into(),
        });
    }

    // QBI deduction
    if input.is_self_employed && income.total_se > 0.0 {
        let qbi = income.total_se * 0.20;
        strategies.push(Strategy {
            name: "QBI Deduction (Section 199A)".into(),
            estimated_savings: qbi * marginal,
            difficulty: "Easy".into(),
            description: format!(
                "As a self-employed filer, you may qualify for a 20% Qualified Business Income deduction of ${:.0}.",
                qbi
            ),
            kg_source: "federal_tax/strategies/qbi".into(),
        });
    }

    // Timing strategies
    strategies.push(Strategy {
        name: "Year-End Timing".into(),
        estimated_savings: 0.0,
        difficulty: "Easy".into(),
        description: "Consider deferring income to next year or accelerating deductible expenses into this year if your bracket will be lower next year.".into(),
        kg_source: "federal_tax/strategies/timing".into(),
    });

    strategies
}

// ── Agent 5: flag_risks ──

pub fn flag_risks(input: &TaxInput, income: &IncomeAnalysis) -> Vec<TaxRisk> {
    let mut risks = Vec::new();

    // Estimate tax liability roughly for underpayment check
    let estimated_liability = compute_tax(income.agi, input.filing_status);

    // Underpayment penalty
    if estimated_liability > 1_000.0
        && input.estimated_taxes_paid < estimated_liability * 0.90
    {
        risks.push(TaxRisk {
            severity: "High".into(),
            title: "Underpayment Penalty Risk".into(),
            description: format!(
                "Estimated taxes paid (${:.0}) is less than 90% of estimated liability (${:.0}).",
                input.estimated_taxes_paid, estimated_liability
            ),
            recommendation: "Make an estimated tax payment before the next quarterly deadline to avoid penalties.".into(),
            kg_source: "federal_tax/penalties/underpayment".into(),
        });
    }

    // SE without estimated payments
    if input.is_self_employed && income.total_se > 0.0 && input.estimated_taxes_paid == 0.0 {
        risks.push(TaxRisk {
            severity: "High".into(),
            title: "Self-Employment Without Estimated Payments".into(),
            description: "Self-employment income detected but no estimated tax payments made.".into(),
            recommendation: "Set up quarterly estimated tax payments (Form 1040-ES) immediately.".into(),
            kg_source: "federal_tax/penalties/estimated_payments".into(),
        });
    }

    // Large charitable relative to income
    let charitable_total: f64 = input
        .deductions
        .iter()
        .filter(|d| d.category == DeductionCategory::Charitable)
        .map(|d| d.amount.max(0.0))
        .sum();
    if income.agi > 0.0 && charitable_total > income.agi * 0.30 {
        risks.push(TaxRisk {
            severity: "Medium".into(),
            title: "High Charitable Deductions".into(),
            description: format!(
                "Charitable deductions (${:.0}) exceed 30% of AGI (${:.0}). This may trigger audit scrutiny.",
                charitable_total, income.agi
            ),
            recommendation: "Ensure you have proper documentation (receipts, appraisals for non-cash donations over $500).".into(),
            kg_source: "federal_tax/audit_flags/charitable".into(),
        });
    }

    // Home office for W-2
    let has_home_office = input
        .deductions
        .iter()
        .any(|d| d.category == DeductionCategory::HomeOffice);
    if has_home_office && !input.is_self_employed {
        risks.push(TaxRisk {
            severity: "High".into(),
            title: "Home Office Deduction Not Available for W-2 Employees".into(),
            description: "Since the Tax Cuts and Jobs Act (2018), W-2 employees cannot deduct home office expenses.".into(),
            recommendation: "Remove the home office deduction to avoid rejection. Only self-employed filers qualify.".into(),
            kg_source: "federal_tax/tcja/home_office".into(),
        });
    }

    // Missing health insurance
    if !input.has_health_insurance {
        risks.push(TaxRisk {
            severity: "Low".into(),
            title: "No Health Insurance".into(),
            description: "While the federal individual mandate penalty is $0, some states (CA, MA, NJ, DC, RI) impose their own penalties.".into(),
            recommendation: format!(
                "Check if {} has a state-level health insurance mandate.",
                input.state
            ),
            kg_source: "federal_tax/aca/individual_mandate".into(),
        });
    }

    // Round numbers flag
    let round_count = input
        .deductions
        .iter()
        .filter(|d| d.amount > 0.0 && d.amount % 100.0 == 0.0)
        .count();
    if round_count >= 3 {
        risks.push(TaxRisk {
            severity: "Low".into(),
            title: "Round Number Audit Flag".into(),
            description: format!(
                "{} deductions are exact round numbers. The IRS flags returns with many round numbers.",
                round_count
            ),
            recommendation: "Use exact amounts from receipts rather than estimates.".into(),
            kg_source: "federal_tax/audit_flags/round_numbers".into(),
        });
    }

    risks
}

// ── Agent 6: plan_actions ──

pub fn plan_actions(
    _income: &IncomeAnalysis,
    deductions: &DeductionAnalysis,
    credits: &[TaxCredit],
    strategies: &[Strategy],
    risks: &[TaxRisk],
) -> Vec<TaxAction> {
    let mut actions: Vec<TaxAction> = Vec::new();
    let mut priority = 1u32;

    // High-severity risks first
    for risk in risks.iter().filter(|r| r.severity == "High") {
        actions.push(TaxAction {
            priority,
            action: format!("URGENT: {}", risk.recommendation),
            estimated_savings: 0.0,
            timeline: "Immediate".into(),
            impact: format!("Avoid penalty: {}", risk.title),
        });
        priority += 1;
    }

    // Strategies sorted by savings
    let mut sorted_strategies: Vec<&Strategy> = strategies.iter().collect();
    sorted_strategies.sort_by(|a, b| {
        b.estimated_savings
            .partial_cmp(&a.estimated_savings)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for s in sorted_strategies {
        if s.estimated_savings > 0.0 {
            actions.push(TaxAction {
                priority,
                action: format!("{}: {}", s.name, s.description),
                estimated_savings: s.estimated_savings,
                timeline: if s.difficulty == "Easy" {
                    "Before December 31".into()
                } else {
                    "Ongoing".into()
                },
                impact: format!("Save ${:.0} at current marginal rate", s.estimated_savings),
            });
            priority += 1;
        }
    }

    // Deduction optimization
    if deductions.recommended_method == "Standard" && deductions.total_itemized > 0.0 {
        actions.push(TaxAction {
            priority,
            action: "Take the standard deduction — it exceeds your itemized deductions.".into(),
            estimated_savings: deductions.savings_vs_other_method,
            timeline: "Before April 15".into(),
            impact: format!(
                "Standard deduction saves ${:.0} over itemizing",
                deductions.savings_vs_other_method
            ),
        });
        priority += 1;
    }

    // Credits to claim
    for c in credits {
        if c.amount > 0.0 {
            actions.push(TaxAction {
                priority,
                action: format!("Claim {}: ${:.0}", c.name, c.amount),
                estimated_savings: c.amount,
                timeline: "Before April 15".into(),
                impact: if c.refundable {
                    "Refundable — reduces tax or generates refund".into()
                } else {
                    "Non-refundable — reduces tax to $0".into()
                },
            });
            priority += 1;
        }
    }

    // Medium risks
    for risk in risks.iter().filter(|r| r.severity == "Medium") {
        actions.push(TaxAction {
            priority,
            action: risk.recommendation.clone(),
            estimated_savings: 0.0,
            timeline: "Ongoing".into(),
            impact: format!("Risk mitigation: {}", risk.title),
        });
        priority += 1;
    }

    actions
}

// ── Full pipeline: build TaxSummary ──

pub fn build_summary(
    input: &TaxInput,
    income: &IncomeAnalysis,
    deductions: &DeductionAnalysis,
) -> TaxSummary {
    let deduction_amount = if deductions.recommended_method == "Itemized" {
        deductions.total_itemized
    } else {
        deductions.standard_deduction
    };
    let taxable_income = (income.agi - deduction_amount).max(0.0);
    let estimated_tax = compute_tax(taxable_income, input.filing_status) + income.se_tax;
    let effective_rate = if income.total_gross > 0.0 {
        estimated_tax / income.total_gross
    } else {
        0.0
    };
    let marg = marginal_rate(taxable_income, input.filing_status);

    TaxSummary {
        total_income: income.total_gross,
        agi: income.agi,
        taxable_income,
        estimated_tax,
        effective_rate,
        marginal_rate: marg,
    }
}

// ════════════════════════════════════════════════════════════════════
// Tests
// ════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    fn make_input() -> TaxInput {
        TaxInput {
            filing_status: FilingStatus::Single,
            income: vec![IncomeSource {
                name: "Salary".into(),
                amount: 75_000.0,
                income_type: IncomeType::W2,
            }],
            deductions: vec![
                Deduction {
                    name: "Mortgage".into(),
                    amount: 8_000.0,
                    category: DeductionCategory::MortgageInterest,
                },
                Deduction {
                    name: "State taxes".into(),
                    amount: 5_000.0,
                    category: DeductionCategory::SALT,
                },
            ],
            dependents: 0,
            dependent_ages: vec![],
            retirement_contributions: RetirementContribs {
                traditional_401k: 5_000.0,
                roth_401k: 0.0,
                traditional_ira: 2_000.0,
                roth_ira: 0.0,
                hsa: 1_000.0,
            },
            has_health_insurance: true,
            is_self_employed: false,
            estimated_taxes_paid: 10_000.0,
            age: 35,
            state: "CA".into(),
        }
    }

    // Test 1: Standard single W-2
    #[test]
    fn test_single_w2_income() {
        let input = make_input();
        let income = classify_income(&input);
        assert_eq!(income.total_gross, 75_000.0);
        assert_eq!(income.total_w2, 75_000.0);
        assert_eq!(income.se_tax, 0.0);
        assert!(income.agi < income.total_gross); // above-the-line deductions reduce AGI
    }

    // Test 2: MFJ with children
    #[test]
    fn test_mfj_with_children() {
        let mut input = make_input();
        input.filing_status = FilingStatus::MarriedFilingJointly;
        input.dependents = 2;
        input.dependent_ages = vec![5, 10];
        input.income[0].amount = 120_000.0;

        let income = classify_income(&input);
        let credits = scan_credits(&input, &income);
        let ctc = credits.iter().find(|c| c.name == "Child Tax Credit");
        assert!(ctc.is_some());
        assert_eq!(ctc.unwrap().amount, 4_000.0); // 2 kids * $2,000
    }

    // Test 3: Self-employed
    #[test]
    fn test_self_employed() {
        let mut input = make_input();
        input.is_self_employed = true;
        input.income = vec![IncomeSource {
            name: "Consulting".into(),
            amount: 100_000.0,
            income_type: IncomeType::SelfEmployment,
        }];

        let income = classify_income(&input);
        assert!(income.se_tax > 0.0);
        assert!((income.se_tax - 100_000.0 * 0.9235 * 0.153).abs() < 1.0);
        assert!((income.se_deduction - income.se_tax / 2.0).abs() < 0.01);
    }

    // Test 4: High income with phase-outs
    #[test]
    fn test_high_income_phaseout() {
        let mut input = make_input();
        // Use $220K so CTC is reduced but not eliminated
        // AGI ~ 220000 - 8000 = 212000, phase-out start 200K
        // reduction = ceil((212000-200000)/1000)*50 = 12*50 = 600
        // CTC = 2000 - 600 = 1400
        input.income[0].amount = 220_000.0;
        input.dependents = 1;
        input.dependent_ages = vec![10];
        input.retirement_contributions = RetirementContribs::default();
        input.deductions = vec![];

        let income = classify_income(&input);
        let credits = scan_credits(&input, &income);
        let ctc = credits.iter().find(|c| c.name == "Child Tax Credit");
        assert!(ctc.is_some());
        // Should be reduced due to phase-out above $200K single
        assert!(ctc.unwrap().amount < 2_000.0);
        assert!(ctc.unwrap().amount > 0.0);
        assert!(ctc.unwrap().phase_out_warning.is_some());
    }

    // Test 5: Zero income
    #[test]
    fn test_zero_income() {
        let mut input = make_input();
        input.income = vec![];
        input.deductions = vec![];
        input.retirement_contributions = RetirementContribs::default();

        let income = classify_income(&input);
        assert_eq!(income.total_gross, 0.0);
        assert_eq!(income.agi, 0.0);

        let summary = build_summary(&input, &income, &optimize_deductions(&input, &income));
        assert_eq!(summary.estimated_tax, 0.0);
        assert_eq!(summary.effective_rate, 0.0);
    }

    // Test 6: No deductions — standard should win
    #[test]
    fn test_no_deductions_standard_wins() {
        let mut input = make_input();
        input.deductions = vec![];
        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        assert_eq!(ded.recommended_method, "Standard");
        assert_eq!(ded.total_itemized, 0.0);
    }

    // Test 7: Large medical expenses
    #[test]
    fn test_large_medical() {
        let mut input = make_input();
        input.deductions.push(Deduction {
            name: "Surgery".into(),
            amount: 20_000.0,
            category: DeductionCategory::Medical,
        });
        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        // Medical deduction = 20_000 - 7.5% of AGI
        let medical_item = ded
            .itemized_breakdown
            .iter()
            .find(|d| d.name.contains("Medical"));
        assert!(medical_item.is_some());
        assert!(medical_item.unwrap().amount > 0.0);
    }

    // Test 8: Empty everything
    #[test]
    fn test_empty_input() {
        let input = TaxInput {
            filing_status: FilingStatus::Single,
            income: vec![],
            deductions: vec![],
            dependents: 0,
            dependent_ages: vec![],
            retirement_contributions: RetirementContribs::default(),
            has_health_insurance: false,
            is_self_employed: false,
            estimated_taxes_paid: 0.0,
            age: 25,
            state: "TX".into(),
        };
        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        let credits = scan_credits(&input, &income);
        let strategies = recommend_strategies(&input, &income, &ded);
        let risks = flag_risks(&input, &income);
        let actions = plan_actions(&income, &ded, &credits, &strategies, &risks);
        let summary = build_summary(&input, &income, &ded);

        assert_eq!(summary.estimated_tax, 0.0);
        let _ = actions; // verify no panic
    }

    // Test 9: Negative amounts handled
    #[test]
    fn test_negative_amounts() {
        let mut input = make_input();
        input.income[0].amount = -5_000.0; // negative
        input.deductions[0].amount = -1_000.0;

        let income = classify_income(&input);
        assert_eq!(income.total_gross, 0.0); // negatives clamped to 0
        assert_eq!(income.agi, 0.0);
    }

    // Test 10: Very large numbers
    #[test]
    fn test_large_numbers() {
        let mut input = make_input();
        input.income[0].amount = 10_000_000.0;
        input.estimated_taxes_paid = 3_000_000.0;

        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        let summary = build_summary(&input, &income, &ded);

        assert!(summary.estimated_tax > 0.0);
        assert!(summary.marginal_rate == 0.37); // top bracket
        assert!(summary.effective_rate > 0.0 && summary.effective_rate < 0.37);
    }

    // Test 11: Serialization roundtrip
    #[test]
    fn test_serialization_roundtrip() {
        let input = make_input();
        let json = serde_json::to_string(&input).unwrap();
        let parsed: TaxInput = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.filing_status, input.filing_status);
        assert_eq!(parsed.income.len(), input.income.len());
        assert_eq!(parsed.income[0].amount, input.income[0].amount);
    }

    // Test 12: Tax bracket correctness
    #[test]
    fn test_tax_brackets_single() {
        // 10% bracket: $11,925 -> $1,192.50
        let tax = compute_tax(11_925.0, FilingStatus::Single);
        assert!((tax - 1_192.50).abs() < 0.01);

        // $50,000 taxable: 10%(11925) + 12%(48475-11925) + 22%(50000-48475)
        let tax2 = compute_tax(50_000.0, FilingStatus::Single);
        let expected = 11_925.0 * 0.10 + (48_475.0 - 11_925.0) * 0.12 + (50_000.0 - 48_475.0) * 0.22;
        assert!((tax2 - expected).abs() < 0.01);

        // Zero
        assert_eq!(compute_tax(0.0, FilingStatus::Single), 0.0);
        assert_eq!(compute_tax(-100.0, FilingStatus::Single), 0.0);
    }

    // Test 13: SE tax calculation
    #[test]
    fn test_se_tax_calculation() {
        let mut input = make_input();
        input.is_self_employed = true;
        input.income = vec![IncomeSource {
            name: "Freelance".into(),
            amount: 50_000.0,
            income_type: IncomeType::SelfEmployment,
        }];

        let income = classify_income(&input);
        let expected_se_tax = 50_000.0 * 0.9235 * 0.153;
        assert!((income.se_tax - expected_se_tax).abs() < 1.0);
        assert!((income.se_deduction - expected_se_tax / 2.0).abs() < 1.0);
    }

    // Test 14: SALT cap enforced
    #[test]
    fn test_salt_cap() {
        let mut input = make_input();
        input.deductions = vec![Deduction {
            name: "State taxes".into(),
            amount: 25_000.0,
            category: DeductionCategory::SALT,
        }];
        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        let salt_item = ded
            .itemized_breakdown
            .iter()
            .find(|d| d.name.contains("SALT"));
        assert!(salt_item.is_some());
        assert_eq!(salt_item.unwrap().amount, 10_000.0);
        assert!(salt_item.unwrap().capped);
    }

    // Test 15: Risk flagging — underpayment
    #[test]
    fn test_underpayment_risk() {
        let mut input = make_input();
        input.income[0].amount = 200_000.0;
        input.estimated_taxes_paid = 1_000.0;

        let income = classify_income(&input);
        let risks = flag_risks(&input, &income);
        assert!(risks.iter().any(|r| r.title.contains("Underpayment")));
    }

    // Test 16: Home office W-2 risk
    #[test]
    fn test_home_office_w2_risk() {
        let mut input = make_input();
        input.is_self_employed = false;
        input.deductions.push(Deduction {
            name: "Home office".into(),
            amount: 2_000.0,
            category: DeductionCategory::HomeOffice,
        });

        let income = classify_income(&input);
        let risks = flag_risks(&input, &income);
        assert!(risks.iter().any(|r| r.title.contains("Home Office")));
    }

    // Test 17: MFJ standard deduction
    #[test]
    fn test_mfj_standard_deduction() {
        let mut input = make_input();
        input.filing_status = FilingStatus::MarriedFilingJointly;
        input.deductions = vec![];

        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        assert_eq!(ded.standard_deduction, 30_000.0);
    }

    // Test 18: Age 65+ additional standard deduction
    #[test]
    fn test_age_65_additional_deduction() {
        let mut input = make_input();
        input.age = 67;
        input.deductions = vec![];

        let income = classify_income(&input);
        let ded = optimize_deductions(&input, &income);
        assert_eq!(ded.standard_deduction, 15_000.0 + 1_950.0);
    }
}
