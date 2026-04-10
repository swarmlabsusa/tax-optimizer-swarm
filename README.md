# Tax Optimizer Swarm

**[TIER 0: FREE — No GPU Required]**

6 AI specialists analyze your income, deductions, credits, and filing situation to find tax optimization strategies with estimated dollar savings. Runs entirely offline. No model, no API, no GPU. Pure math.

## Quick Start

```bash
git clone https://github.com/swarmlabsusa/tax-optimizer-swarm
cd tax-optimizer-swarm
cargo run --release
# Open http://localhost:3202
```

No Ollama, no Python, no Docker, no API keys.

## What It Does

Enter your income, deductions, dependents, and retirement contributions. Six specialists run in sequence:

1. **Income Classifier** — categorizes income by IRS type (W-2, 1099, investment), computes AGI, calculates self-employment tax
2. **Deduction Optimizer** — compares standard vs itemized deductions with SALT cap enforcement, medical floor, mortgage limits, and age 65+ adjustments
3. **Credit Scanner** — identifies eligible tax credits (Child Tax Credit, EITC, Saver's Credit, education, EV, energy) with phase-out warnings
4. **Strategy Advisor** — recommends optimization strategies (bunching, tax-loss harvesting, Roth conversion, HSA/401k maximization, QBI deduction)
5. **Risk Flagger** — identifies audit red flags, underpayment penalties, compliance gaps
6. **Action Planner** — builds a prioritized action plan with estimated dollar savings and deadlines

Total analysis time: under 1 second. Cost: $0.00.

## How It Works

```
User Input (income, deductions, dependents, retirement, filing status)
    |
    v
[Income Classifier] — W-2/1099/investment breakdown, AGI, SE tax
    |
    v
[Deduction Optimizer] — standard vs itemized, SALT cap, medical floor
    |
    v
[Credit Scanner] — CTC, EITC, education, saver's, EV, energy credits
    |
    v
[Strategy Advisor] — bunching, harvesting, Roth, HSA/401k, QBI
    |
    v
[Risk Flagger] — audit triggers, underpayment, compliance gaps
    |
    v
[Action Planner] — prioritized steps with dollar savings and deadlines
    |
    v
Tax Report (web UI at localhost:3202)
```

Every recommendation traces to a knowledge graph node or a mathematical computation using 2025 IRS tax tables. No language model is involved. No hallucination is possible.

## Knowledge Graph

42 nodes, 94 typed edges covering US federal tax optimization:
- Deductions (standard, itemized, SALT, mortgage, charitable, medical, student loan, HSA, IRA, 401k)
- Credits (CTC, EITC, education, saver's, child care, EV, energy, adoption, premium tax)
- Strategies (bunching, tax-loss harvesting, Roth conversion, QBI, timing)
- Filing (statuses, brackets, marginal vs effective rates, AMT, NIIT)
- Risk (audit flags, underpayment penalties, record keeping)

## Numbers

- 6 agents, sequential pipeline
- 42 KG nodes, 94 typed edges
- 18 tests, all passing
- Under 1 second per analysis
- $0.00 per run, forever
- 2025 tax brackets and limits
- Zero external dependencies at runtime

## Important Disclaimer

This tool provides educational tax analysis based on general federal tax principles and 2025 IRS figures. **It is not tax advice.** Tax law is complex and situation-dependent. Consult a CPA, EA, or tax attorney for filing decisions. This tool does not file taxes, does not guarantee accuracy, and does not consider state taxes. All analysis runs locally on your machine — no data is sent anywhere.

## License

MIT

Built with [Swarm Engine](https://github.com/swarmlabsusa/swarm-engine) by [Swarm Labs USA](https://swarmlabsusa.com)
