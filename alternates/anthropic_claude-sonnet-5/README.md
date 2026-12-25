# anthropic/claude-sonnet-5 — alternate port via retrieval, not context

Generated 37/37 effects (6673 lines, 30.9% of the reference port's surface),
every kept effect gated on **compiles AND emits ANSI-styled animation** — not just
`cargo build`. **$18.8873 all-in** (DHH did not run this model). $1.6755 of that is only in `RUN.log`: the ledger misses the last nine effects. Corpus (plan.md + 144 Python files, 396,489 tokens) was
retrieved per-ask via leCore BM25 instead of carried in every prompt; measured
saving vs carrying it: 4.3x, worked out before those attempts were counted and not
recomputed, because the full-corpus sends are not in this repo.

This is NOT byte-parity — that bar belongs to this repository. This is what the
same models produce when the reference rides a retrieval layer instead of the
context window, priced to the cent.

Live run + receipts: https://ttfx.awesomemcp.fun · /mortem for the full
self-audit · /show/sonnet to watch these effects animate from this exact binary.

## honesty section (condensed from the run's live during-mortem)

The harness was improved WHILE this ran, and every recorded dollar of that is in the
numbers above, not edited out: a render gate added mid-run dropped and re-bought
already-paid effects; three reasoning-budget truncation bugs bought ~$7 of
unusable responses before diagnosis; early asks shipped 3x-fat retrieval chunks;
restarts re-bought cores. Projections use the blended all-waste rate (marginal
rates run ~5x lower). The "without retrieval" comparison is MEASURED, not
modeled — real cold+warm full-corpus sends at provider-billed prices, which
found NO default cache discount for Anthropic or DeepSeek-via-OpenRouter. DHH's
side counts only his published successes; ours counts every failure. The
finished Rust port in this repo was quarantined from the models throughout —
they saw only plan.md and the Python source. Ledger of 96 asks attached
(LEDGER.jsonl: tokens, provider-billed USD, timestamps). At least 9 more asks have
their price only in RUN.log.
