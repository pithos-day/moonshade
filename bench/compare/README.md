# ほかの壁紙アプリとの比較

moonshade と、ほかの壁紙アプリの負荷を比べる計測の道具。結果のまとめは [docs/benchmark.md](../../docs/benchmark.md)、計測の経過は [#182](https://github.com/pithos-day/moonshade/issues/182)（swaybg・mpvpaper・neowall）と [#195](https://github.com/pithos-day/moonshade/issues/195)（awww・gSlapper・papertoy・openwallpaper・linux-wallpaperengine）にある。

- `scenes/`: 計測用の壁紙。同じ名前の `.lua` と `.glsl` は、同じ絵を描く。`tree` と `aurora` は `examples/` のものを使う
  - `openwallpaper/`: `geometry` と `tree` を C に移植したもの。`build.sh` で WASM にする
  - `linux-wallpaperengine/`: 同じ GLSL をシーンに包む `build.sh`
- `launch/`: #195 のアプリを、計測の条件に合わせた設定で起動するスクリプト
- `export-frames.patch`: 壁紙を画面なしで描いて、フレームを書き出すテストを足すパッチ（moonshade 1.1.1 用）
- `make-videos.sh`: 書き出したフレームから、mpvpaper 用の動画（H.264・AV1）を作る
- `make-webp.sh`: 同じように、awww 用の WebP を作る
- `measure.py`: アプリを順に動かして負荷を測る。結果は 1 回の計測ごとに 1 行の JSON
- `summarize.py`: 結果を Markdown の表にする
- `results/`: 計測の結果（`measure.py` の出力）。`2026-12-27.jsonl` は moonshade 1.1.0、`2026-12-28.jsonl` は 1.1.1、`2026-12-31.jsonl` は 1.1.1 と #195 のアプリ。`2027-01-01-waybar.jsonl` は、Waybar を出したまま（`--keep-waybar`）測ったもの。動画は、どれも 1.1.0 で書き出した同じファイル

## 計測の手順

1. 動画を作る。

   ```sh
   git apply bench/compare/export-frames.patch
   bench/compare/make-videos.sh /tmp/videos
   bench/compare/make-webp.sh /tmp/webp  # awww を測るとき
   git apply -R bench/compare/export-frames.patch
   ```

2. 計測機の作業ディレクトリに、`moonshade/moonshade`・`neowall/bin/neowall`・`scenes/`・`videos/`・`still.png`（swaybg で出す絵）を置く。`scenes/` には `examples/tree.lua` と `examples/aurora.glsl` も入れる。
   #195 のアプリも測るときは、`launch/*.sh`・`webp/`・`bin/papertoy`・`bin/wallpaperd`・`bin/wallpaperd-wamrc` と、`scenes/openwallpaper/build.sh` で作った `owp/`、`scenes/linux-wallpaperengine/build.sh` で作った `lwe/` も置く。`launch/` のスクリプトは、アプリの場所（`gs/`・`sysroot/`・`src/`）を計測機に合わせて書き換える。`measure.py` は、置いてあるものだけを測る。
3. `/sys/class/power_supply/BAT0/charge_behaviour` に書けるようにして、niri の上で実行する。

   ```sh
   python3 measure.py --root . --out result.jsonl
   python3 summarize.py result.jsonl
   ```

`measure.py` は、計測の間だけ常用の moonshade と Waybar（`--keep-waybar` を付けると止めない）を止め、画面の倍率を 1 にし、AC アダプターを挿したままバッテリーで動かす。終わったら元に戻す。`BAT0`・`card0`・`eDP-1` などの名前は、計測機に合わせて書き換える。
