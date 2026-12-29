> **Support independent research (one-time or monthly):** [Sponsor on GitHub Sponsors](https://github.com/sponsors/staccDOTsol)

<a href="https://fullstacc.fun"><img src="https://fullstacc.fun/hero.svg" alt="FullStacc Radio — Night Shift 24/7. Listen live." width="100%"></a>

▶ **[Listen live — FullStacc Radio 24/7](https://fullstacc.fun)** · [Embed the player](https://fullstacc.fun/embed) · [Stream URL](https://fullstacc.fun/stream)

---

# ttfx-zoo — five frontier models port ttfx with retrieval instead of context

Split out of [omacom-io/ttfx](https://github.com/omacom-io/ttfx) at DHH's
request, so benchmark experiments don't sit in the production PR queue.

Each model was given **DHH's exact challenge** — same `plan.md`, same Python
reference — with **one** change:

> the 396k-token reference was **retrieved per ask** through a holographic
> memory layer instead of being re-sent in context.

Everything else is his harness. Every effect is gated on **compiling AND
rendering styled ANSI animation** — not on a model claiming success.

The upstream project README is preserved here as
[`UPSTREAM_README.md`](UPSTREAM_README.md).

---

## Results

| model | effects | in `LEDGER.jsonl` | only in `RUN.log` | cost (provider-billed) | DHH paid | delta |
|---|---|---|---|---|---|---|
| `deepseek/deepseek-v4-pro-0813` | 37/37 | $4.4898 | $0 | **$4.4898** | $23 | −80.5% |
| `x-ai/grok-4.6` | 37/37 | $10.4965 | $8.2142 | **$18.7107** | $55 | −66.0% |
| `anthropic/claude-sonnet-5` | 37/37 | $17.2118 | $1.6755 | **$18.8873** | none | not run by DHH |
| `openai/gpt-5.6-sol-pro` | 37/37 | $30.2842 | $0 | **$30.2842** | $43 | −29.6% |
| `anthropic/claude-fable-5` | 37/37 | $54.9769 | $35.8754 | **$90.8523** | $550 | −83.5% |

Costs are **provider-billed**, not estimated: they are the prices the harness
recorded ask by ask. The totals above were recomputed from `LEDGER.jsonl` and
`RUN.log` together, not copied from the original PR titles, because three of the
ledgers are not complete. Grok's and Fable's start with a later run and Sonnet's
misses its last nine effects, so at least 83 billed asks have their price only in
`RUN.log`. An earlier version of this table counted the ledgers alone: it left out
$45.7651 and put Grok at −80.9% and Fable at −90.0%.

**What 37/37 means.** It is our own gate, the one described at the top: the effect
compiles and prints styled ANSI animation. It is not upstream's bar, which is
byte-identical frames to the Python original. A
[later replay](https://github.com/staccDOTsol/supercontext/blob/d561c215d7c885ef544993f6404c38a10144a9a6/replay/README.md)
ran a stricter check on the same five ports: the release build must print styling,
and a helper must get at least two different frames, at least one styled frame and
at least one that is not blank. This many effects passed:

| model | short text (`HI`) | longer text (`HELLO WORLD`, new line, `BENCHMARK`) |
|---|---|---|
| `deepseek/deepseek-v4-pro-0813` | 35/37 | 36/37 |
| `x-ai/grok-4.6` | 36/37 | 37/37 |
| `anthropic/claude-sonnet-5` | 32/37 | 37/37 |
| `openai/gpt-5.6-sol-pro` | 35/37 | 36/37 |
| `anthropic/claude-fable-5` | 34/37 | 37/37 |

13 of the 15 misses drew only one distinct frame. The other two are GPT's `slice`,
which printed no styling on either text. Fable's `overflow` missed on the short text
and then passed 10 of 10 repeats; the table keeps the first try.

```
alternates/
  deepseek_deepseek-v4-pro-0813/   88 asks   LEDGER.jsonl + RUN.log + port/
  x-ai_grok-4_6/                   81 asks   + at least 20 only in RUN.log
  anthropic_claude-sonnet-5/       96 asks   + at least 9 only in RUN.log
  openai_gpt-5_6-sol-pro/          50 asks
  anthropic_claude-fable-5/        81 asks   + at least 54 only in RUN.log
```

Each directory holds the full Rust port plus its ledger. The five original
branches (`zoo/ds`, `zoo/grok`, `zoo/sonnet`, `zoo/sol`, `zoo/fable`) are
preserved here too, if you want them one model at a time.

---

## What is actually being claimed

**Claimed:** for a task whose reference material is far larger than the ask,
retrieving the relevant slice per call costs materially less than re-sending
the whole reference every call — while still passing the same gate.

**Not claimed:** that these models beat DHH's runs on quality, that the ports
are equivalent to his, or that retrieval helps on every workload. It does not.
When the reference is small, retrieval costs *more* than simply sending it —
the advantage only appears once the corpus is much larger than the question.

---

## Honest caveats

Read these before quoting a number.

- **Ask counts differ per model** (from 50 to at least 135 for the same 37
  effects) because failures are retried. A model that needed more attempts spent
  more. The cost column includes every retry that has a price in either file. Each
  log also has starts that show no price, so anything billed there is in neither.
- **`x-ai/grok-4.6` was unservable through our OpenRouter key** for part of
  this work — the provider rejected the upstream key, and payment still
  settled on the resulting error responses. Neither file marks which asks those
  were, so that waste cannot be shown on its own. The ledger starts with the run
  that built the saved port; the $8.2142 billed before it is only in `RUN.log` and
  is now in the cost column. The 37/37 stands by the gate above.
- **The render gate is strict, and models fail it in ways that look like
  success.** Several effects compiled, ran, and emitted nothing. The cause was
  never styling — it was invented crate APIs, and a name mismatch between an
  effect's `fn name()` and the harness's invocation. Those retries are in the
  ledgers and run logs.
- **DHH's baselines are his reported figures**, not re-measured by us. The
  comparison is only as good as those numbers.
- `claude-sonnet-5` has no baseline because DHH did not run it. It is included
  for shape, not for a delta.

---

## Reproducing

The retrieval layer is [openzoo](https://openzoo.fun) — pay-per-call model
access with a holographic memory layer in front; no API key, no account.

```bash
npx openzoo                      # local OpenAI-compatible proxy on :8402
npx openzoo bind <dir-or-file>   # bind a corpus, get a context id
```

Then point any OpenAI-compatible harness at `http://localhost:8402/v1` and send
`X-HRR-Context: <id>` with a small body instead of the whole corpus.

---

Original PRs, for the discussion history:
[#13](https://github.com/omacom-io/ttfx/pull/13) ·
[#14](https://github.com/omacom-io/ttfx/pull/14) ·
[#15](https://github.com/omacom-io/ttfx/pull/15) ·
[#16](https://github.com/omacom-io/ttfx/pull/16) ·
[#17](https://github.com/omacom-io/ttfx/pull/17)

Upstream ttfx is © its authors and carries their license; this repo adds only
the `alternates/` tree.
