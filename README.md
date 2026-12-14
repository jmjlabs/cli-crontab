# cli-crontab

A Rust cron expression parser, schedule inspector, and foreground task runner. Supports standard 5-field expressions (wildcards `*`, lists `,`, ranges `-`, steps `/`), shorthand macros (`@daily`, `@hourly`, `@weekly`, `@monthly`, `@yearly`), upcoming run forecasting, and crontab execution.

---

## Architecture

```text
  "*/15 9-17 * * 1-5" / @daily
                |
                v
     [ parse_cron() + parse_field() ]
       5 sorted Vec<u32> field sets
       (minutes, hours, dom, months, dow)
                |
        +-------+-----------------------+
        |                               |
        v                               v
  [ next_runs(from, N) ]          [ run loop (Run) ]
  Fast-forwards mismatched        Sleeps to next minute boundary
  months / days / hours           Spawns matching jobs via `sh -c`
```

---

## Module Responsibilities

| File | Responsibility |
| --- | --- |
| `src/lib.rs` | 5-field + macro cron parser, `CronSchedule::matches`, and fast-forwarding `next_runs` calculator. |
| `src/main.rs` | `clap` subcommands (`next`, `inspect`, `run`), crontab file loader, and minute-aligned daemon loop. |
| `tests/cli.rs` | Integration tests for valid schedule forecasting and out-of-bounds validation errors. |

---

## Design Decisions & Trade-Offs

- **Coarse-Grained Fast-Forwarding in `next_runs`:** Instead of stepping minute-by-minute across empty months or days, `next_runs` jumps whole days or hours whenever a higher-order field does not match, keeping worst-case lookups fast.
- **4-Year Search Horizon Guard:** Bounds search to 4 years (covering leap years) so impossible dates like `0 0 31 2 *` (Feb 31) terminate cleanly instead of looping infinitely.
- **Minute-Boundary Sleep Alignment:** The run loop computes `60 - (timestamp % 60)` so jobs fire cleanly at `:00` seconds without drift.

---

## Complexity & Performance Profile

| Metric | Complexity / Value | Notes |
| --- | --- | --- |
| Parse Time | `O(1)` | Bounded by 60 minutes + 24 hours + 31 days + 12 months + 7 weekdays. |
| Match Check | `O(1)` | Membership check over tiny sorted vectors. |

---

## Usage & Testing

```bash
cargo build --release
./target/release/cli-crontab next "*/15 9-17 * * 1-5" -n 5
./target/release/cli-crontab inspect ./sample.crontab
./target/release/cli-crontab run ./sample.crontab

make test && make lint
```

---

## Key Engineering Learnings

- **Handling Impossible Dates Gracefully:** Cron syntax permits syntactically valid but calendar-impossible dates (e.g., Feb 30); bounding the search horizon prevents infinite hangs.
- **Macro Expansion Before Parsing:** Desugaring `@daily` or `@hourly` into standard 5-field strings keeps the core parser unified.
