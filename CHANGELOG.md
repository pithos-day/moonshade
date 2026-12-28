# 変更履歴

版ごとの変更を記録する。版の付け方は [Semantic Versioning](https://semver.org/lang/ja/) に従う。1.0.0 より前は、マイナーバージョンを上げるときに互換性のない変更を含むことがある。互換性を保つ範囲は [docs/compatibility.md](docs/compatibility.md) を参照。

## [1.1.1] - 2026-12-28

### 変更

- 図形の多い Lua の壁紙を軽くした。`blend` を切り替えても 1 回の描画にまとめ、LuaJIT のコンパイルの設定を変えた。`examples/tree.lua` で、CPU 使用率が約 33% から約 8% に、GPU 時間が約半分になった（#185、#186）
- Lua の図形を塗るシェーダーを軽くした。描かれる絵は変わらない（#187、#191）
- GLSL の壁紙で、時刻やマウスなどを使わず、毎回同じ絵になるバッファーと Cubemap A を、最初に 1 回だけ描く。`examples/planet/` で、1 フレームの GPU 時間が約 3.8ms から約 0.9ms になった。条件は [docs/shader.md](docs/shader.md#変わらないパス)（#189、#190）
- `examples/reaction/` のバッファーを `format=rgba16f` にして軽くした。1 フレームの GPU 時間が約 6.2ms から約 2.7ms になった（#187、#188）
- Lua の壁紙で `blend` だけを呼び続ける無限ループは、0.25 秒の制限ではなく、5 秒の制限（終了コード 3）で止まる（#186）

## [1.1.0] - 2026-12-25

### 追加

- GLSL の壁紙から、Lua で動かして描いた絵を `iChannel` で読める。`// @lua petals.lua` で宣言し、`// @iChannel0 lua` で読む。例は `examples/petals/`。詳しくは [docs/shader.md](docs/shader.md#lua-の絵)（#174、#176）
- GLSL の壁紙のバッファーごとに、形式と解像度を選んで軽くできる。`// @bufferA a.glsl format=rgba16f scale=0.5` のように書く。書かなければ今までと同じ（RGBA32F・等倍）。詳しくは [docs/shader.md](docs/shader.md#バッファーを軽くする)（#177、#179）

### 変更

- GLSL の壁紙の先頭のコメントに書いた `@lua` を、指定として読む。今まではただのコメントとして無視していた（#174、#176）
- GLSL の壁紙の `// @iChannel0 lua` は、`lua` という名前の画像のファイルではなく、Lua の絵を指す。画像のファイルは `./lua` と書く（#174、#176）

## [1.0.0] - 2026-12-17

1.0.0 からは、[docs/compatibility.md](docs/compatibility.md) の「互換性を保つもの」を互換性なく変えるときだけ、メジャーバージョンを上げる（#164、#166）。

### 追加

- 壁紙の先頭のコメントに `@moonshade 1` のように書いて、壁紙が対応する moonshade の版を示せる。書いた版より本体が古ければエラーになる。書かなければ 1 とみなす。examples の壁紙には `@moonshade 1` を書いた。詳しくは [docs/lua.md](docs/lua.md#対応する版) と [docs/shader.md](docs/shader.md#対応する版)（#165、#167）
- man ページ（`man/moonshade.1`）と、bash・zsh・fish の補完（`completions/`）。入れ方は [docs/usage.md](docs/usage.md#man-ページとシェルの補完)（#169、#170）
- GitHub のリリースに、x86_64 の Linux 向けのバイナリと man ページ・補完をまとめた tar.gz と、その sha256 を付ける（#168、#171）
- 互換性を保つ範囲を [docs/compatibility.md](docs/compatibility.md) に、終了コードの意味を [docs/usage.md](docs/usage.md#終了コード) に書いた（#164、#166）

## [0.3.0] - 2026-12-04

### 変更

- プロジェクト名を kagegami から moonshade に変えた。リポジトリは [pithos-day/moonshade](https://github.com/pithos-day/moonshade)。旧 URL は新 URL へリダイレクトされる（#158、#159）
  - バイナリ名・`--version` と usage の表示・ログの接頭辞が `moonshade` になる
  - layer-shell の namespace と、音声の取り込みのアプリ名が `moonshade` になる。コンポジターのルールやミキサーで名前を照合しているときは、書き換えが要る
  - 環境変数を `MOONSHADE_BENCH_FRAMES`・`MOONSHADE_BENCH_GLSL`・`MOONSHADE_DUMP_DIR`・`MOONSHADE_SHRINK_MIN_SHAPES`・`MOONSHADE_SHRINK_RATIO` にした。旧名（`KAGEGAMI_`）は読まない
  - 3D ノイズ（`noise3d-grey`・`noise3d-rgba`）の中身は変わらない

## [0.2.0] - 2026-12-02

### 追加

- `-m`（`--memory`）で、Lua のヒープとデコードした画像の画素の上限を MiB で変えられる。既定は 1024（1GiB）、`0` で上限なし。詳しくは [docs/usage.md](docs/usage.md#メモリーの上限)（#139）

### 変更

- Lua のヒープに、出力ごとに 1GiB の上限を付けた。超えると `not enough memory` のエラーになる（#127）
- 壁紙 1 つでデコードする画像の画素（横 × 縦 × 4 バイト）の合計に、1GiB の上限を付けた。zip から展開する量は、同じファイルも読むたびに数える（#131）
- zip でない壁紙では、壁紙のファイルと、そこから指定したファイルを、普通のファイルだけ、1 つ 256MiB まで読む。デバイスファイル・FIFO・ディレクトリはエラーになる（#133）
- ブロックコメントを閉じたすぐ後ろの行コメントに書いた指定（`/* 説明 */ // @iChannel0 a.png` など）を、エラーにする。今までは読まれず、エラーにもならなかった（#150）
- kagegami が Lua の壁紙の `mouse`・`screen` を更新するとき、スクリプトが付けたメタテーブルの `__newindex` を呼ばない（#125）
- 図形の多いフレームの後、使わない頂点などの領域が 5 秒続いたら縮める（#140、#143）

### 修正

- `pcall` で捕まえたエラーの後に、解放済みの頂点の列に書き込めたり、未初期化の頂点が列に入ったりすることがあったのを直した（#130）

## [0.1.0] - 2026-12-01

最初のリリース。

### 追加

- wlr-layer-shell のレイヤー（既定は背景）に、EGL / GLES3 で壁紙を描く
- Lua（LuaJIT）の壁紙: 図形（線・円・矩形・楕円・円弧・三角形・凸多角形）とグラデーション・画像・座標変換・前のフレームの絵を残す `-- @keep`・キーボード・音・時刻・ノイズ。詳しくは [docs/lua.md](docs/lua.md)
- Shadertoy 形式の GLSL の壁紙: 画像・バッファー（Buffer A〜D）と Common・キューブマップ・Cubemap A・3D ノイズ・キーボード・音・`iMouse`。詳しくは [docs/shader.md](docs/shader.md)
- 壁紙をディレクトリか zip ファイルで渡せる
- 壁紙のファイルと、壁紙が使うファイルを保存すると読み直す
- オプション: `-o`（出力）・`-f`（フレームレートの上限）・`-s`（描画する解像度の倍率）・`-l`（レイヤー）・`-p`（負荷の表示）・`-h`・`-v`。詳しくは [README](README.md#使い方) と [docs/usage.md](docs/usage.md)
- 出力の小数の倍率（`wp_fractional_scale_v1`）に合わせて描く
- Lua の壁紙のサンドボックスと、暴走したスクリプトへの制限（読み込み 2 秒・毎フレーム 0.25 秒・1 フレーム 100 万図形、5 秒戻らなければ終了コード 3 で終了）。GLSL の壁紙は 1 フレームの GPU 時間が 0.25 秒を超えたら止める

[1.1.1]: https://github.com/pithos-day/moonshade/releases/tag/v1.1.1
[1.1.0]: https://github.com/pithos-day/moonshade/releases/tag/v1.1.0
[1.0.0]: https://github.com/pithos-day/moonshade/releases/tag/v1.0.0
[0.3.0]: https://github.com/pithos-day/moonshade/releases/tag/v0.3.0
[0.2.0]: https://github.com/pithos-day/moonshade/releases/tag/v0.2.0
[0.1.0]: https://github.com/pithos-day/moonshade/releases/tag/v0.1.0
