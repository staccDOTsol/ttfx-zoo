# grok-4.6 — rerun 2026-09-02 on the openzoo gateway (head) + leCore attach

37/37 effects (5210 lines of Rust), every kept effect gated on **compiles AND emits
ANSI-styled animation**. 42 paid asks in 30 minutes of ledger time.

| what | USD |
|---|---|
| paid to the model's door **on chain** (`x402.actualUsd`, summed) | **$0.5974** |
| the same 495,837 prompt + 58,612 completion tokens at OpenRouter list (x-ai/grok-4.6) | $1.3433 |
| what the harness wallet paid the gateway (`x402.billedUsd`, counterfactual price) | $9.86 |
| the Aug-19 run of this model (local BM25 + OpenRouter direct, provider-billed) | $10.4965 |
| DHH paid, same model, same plan | $55 |

beats by 98.9% on the on-chain number, 97.6% at OpenRouter list.

## what changed vs. the Aug-19 numbers in this directory's history

Aug 19 retrieved the corpus with a **local** BM25 and called OpenRouter directly; that
was the harness, not the product. This run is the product path end to end:

- plan.md + the full Python reference (145 files, 1.5 MB) bound ONCE, free, to the
  leCore sidecar behind `x402-tokens.fly.dev` (`ctx_01M1H17HM1SG7DAEJ9A8KES2DQ`);
- every ask ships ~400 tokens of question + `X-HRR-Context`; the gateway attaches
  the top-32 recalled slices (~8–14k tokens) and buys the completion from an x402
  door (`door_exact` → api.surplusintelligence.ai et al.), settled on chain;
- the harness pays the gateway's 402 per ask from its own wallet — settled in the
  EVUL…pump mint on Solana at the gateway's quoted rate (every tx hash is in
  LEDGER.jsonl);
- model id is the bare door id (`grok-4.6`); OpenRouter is not an upstream of
  the gateway any more (2026-09-02).

## honesty section

- **Three cost numbers, deliberately.** The bold one is what left the operator
  wallet to the door, on chain, per ask — the provider-side cost. Door quotes ran
  far below list (deepseek flat 0.5¢/ask; grok, sol and sonnet a few cents, scaling
  mildly with output; fable ~20¢ for a 22k-token answer); the list-price row is
  there so the Aug-19 and DHH figures stay comparable. The billed row is the gateway's price
  to its customer and is NOT a cost of running the model.
- The harness's own `usd` field in LEDGER.jsonl is the gateway's reservation-based
  list estimate (max_tokens reserved, not tokens generated); ignore it, use
  `actual` / `pt` / `ct`.
- Ask counts include every revert, retry and requeue. Nothing was edited out.
- The finished Rust port upstream was never read, bound or shown; the model saw
  plan.md and the Python source only (enforced in `ttfx_run.guard_no_answer_key`).
