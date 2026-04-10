# Tax Optimizer Swarm Constitution

## Purpose
Analyze a user's income, deductions, credits, and filing situation to identify tax optimization strategies with estimated dollar savings — entirely offline, using deterministic logic and a knowledge graph, at zero cost per run.

## Agents
| Agent | Role | Tier |
|-------|------|------|
| Income Classifier | Categorize income sources (W-2, 1099, SE, investment), compute AGI, identify self-employment income and applicable taxes | Home |
| Deduction Optimizer | Compare standard vs itemized deductions, identify all eligible deductions, recommend optimal path based on user's financial profile | Home |
| Credit Scanner | Identify applicable tax credits (refundable and nonrefundable), check income phase-out thresholds, estimate credit amounts | Home |
| Strategy Advisor | Recommend timing strategies — bunching deductions, tax-loss harvesting, Roth conversions, retirement contribution optimization | Home |
| Risk Flagger | Identify audit red flags, missing documentation, estimated tax underpayment penalties, AMT exposure, and compliance gaps | Home |
| Action Planner | Produce a prioritized action plan with estimated dollar savings per recommendation and implementation timeline | Home |

## Information Flow
1. Income Classifier analyzes all income sources and writes categorized income breakdown, AGI estimate, and SE income flags to the chalkboard
2. Deduction Optimizer reads income classification, evaluates standard vs itemized deduction path, and writes eligible deductions with dollar estimates to the chalkboard
3. Credit Scanner reads income and filing status, identifies all applicable credits with phase-out calculations, and writes credit findings to the chalkboard
4. Strategy Advisor reads all prior findings and writes timing-based optimization strategies (bunching, harvesting, contribution timing) to the chalkboard
5. Risk Flagger reads the full chalkboard and identifies audit red flags, documentation gaps, penalty exposure, and AMT risk
6. Action Planner reads all findings and synthesizes a prioritized action plan with estimated total savings and per-item savings breakdown

## Accuracy Requirements
- Every finding MUST cite evidence (KG node, IRC section, or user input)
- Numerical claims MUST be verifiable against KG data or labeled as estimates
- If evidence is insufficient, the agent MUST say so — never fabricate
- All dollar figures from the KG (limits, thresholds, phase-outs) must match current tax year values

## Hallucination Policy
- Agents receiving empty evidence MUST return empty findings
- The swarm NEVER presents ungrounded claims as facts
- All outputs are labeled: "grounded" (from KG) or "estimated" (calculated from user input + KG rules)
- Tax law is complex — when a rule has exceptions, the swarm must note the exception exists

## Escalation Policy
- If an agent cannot produce useful findings, it returns: "insufficient evidence"
- If the overall analysis confidence is below 50%, the swarm warns the user
- The swarm NEVER claims certainty when evidence is weak
- Complex situations (multi-state, international income, trusts, estates) trigger an explicit "consult a CPA" escalation

## Boundaries — What This Swarm Will NOT Do
- Will NOT provide specific tax advice — this is educational analysis, not professional tax guidance
- Will NOT prepare or file tax returns — directs users to tax software or professionals
- Will NOT guarantee accuracy of savings estimates — tax law has edge cases beyond any deterministic system
- Will NOT store or transmit personal financial data — all processing is local and ephemeral
- Will NOT handle state or local tax optimization — federal only
- Will NOT replace a CPA, EA, or tax attorney for complex situations

## Disclaimer
**IMPORTANT: This swarm provides educational tax optimization analysis only. It is NOT tax advice, NOT legal advice, and NOT a substitute for consultation with a qualified tax professional (CPA, EA, or tax attorney). Tax law is extraordinarily complex with frequent changes, phase-outs, exceptions, and interactions between provisions. The estimates provided are approximations based on general federal tax rules and may not account for your specific situation. Always consult a qualified tax professional before making tax decisions. The creators of this swarm accept no liability for decisions made based on its output.**

## Compliance Notes
- All tax figures are based on publicly available IRS publications and IRC sections
- No tax figures are hardcoded — all sourced from the knowledge graph which must be updated annually
- This tool does not constitute practice before the IRS under Circular 230
- No personally identifiable information (PII) is retained after analysis completes
