#!/usr/bin/env python3
"""measure.py の結果を、条件ごとの中央値（電力は範囲も）の Markdown の表にする。

使い方: summarize.py <結果.jsonl>

soc_w（hwmon の power1_input）と vcn_busy（vcn_busy_percent）は、記録してあるが表に出さない。
計測機では、同じ負荷でも値が大きくばらつくか、デコード中でも 0 になり、使えなかったため。
"""

import json
import statistics
import sys


def main():
    with open(sys.argv[1]) as f:
        rows = [json.loads(line) for line in f]
    for r in rows:
        if "error" in r:
            print(f"失敗: {r['round']} 回目 {r['name']}: {r['error']}", file=sys.stderr)
    rows = [r for r in rows if "error" not in r]
    names = list(dict.fromkeys(r["name"] for r in sorted(rows, key=lambda r: r["name"])))
    names.sort(key=lambda n: ("/" in n, n))
    baseline = {r["round"]: r["battery_w"] for r in rows if r["name"] == "none"}
    print("| 条件 | 回数 | システム全体の電力（W、範囲） | 壁紙なしとの差（W） | GPU 使用率（%） "
          "| デコーダーの使用率（%） | CPU: アプリ（%） | CPU: 全体（%） | PSS（MiB） | VRAM + GTT（MiB） |")
    print("| --- " + "| ---: " * 9 + "|")
    for name in names:
        group = [r for r in rows if r["name"] == name]
        mid = lambda key: statistics.median(r[key] for r in group)
        power = [r["battery_w"] for r in group]
        delta = statistics.median(r["battery_w"] - baseline[r["round"]] for r in group if r["round"] in baseline)
        # この GPU では、デコードの時間も fdinfo の enc に入る。
        decoder = statistics.median(r["engines_app"].get("enc", 0) + r["engines_app"].get("dec", 0) for r in group)
        memory = statistics.median(r["vram_mib"] + r["gtt_mib"] for r in group)
        print(f"| {name} | {len(group)} | {mid('battery_w'):.2f}（{min(power):.2f}〜{max(power):.2f}） | {delta:+.2f} "
              f"| {mid('gpu_busy'):.0f} | {decoder:.0f} | {mid('cpu_app'):.1f} "
              f"| {mid('cpu_system'):.1f} | {mid('pss_mib'):.0f} | {memory:.0f} |")


if __name__ == "__main__":
    main()
