# ほかの壁紙アプリとの比較

moonshade と、ほかの壁紙アプリ（swaybg・mpvpaper・neowall）の負荷を比べる計測の道具。結果のまとめは [docs/benchmark.md](../../docs/benchmark.md)、計測の経過は [#182](https://github.com/pithos-day/moonshade/issues/182) にある。

- `scenes/`: 計測用の壁紙。同じ名前の `.lua` と `.glsl` は、同じ絵を描く。`tree` と `aurora` は `examples/` のものを使う
- `export-frames.patch`: 壁紙を画面なしで描いて、フレームを書き出すテストを足すパッチ（moonshade 1.1.0 用）
- `make-videos.sh`: 書き出したフレームから、mpvpaper 用の動画（H.264・AV1）を作る
- `measure.py`: アプリを順に動かして負荷を測る。結果は 1 回の計測ごとに 1 行の JSON
- `summarize.py`: 結果を Markdown の表にする
- `results/`: 計測の結果（`measure.py` の出力）。`2026-12-27.jsonl` は moonshade 1.1.0、`2026-12-28.jsonl` は 1.1.1。動画は、どちらも 1.1.0 で書き出した同じファイル

## 計測の手順

1. 動画を作る。

   ```sh
   git apply bench/compare/export-frames.patch
   bench/compare/make-videos.sh /tmp/videos
   git apply -R bench/compare/export-frames.patch
   ```

2. 計測機の作業ディレクトリに、`moonshade/moonshade`・`neowall/bin/neowall`・`scenes/`・`videos/`・`still.png`（swaybg で出す絵）を置く。`scenes/` には `examples/tree.lua` と `examples/aurora.glsl` も入れる。
3. `/sys/class/power_supply/BAT0/charge_behaviour` に書けるようにして、niri の上で実行する。

   ```sh
   python3 measure.py --root . --out result.jsonl
   python3 summarize.py result.jsonl
   ```

`measure.py` は、計測の間だけ常用の moonshade と Waybar を止め、画面の倍率を 1 にし、AC アダプターを挿したままバッテリーで動かす。終わったら元に戻す。`BAT0`・`card0`・`eDP-1` などの名前は、計測機に合わせて書き換える。
