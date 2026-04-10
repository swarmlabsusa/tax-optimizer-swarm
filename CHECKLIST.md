# Swarm Build Checklist

Every swarm MUST pass every item before shipping. No exceptions.
This is the quality gate. Skip nothing.

---

## Phase 1: Foundation

### 1.1 Manifest
- [ ] `swarm.toml` manifest file exists in repo root
- [ ] Tier declared (Home / Business / Enterprise)
- [ ] All required knowledge graphs listed
- [ ] All required models listed with VRAM requirements
- [ ] All required API providers listed (empty for Tier 0/1)
- [ ] Input schema documented (what the user provides)
- [ ] Output schema documented (what the swarm returns)
- [ ] Estimated time per task documented
- [ ] Cost per task documented

### 1.2 Constitution
- [ ] `constitution.md` exists in `config/`
- [ ] Defines the swarm's purpose in one sentence
- [ ] Lists all agents and their roles
- [ ] Defines information flow (who reads whose findings)
- [ ] States what the swarm will NOT do (boundaries)
- [ ] States accuracy requirements (e.g., "all numerical claims must be verifiable")
- [ ] States source requirements (e.g., "every finding must cite evidence")
- [ ] Defines hallucination policy (what happens when a claim can't be grounded)
- [ ] Defines escalation policy (when to admit "I don't know")
- [ ] Includes legal disclaimer appropriate to domain
- [ ] Reviewed for domain-specific compliance (HIPAA, FDCPA, SEC, etc.)

### 1.3 Knowledge Graphs
- [ ] Domain KG exists in `knowledge_graphs/{domain}.jsonld`
- [ ] KG has minimum 40 nodes (use `deep_research` to mine if needed)
- [ ] KG has typed edges (not just nodes — edges create reasoning paths)
- [ ] KG has been adversarially validated (no contradictions unresolved)
- [ ] Binary graph built (`build_binary_graphs`)
- [ ] Bloom filter generated
- [ ] Term index populated
- [ ] KG source documented (mined from model? scraped? expert-written?)

---

## Phase 2: Agents

### 2.1 Agent Cartridges
Every agent MUST have a cartridge. No agent runs without one.

- [ ] `cartridges/agents/{agent_name}.md` exists for EVERY agent
- [ ] Each cartridge contains:
  - [ ] Role definition (one sentence: "You are a...")
  - [ ] Strict rules (numbered, specific, enforceable)
  - [ ] Input format (what this agent receives)
  - [ ] Output format (exact JSON schema)
  - [ ] Evidence requirements (must cite, must quote, must ground)
  - [ ] Hallucination guard ("If evidence is empty, respond with empty findings")
  - [ ] Domain boundaries ("Do NOT discuss topics outside {domain}")
  - [ ] Maximum findings cap (prevent rambling)
- [ ] Each cartridge has been tested with at least 3 different inputs
- [ ] Each cartridge produces parseable JSON output consistently

### 2.2 Model Cartridges
If the swarm uses a local model, it needs a model cartridge.

- [ ] `cartridges/models/{model_name}.md` exists for each required model
- [ ] Documents: model name, parameter count, quantization, VRAM requirement
- [ ] Documents: what this model is good at (synthesis, classification, etc.)
- [ ] Documents: what this model is BAD at (math, long reasoning, etc.)
- [ ] Documents: temperature settings per task type
- [ ] Documents: max token limits per task type
- [ ] Documents: known failure modes and workarounds
- [ ] Fallback model specified (e.g., 7B falls back to 3B)
- [ ] Verified: model produces valid JSON at temperature 0.0-0.1

### 2.3 Agent Benchmarks
Every agent MUST have a benchmark score before shipping.

- [ ] `benchmarks/{agent_name}.json` exists for EVERY agent
- [ ] Benchmark includes:
  - [ ] Test cases: minimum 5 diverse inputs
  - [ ] Expected outputs for each test case
  - [ ] Actual outputs recorded
  - [ ] Accuracy score (% of findings that match expected)
  - [ ] Hallucination rate (% of findings not grounded in evidence)
  - [ ] Parsability score (% of outputs that are valid JSON)
  - [ ] Latency (average ms per agent call)
  - [ ] Escalation rate (% of calls that needed model upgrade)
- [ ] Minimum thresholds met:
  - [ ] Accuracy >= 70%
  - [ ] Hallucination rate <= 10%
  - [ ] Parsability >= 95%
  - [ ] Latency < 30s per agent
- [ ] Benchmark automated (can re-run with one command)
- [ ] Benchmark results committed to repo

### 2.4 Agent Audit Log
- [ ] Every agent call is logged with:
  - [ ] Timestamp
  - [ ] Agent name
  - [ ] Input (truncated to 500 chars)
  - [ ] Output (full)
  - [ ] Model used
  - [ ] Tier used
  - [ ] Elapsed ms
  - [ ] Findings count
  - [ ] Confidence score
  - [ ] Escalation (yes/no, reason)
- [ ] Audit log written to `output/{run_id}_audit.json`
- [ ] Audit log viewable in UI (not just raw JSON)
- [ ] Audit log includes swarm-level summary:
  - [ ] Total findings
  - [ ] Total elapsed time
  - [ ] Total cost
  - [ ] Agents that produced zero findings (flagged)
  - [ ] Agents that escalated (flagged)
  - [ ] Hallucination flags (findings without evidence)

---

## Phase 3: Claws (Knowledge Scrapers)

### 3.1 Preconfigured Claws
Every swarm ships with domain-specific claws that know where to find data.

- [ ] `claws/` directory exists with at least 2 claw configurations
- [ ] Each claw config (`claws/{source}.toml`) contains:
  - [ ] Source name and description
  - [ ] Base URL(s) — preconfigured for the domain
  - [ ] Scrape pattern (CSS selectors, JSON paths, or regex)
  - [ ] Rate limit (requests per second)
  - [ ] Cache duration (how long before re-scraping)
  - [ ] Output format (what fields to extract)
  - [ ] Write-back target (which KG cluster to enrich)
- [ ] Domain-appropriate sources preconfigured:
  - [ ] Finance swarms: IRS.gov, CFPB, NFCC, Bankrate, NerdWallet
  - [ ] Legal swarms: state statutes, federal register, case law
  - [ ] Health swarms: NIH, FDA, PubMed, Mayo Clinic
  - [ ] Security swarms: NVD, CVE, OWASP, CWE
  - [ ] Education swarms: Khan Academy, MIT OCW, textbook indexes
  - [ ] General: Wikipedia, relevant subreddits, industry blogs

### 3.2 Custom URL Input
Users can add their own sources without touching code.

- [ ] `claws/custom.toml` exists as a template users can edit
- [ ] UI has "Add Source" button that accepts:
  - [ ] URL
  - [ ] Source name
  - [ ] What to extract (auto-detected or user-specified)
- [ ] Custom sources are scraped on next run
- [ ] Custom source findings go through the same adversarial validation
- [ ] Custom sources are clearly labeled in output (so user knows provenance)

### 3.3 Write-Back
Claws write scraped knowledge back to the KG.

- [ ] Scraped content is parsed into atomic claims
- [ ] Claims are cross-validated (same fact from 2+ sources = higher confidence)
- [ ] Claims are adversarially checked against existing KG
- [ ] New nodes are written with `source: "claw:{source_name}"` metadata
- [ ] Binary graphs are rebuilt after claw enrichment
- [ ] Write-back is logged (what was added, what was rejected, why)

---

## Phase 4: User Experience

### 4.1 One-Click Install
The target user knows NOTHING about Rust, cargo, or terminal.

- [ ] Single download: one `.exe` (Windows), one binary (Mac), one binary (Linux)
- [ ] Binary is self-contained — no external dependencies except Ollama (Tier 1+)
- [ ] Static assets (HTML, CSS, JS) are embedded in the binary (`include_str!`)
- [ ] Knowledge graphs are embedded or downloaded on first run
- [ ] First-run wizard:
  - [ ] Detects tier capabilities (checks for Ollama, API keys)
  - [ ] Tells user what tier they're running at
  - [ ] If Tier 1+: checks for required model, offers to pull it
  - [ ] If model missing: gives exact one-line command to install
  - [ ] Opens browser to UI automatically
- [ ] Install instructions in README are MAX 3 steps:
  1. Download the binary
  2. Run it
  3. Open the link in your browser
- [ ] No `cargo build`, no `git clone`, no `npm install`, no Docker

### 4.2 Demo UI
- [ ] Landing page loads at `http://localhost:{port}`
- [ ] Clear, simple input form
- [ ] Pre-populated example so user can just click "Go"
- [ ] Loading state shows which agent is running
- [ ] Results are human-readable (not raw JSON)
- [ ] Key numbers are highlighted (total savings, timeline, etc.)
- [ ] Agent findings are collapsible (summary visible, details on click)
- [ ] Warnings are visually distinct (red/orange)
- [ ] Disclaimer is visible but not obnoxious
- [ ] Mobile-responsive (works on phone browser)
- [ ] Dark mode (default) and light mode
- [ ] Export results as PDF or JSON
- [ ] "Start Over" button to reset

### 4.3 Error Handling
- [ ] If Ollama is not running: clear message with install link
- [ ] If model not found: clear message with `ollama pull` command
- [ ] If API key missing (Tier 2): falls back to Tier 1 with message
- [ ] If network error: clear message, retry button
- [ ] No stack traces shown to user — ever
- [ ] All errors logged to `logs/` for debugging
- [ ] Health endpoint (`/health`) returns status of all dependencies

---

## Phase 5: Quality Assurance

### 5.1 Integration Tests
- [ ] End-to-end test: submit example input → verify output structure
- [ ] Tier fallback test: disable Ollama → verify Tier 0 fallback works
- [ ] Empty input test: submit empty/minimal input → verify graceful handling
- [ ] Adversarial input test: submit garbage/injection → verify safe handling
- [ ] Load test: submit 10 concurrent requests → verify no crashes
- [ ] All tests run with `cargo test`
- [ ] All tests pass before release

### 5.2 Benchmark Suite
- [ ] `cargo run --bin benchmark` runs full benchmark suite
- [ ] Tests every agent with 5+ diverse inputs
- [ ] Outputs benchmark report: `benchmarks/report.json`
- [ ] Report includes: accuracy, hallucination rate, latency, parsability
- [ ] Report is committed to repo (shows quality to visitors)
- [ ] CI runs benchmark on every PR (if using CI)

### 5.3 Pre-Ship Audit
Run this checklist one final time before pushing to GitHub:

- [ ] All Phase 1-4 items checked
- [ ] README is complete and accurate
- [ ] LICENSE file exists (MIT)
- [ ] No API keys in code (check with `grep -r "sk-"`)
- [ ] No hardcoded paths (check with `grep -r "C:\\Users"`)
- [ ] No TODO/FIXME in shipped code
- [ ] Demo works on a fresh machine (test with a friend/VM)
- [ ] Binary size is reasonable (< 50MB)
- [ ] First-run experience tested end-to-end

---

## Phase 6: Release

### 6.1 GitHub Release
- [ ] Create GitHub release with version tag
- [ ] Attach pre-built binaries (Windows, Mac, Linux)
- [ ] Release notes list: what the swarm does, tier, requirements
- [ ] Screenshots of the UI in the release

### 6.2 README Quality
- [ ] One-sentence description at the top
- [ ] Tier badge clearly visible
- [ ] "What It Does" section with concrete example
- [ ] "Demo" section with screenshot or GIF
- [ ] "Quick Start" section — MAX 3 steps
- [ ] "How It Works" section with agent pipeline diagram
- [ ] "Benchmarks" section with real numbers
- [ ] "Build Your Own" link to swarm-engine
- [ ] Footer: Swarm Labs USA branding + link

---

## Phase 7: TTS QA Audit (Final Gate)

Before any swarm ships, run a TTS mission to stress-test the entire build.
This is the FINAL quality gate. If TTS finds issues, go back and fix them.

### 7.1 Run the QA Audit Mission
- [ ] Copy `templates/missions/swarm_qa_audit.json`
- [ ] Replace `{SWARM_ID}`, `{SWARM_NAME}`, `{DOMAIN_CLUSTER}` with actuals
- [ ] Drop mission into TTS active-mission directory
- [ ] Wait for TTS to complete (expect 2-5 minutes)

### 7.2 Review TTS Findings
- [ ] Read the full TTS report
- [ ] For each gap identified: either fill it or document why it's acceptable
- [ ] For each contradiction: resolve it or remove one side
- [ ] For each missing tradeoff: add it via deep_research or manual entry
- [ ] For each compliance issue: address or add disclaimer
- [ ] For each cartridge weakness: tighten the prompt

### 7.3 Librarian Pass
Run the librarian on every KG the swarm uses AFTER fixing TTS findings.

- [ ] Run librarian on each KG: verify report shows `healthy: true`
- [ ] Duplicates: 0 remaining after merge
- [ ] Orphan nodes: 0 or documented as intentional
- [ ] Quality failures: 0 remaining
- [ ] Type diversity: at least 3 node types (Technique + Problem + Tradeoff minimum)
- [ ] Edge coverage: at least 50% of nodes have edges
- [ ] Confidence: average >= 0.7

### 7.4 Quality Gate Summary
- [ ] All librarian reports show `healthy: true`
- [ ] All TTS findings addressed (fixed or documented)
- [ ] Benchmark re-run after fixes: all agents still pass thresholds
- [ ] Final checklist review: all Phase 1-6 items still checked after changes

### 7.5 Sign-Off
- [ ] Builder signs off: "I have reviewed the TTS audit and addressed all findings"
- [ ] Date of sign-off recorded in `AUDIT_LOG.md`
- [ ] Version tagged in git after sign-off

---

## Checklist Summary

| Phase | Items | Purpose |
|-------|-------|---------|
| 1. Foundation | Manifest, Constitution, KGs | What the swarm IS |
| 2. Agents | Cartridges, Benchmarks, Audits | What the swarm DOES |
| 3. Claws | Sources, Custom URLs, Write-back | How the swarm LEARNS |
| 4. UX | One-click install, Demo UI, Errors | How users EXPERIENCE it |
| 5. QA | Tests, Benchmarks, Pre-ship audit | How we VERIFY quality |
| 6. Release | GitHub, Binaries, README | How we SHIP it |
| 7. TTS Audit | Final mission, Librarian, Sign-off | **THE FINAL GATE** |

Total: ~95 items. Every item is binary (done or not done).
A swarm ships when every box is checked. Period.
