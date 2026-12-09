#!/usr/bin/env python3
"""Deterministically generate LEADERBOARD.md from LEDGER.json (stdlib only)."""

from __future__ import annotations

import argparse
from collections import defaultdict
from decimal import Decimal
import json
from pathlib import Path
import sys


def render_leaderboard(ledger: dict) -> str:
    entries = ledger.get("entries", [])
    totals = ledger.get("totals", {})

    contrib: dict[str, dict] = defaultdict(
        lambda: {"entries": 0, "credit_points": 0, "usdc": Decimal("0.00"), "tiers": set()}
    )
    models: dict[str, dict] = defaultdict(
        lambda: {"entries": 0, "credit_points": 0, "contributors": set()}
    )

    for e in entries:
        gh = e["contributor_github"]
        pts = int(e["credit_points"])
        usdc = Decimal(str(e["usdc_paid"]))
        tier = e["tier"]
        assisted = (e.get("assisted_by") or "None / Undisclosed").strip()

        c = contrib[gh]
        c["entries"] += 1
        c["credit_points"] += pts
        c["usdc"] += usdc
        c["tiers"].add(tier)

        m = models[assisted]
        m["entries"] += 1
        m["credit_points"] += pts
        m["contributors"].add(gh)

    ranked_contribs = sorted(
        contrib.items(),
        key=lambda kv: (-kv[1]["credit_points"], -kv[1]["usdc"], kv[0].lower()),
    )
    ranked_models = sorted(
        models.items(),
        key=lambda kv: (-kv[1]["credit_points"], -kv[1]["entries"], kv[0].lower()),
    )

    lines: list[str] = [
        "# Contributor & AI Model Leaderboard",
        "",
        "> Auto-generated deterministically from [`LEDGER.json`](./LEDGER.json) via `python3 scripts/generate_leaderboard.py`.",
        "> **Note:** `credit_points` are an auditable open-source recognition record—not a cryptocurrency and carrying no promised token conversion prior to ratification of [`RFC-004`](./rfcs/004-contributor-incentives-and-launch.md).",
        "",
        "## Summary",
        "",
        f"- **Verified Ledger Entries:** `{totals.get('verified_entry_count', len(entries))}`",
        f"- **Total Recognition Credit Points:** `{totals.get('total_credit_points', sum(int(e['credit_points']) for e in entries))}`",
        f"- **Historical Base USDC Settled:** `${totals.get('total_usdc_paid', '0.00')}` across `{totals.get('verified_tx_count', 0)}` verified BaseScan transactions",
        "",
        "## Top Contributors",
        "",
        "| Rank | Contributor | Verified Entries | Tiers | `LEDGER.json` Credit | Historical Base USDC |",
        "| ---: | --- | ---: | --- | ---: | ---: |",
    ]

    for idx, (gh, data) in enumerate(ranked_contribs, start=1):
        tiers_str = ", ".join(sorted(data["tiers"]))
        lines.append(
            f"| {idx} | `@{gh}` | {data['entries']} | `{tiers_str}` | **{data['credit_points']} pts** | `${data['usdc']:.2f}` |"
        )

    lines.extend(
        [
            "",
            "## AI Models & Agents (`Assisted-by:` Disclosure Breakdown)",
            "",
            "| Rank | Disclosed Model / Agent | Verified Entries | Distinct Contributors | `LEDGER.json` Credit |",
            "| ---: | --- | ---: | ---: | ---: |",
        ]
    )

    for idx, (model, data) in enumerate(ranked_models, start=1):
        lines.append(
            f"| {idx} | {model} | {data['entries']} | {len(data['contributors'])} | **{data['credit_points']} pts** |"
        )

    lines.append("")
    return "\n".join(lines)


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate LEADERBOARD.md from LEDGER.json")
    parser.add_argument("--check", action="store_true", help="Exit non-zero if LEADERBOARD.md is out of date")
    args = parser.parse_args()

    repo_root = Path(__file__).resolve().parent.parent
    ledger_path = repo_root / "LEDGER.json"
    out_path = repo_root / "LEADERBOARD.md"

    ledger = json.loads(ledger_path.read_text(encoding="utf-8"))
    rendered = render_leaderboard(ledger)

    if args.check:
        if not out_path.exists() or out_path.read_text(encoding="utf-8") != rendered:
            print("LEADERBOARD.md is out of date. Run: python3 scripts/generate_leaderboard.py", file=sys.stderr)
            return 1
        print("LEADERBOARD.md is up to date with LEDGER.json.")
        return 0

    out_path.write_text(rendered, encoding="utf-8")
    print(f"Wrote {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
