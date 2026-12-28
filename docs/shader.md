# GLSL の壁紙

Shadertoy の「Image」タブと同じ形で書く。`mainImage` を定義したファイルを、そのまま渡せばよい。

```glsl
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    fragColor = vec4(uv, 0.5 + 0.5 * sin(iTime), 1.0);
}
```

GLSL ES 3.00（`#version 300 es`）として、出力ごとにコンパイルする。出力するアルファは無視して 1 にする。

| uniform | 内容 |
|---|---|
| `vec3 iResolution` | 描画するバッファーのピクセルサイズ（z は 1）。`--scale` が 1 なら画面のピクセルサイズ。`scale=` を書いたバッファーの中では、そのバッファーのサイズ（下の「バッファーを軽くする」を参照） |
| `float iTime` | 読み込んでからの秒数 |
| `float iTimeDelta` | 前のフレームからの秒数 |
| `float iFrameRate` | 実際のフレームレート（下を参照） |
| `int iFrame` | 読み込んでからのフレーム数 |
| `vec4 iMouse` | マウス（下を参照） |
| `vec4 iDate` | (年, 月 - 1, 日, 0 時からの秒数)。ローカル時刻 |
| `sampler2D iChannel0`〜`3` | 画像（下の「画像」を参照）、バッファー（下の「バッファーと Common」を参照）、キーボード（下の「キーボード」を参照）、音（下の「音」を参照）、Lua で描いた絵（下の「Lua の絵」を参照）。指定していないチャンネルは黒。キューブマップと Cubemap A を指定したチャンネルは `samplerCube`（下の「キューブマップ」「Cubemap A」を参照）、3D ノイズを指定したチャンネルは `sampler3D`（下の「3D ノイズ」を参照） |
| `vec3 iChannelResolution[4]` | 画像・バッファー・キーボード・音・Lua の絵のピクセルサイズ（z は 1）。キューブマップは (面のサイズ, 面のサイズ, 1)、Cubemap A は (1024, 1024, 1)。3D ノイズは (32, 32, 32)。指定していないチャンネルは (0, 0, 0) |

`iChannel0`〜`3` に渡せるのは、画像（PNG・JPEG）、キューブマップ（正距円筒図法の画像から作る）、バッファー（Buffer A〜D）、キューブマップに描くパス（Cubemap A）、組み込みの 3D ノイズ、キーボード、PC で鳴っている音、Lua で描いた絵。音楽のファイルなどの音声と、動画は使えない。

Shadertoy の `iChannelTime`・`iSampleRate` はない。使うシェーダーはコンパイルエラーになる。

`iFrameRate` は、描いたフレームの数を 500 ms ごとに経過時間で割った値（Shadertoy と同じ数え方）。

- 前の更新から 500 ms を超えたフレームで更新し、それまでは前の値のまま。読み込んでから最初に更新するまでは `--fps` の値
- `--fps` どおりに描けていないときも、実際に描いた数で数える。遅れたフレームを詰めて描くことはないので、遅れた分だけ値が下がる
- `--fps` が 2 未満（周期が 500 ms より長い）なら毎フレーム更新され、値は `1 / iTimeDelta` になる。ただし最初の更新は、読み込んだ後の最初のフレームも数えるので、その 2 倍になる（Shadertoy と同じ数え方）
- 出力が隠れて描いていない間も経過時間に含める。描き始めた後の最初の更新は、隠れていた時間を含めた低い値になる
- 壁紙を読み直すと、`iFrame` と同じく最初からやり直す（`--fps` の値から）

## 画像

ファイルの先頭のコメントに `@iChannel0`〜`@iChannel3` で画像を指定する。例は `examples/stained.glsl`。

```glsl
// @iChannel0 photo.jpg
// @iChannel1 "my noise.png" filter=nearest wrap=clamp vflip=false
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    fragColor = texture(iChannel0, fragCoord / iResolution.xy);
}
```

- 書ける場所は、ファイルの先頭から、コメント（`//` と `/* */`）と空行が続く間。ライセンス表記の `/* */` の後ろにも書ける。それより後ろの行に書いた指定はエラーになる
- 指定は 1 行に 1 つ、行の頭に書く。`/* 説明 */ // @iChannel0 a.png` のように、ブロックコメントを閉じたすぐ後ろの行コメントに書いた指定は `must be at the start of a line` のエラーになる（#148）
- 先頭のコメントより後ろでは、ブロックコメント（`/* */`）の中に行の頭から書いた指定もエラーになる。先頭のコメントの中のブロックコメントなら、中の指定は読まず、エラーにもならない
- パスは、壁紙のファイルがあるディレクトリからの相対パス、絶対パス、`~/` で始まるパス（ホームディレクトリから）のどれか。空白を含むパスは `"` で囲む。zip ファイルで渡したときは、`~/` と絶対パスは書けない（使い方の詳細の[「ディレクトリと zip ファイル」](usage.md#ディレクトリと-zip-ファイル)を参照）
- 読めるのは普通のファイル（シンボリックリンクの先が普通のファイルのものを含む）だけで、1 つ 256MiB まで。`/dev/zero` のようなデバイスファイル・FIFO・ディレクトリは `not a regular file`、256MiB を超えるファイルは `max 256 MiB per file` のエラーになる（#122）。バッファー・Common・Cubemap A のファイルも同じ
- 形式は PNG と JPEG。JPEG の EXIF の向き（Orientation）は反映する。縦横はそれぞれ GPU のテクスチャーの上限（`GL_MAX_TEXTURE_SIZE`）まで
- デコードした画素（横 × 縦 × 4 バイト）の合計は、壁紙 1 つで 1GiB まで（16384×16384 の画像 1 枚分。`--memory` で変えられる。使い方の詳細の[「メモリーの上限」](usage.md#メモリーの上限)）。GLSL の壁紙は、すべてのパス（Image・Buffer A〜D・Cubemap A）の画像の合計。同じファイルを何度指定しても、指定ごとに数える。画素をデコードする前に縦横で確かめ、超えると `Use fewer or smaller images` のエラーになる（#121）
- オプション（どれも省略できる）:

| オプション | 値 | 既定 |
|---|---|---|
| `filter` | `nearest` / `linear` / `mipmap` | `mipmap` |
| `wrap` | `clamp` / `repeat` | `repeat` |
| `vflip` | `true` / `false` | `true` |

- `vflip=true` は、画像の上が画面の上に来る向き（`fragCoord / iResolution.xy` で画像の左下が画面の左下に来る）
- 既定の値は、Shadertoy のサイトで iChannel に新しく画像を指定したときの設定（mipmap・repeat・vflip 有効）と同じ
- 大文字・小文字を問わず `@ichannel`・`@image`・`@buffer`・`@common`・`@cubemap` で始まる名前は指定として確かめ、正しくなければエラーにする（`@iChannel4`・`@ichannel0`・`@bufferE`・`@cubemapB` など）。`@lua` も指定として確かめ、`@Lua` のような大文字・小文字の違いはエラーにする。それ以外の `@author` などは、ただのコメントとして無視する
- 画像はすべての出力で 1 回だけ読み込み、出力の間で共有する。読み込みは、壁紙のファイルを読むときに行う（読み込む間は描画が止まる。4K の JPEG のデコードは、#36 の計測で約 20ms）

## バッファーと Common

Shadertoy の Buffer A〜D と Common のタブを、それぞれ別のファイルに書く。Image のファイル（moonshade に渡すファイル。ディレクトリか zip ファイルを渡すときは、その中の `main.glsl` か `main.frag`）の先頭のコメントで、バッファーと Common のファイルを宣言し、`@iChannel` にバッファーの名前を書いて読む。例は `examples/reaction/`（`main.glsl` が Image のファイル）。

```glsl
// main.glsl（Image）
// @bufferA sim.glsl
// @common common.glsl
// @iChannel0 bufferA
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    fragColor = texture(iChannel0, fragCoord / iResolution.xy);
}
```

```glsl
// sim.glsl（Buffer A）。自分を読むと前のフレームの結果になる
// @iChannel0 bufferA filter=nearest
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec4 prev = texelFetch(iChannel0, ivec2(fragCoord), 0);
    fragColor = iFrame == 0 ? vec4(0.0) : prev + vec4(iTimeDelta);
}
```

- `@bufferA`〜`@bufferD` と `@common` は、Image のファイルにだけ書ける。パスの書き方は画像と同じ（Image のファイルがあるディレクトリから）
- 宣言のパスの後ろに `format=`・`scale=` を書くと、そのバッファーの形式と解像度を変えて軽くできる（下の「バッファーを軽くする」を参照）
- `@iChannel0 bufferA` のように、チャンネルにバッファーの名前（`bufferA`〜`bufferD`）を書く。Image のファイルでも、バッファーのファイルでも書ける。宣言していないバッファーはエラーになる。`bufferA` という名前の画像のファイルは `./bufferA` と書く
- バッファーのファイルは Shadertoy の Buffer のタブと同じ形（`mainImage` を定義する）で、自分の `@iChannel` を書ける。画像のパスは、そのファイルがあるディレクトリから探す
- Common のファイルの中身は、すべてのパスの uniform の宣言の後、パスのソースの前に入る（Shadertoy と同じ）。Common のファイルには指定を書けない
- 毎フレーム、A → B → C → D → Image の順に描く（変わらないパスは 1 回だけ描く。下の「変わらないパス」を参照。Cubemap A を使う壁紙では D と Image の間に描く。下の「Cubemap A」を参照。Lua の絵を使う壁紙では A の前に描く。下の「Lua の絵」を参照）。自分より前のバッファーを読むと今のフレームの結果、自分か後ろのバッファーを読むと前のフレームの結果になる（Shadertoy と同じ）
- バッファーの形式は、書かなければ RGBA32F（Shadertoy と同じ）。書いた値はアルファも含めてそのまま残り、0〜1 に丸められない
- バッファーのサイズは、`scale=` を書かなければ描画するバッファーのピクセル（Image の `iResolution` と同じ）で、出力ごとに持つ。最初と、壁紙を読み直したとき（`iFrame` が 0 に戻る）は (0, 0, 0, 0) から始まる。出力のサイズが変わったときは、重なる範囲（左下から）の中身を写し、ほかは 0 にする
- オプション（どれも省略できる）:

| オプション | 値 | 既定 |
|---|---|---|
| `filter` | `nearest` / `linear` / `mipmap` | `linear` |
| `wrap` | `clamp` / `repeat` | `clamp` |

- 既定の値は、Shadertoy のサイトで iChannel にバッファーを指定したときの設定と同じ。`vflip` は書けない（エラーになる）
- `filter=mipmap` で読むバッファーは、描くたびにミップマップを作る。その分 GPU 時間が増える。どのパスも mipmap で読まないバッファーでは作らない
- GPU が `GL_OES_texture_float_linear` に対応していなければ、起動時に警告を出し、RGBA32F のバッファーの `linear`・`mipmap` を `nearest` として読む（Shadertoy と同じ）。`format=rgba16f` のバッファーは、この拡張機能がなくても `linear`・`mipmap` で読める
- Common のエラーは、行番号の前の数字が 1 になる（Mesa では `1:行(列)`。パスのファイルは `0:行(列)`）。Common の中で閉じていない括弧などは、続くパスのファイルの位置でエラーになることがある
- VRAM（`format=`・`scale=` を書かないとき）: 1 つのバッファーにつき、RGBA32F のテクスチャーを 2 枚（前のフレームの結果と、今描いている方）、出力ごとに持つ。1 枚は 横 × 縦 × 16 バイト。#58 の計測では、バッファーを使わない壁紙と比べて、1920×1080 でバッファー 1 つが約 66MiB、4 つが約 255MiB、3840×2160 で 4 つが約 1.0GiB 増えた（1 つの出力あたり）。`filter=mipmap` で読むバッファーは、計算ではさらに約 1/3 増える（測っていない）。`--scale 0.5` で約 1/4 になる

### バッファーを軽くする

バッファーは、計算をほとんどしなくても、全画面に描いて読むだけで負荷がかかる。CPU とメモリーを共有する内蔵 GPU では特に大きい。
Image のファイルの宣言に、バッファーごとに形式と解像度を書ける（#177）。例は `examples/petals/`（ぼかしに使う）。

```glsl
// main.glsl（Image）
// @bufferA blur.glsl format=rgba16f scale=0.5
// @iChannel0 bufferA
```

| オプション | 値 | 既定 |
|---|---|---|
| `format` | `rgba32f` / `rgba16f` | `rgba32f` |
| `scale` | 0.125〜1 の数（縦横の倍率） | `1` |

- `format=rgba16f`: 1 画素が 8 バイトになり、VRAM が半分になる。負の値と 1 を超える値は残るが、細かさは約 3 桁に落ちる（2048 を超える整数は丸められる）。色やぼかしには足りるが、座標や大きな数を貯めるとき、小さい値を長い時間足し込むときは `rgba32f` のままにする。使うチャンネルが 2 つまでなら、丸めで落ちる端数を残りのチャンネルに持たせて補う方法もある（例は `examples/reaction/` の `store`・`load`）
- `scale=0.5`: 縦横を半分にして描く（画素の数は 1/4）。サイズは、描画するバッファーのピクセルに倍率を掛けて四捨五入したもの（`--scale` と同じ丸め方。`--scale` を付けたときは、その後のサイズに掛ける）
- 縮小したバッファーの中では、`iResolution`・`fragCoord`・`iMouse` は、そのバッファーのピクセルになる。`fragCoord / iResolution.xy` で位置を求めるシェーダーは、そのままで同じ絵を粗く描く。ピクセルの数で距離を書いた所（`fragCoord + vec2(5.0, 0.0)` など）は、画面の上では倍率の分だけ大きくなる
- 縮小したバッファーを読むときは、`texture(iChannelN, fragCoord / iResolution.xy)` のように 0〜1 の座標で読む。`filter` の既定（`linear`）なら、間がなめらかに補われる。`texelFetch` の座標と `iChannelResolution` は、縮小したサイズになる
- 縮小したバッファーから、ほかのバッファーや Lua の絵を読むと、間の画素を飛ばして読む。細かい点がちらつくときは、読む側に `filter=mipmap` を書く
- Cubemap A と Lua の絵には書けない（エラーになる）
- Shadertoy にはない指定。どちらも書かなければ Shadertoy と同じになる
- 負荷の目安は #177 の計測（Radeon 780M、1920×1200、計算をほとんどしないバッファー 4 枚）: 書かないと約 12.7ms、`format=rgba16f` で約 4.5ms、`scale=0.5` で約 3.5ms

### 変わらないパス

何度描いても同じ絵になるバッファーと Cubemap A は、最初に 1 回だけ描き、後のフレームでは描かずに使い回す（#189）。動かない背景や、模様を計算した表などを、別のパスに分けておくと軽くなる。例は `examples/planet/`（`sky.glsl` の空）。

次のどれも使わないパスを、変わらないとみなす。1 つでも使えば、毎フレーム描く。

- `iTime`・`iTimeDelta`・`iFrame`・`iFrameRate`・`iMouse`・`iDate`
- `@iChannel` に指定した、`keyboard`・`audio`・`lua`・自分自身・後に描くパス・変わるパス（読んでいなくても、指定してあれば使うとみなす）

描き直すのは、壁紙を読み直したときと、描画する解像度（出力のサイズや `--scale`）が変わったとき。Image は、いつも毎フレーム描く。

Shadertoy では、動かない絵を `if (iFrame > 0)` で前のフレームから写して軽くすることがある。この書き方は `iFrame` を使うので、毎フレーム写す。写す部分を消すと 1 回だけ描くようになり、もっと軽くなる。

## キューブマップ

画像の指定に `type=cubemap` を付けると、正距円筒図法（縦横比 2:1 のパノラマ）の画像からキューブマップを作り、`samplerCube` で読める。360° 写真などのパノラマを、PNG か JPEG でそのまま使える（#68）。例は `examples/marbles.glsl`。

```glsl
// @iChannel0 sky.jpg type=cubemap
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 p = (2.0 * fragCoord - iResolution.xy) / iResolution.y;
    vec3 rd = normalize(vec3(p, -1.5));  // -Z を向くカメラ
    fragColor = texture(iChannel0, rd);
}
```

- 画像の向き: 画像の中心が -Z、右へ 1/4 進んだ位置が +X、上が +Y。経度 lon（-π〜π、中心が 0）・緯度 lat（-π/2〜π/2、上が正）の画素は、方向 `(sin(lon)·cos(lat), sin(lat), -cos(lon)·cos(lat))` に当たる。Shadertoy の組み込みのキューブマップを、この式で正距円筒図法に広げた絵と、チャンネルのサムネイルが一致する（#68）
- 画像の縦横比はちょうど 2:1 にする。そうでなければエラーになる
- 面のサイズは画像の幅 ÷ 4（4 で割り切れなければ切り捨て）。縦横が `GL_MAX_TEXTURE_SIZE` を超える画像と、面のサイズが `GL_MAX_CUBE_MAP_TEXTURE_SIZE` を超える画像はエラーになる
- オプションは `filter`（`nearest` / `linear` / `mipmap`、既定 `mipmap`。Shadertoy と同じ）だけ。`wrap` は面の境目が常につながるので意味がなく、`vflip` は Shadertoy のキューブマップにない。どちらも書くとエラーになる
- `textureSize(iChannelN, 0)` は面のサイズを返す（Shadertoy では常に 1 になる）
- 読み込むときに 1 回だけ、GPU で画像を 6 面に写す。`filter=mipmap` なら、その後にミップマップを作る
- VRAM: 計算では、幅 W の画像で、キューブマップ（mipmap 付き）は約 2W² バイト（同じ画像を普通の画像として mipmap 付きで読むと約 2.7W² バイト）。写す間だけ、元の画像のテクスチャー（2W² バイト）も持つ（どちらも測っていない）
- Lua の壁紙では使えない

## Cubemap A

Shadertoy の Cubemap A のタブ（キューブマップに描くパス）を、別のファイルに書く。Image のファイルの先頭のコメントで `@cubemapA` と宣言し、`@iChannel` に `cubemapA` と書くと `samplerCube` で読める（#72）。例は `examples/planet/`（`main.glsl` が Image のファイル）。

```glsl
// main.glsl（Image）
// @cubemapA cube.glsl
// @iChannel0 cubemapA
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 p = (2.0 * fragCoord - iResolution.xy) / iResolution.y;
    fragColor = texture(iChannel0, normalize(vec3(p, -1.5)));
}
```

```glsl
// cube.glsl（Cubemap A）。自分を読むと前のフレームの結果になる
// @iChannel0 cubemapA
void mainCubemap(out vec4 fragColor, in vec2 fragCoord, in vec3 rayOri, in vec3 rayDir) {
    vec3 prev = texture(iChannel0, rayDir).rgb;
    vec3 sky = 0.5 + 0.5 * rayDir * sin(iTime);
    fragColor = vec4(mix(prev, sky, 0.05), 1.0);
}
```

- `@cubemapA` は Image のファイルにだけ書ける。パスの書き方は画像・バッファーと同じ（Image のファイルがあるディレクトリから）
- `@iChannel0 cubemapA` のように、チャンネルに `cubemapA` と書く。Image・バッファー・Cubemap A のどのファイルでも書ける。宣言していなければエラーになる。`cubemapA` という名前の画像のファイルは `./cubemapA` と書く
- Cubemap A のファイルは、Shadertoy の Cubemap A のタブと同じく `mainCubemap(out vec4 fragColor, in vec2 fragCoord, in vec3 rayOri, in vec3 rayDir)` を定義する。自分の `@iChannel` を書ける。画像のパスは、そのファイルがあるディレクトリから探す。Common も、ほかのパスと同じように入る
- 毎フレーム、6 面すべてに描く（変わらないパスは 1 回だけ。下の「変わらないパス」を参照）。`rayDir` は、描いている画素を `texture(iChannelN, rayDir)` で読むときの向きの単位ベクトル。`rayOri` は (0, 0, 0)（Shadertoy で確かめた値）。`fragCoord` は面の中の画素の位置（0〜1024）
- Cubemap A の中の `iResolution` は、面のサイズではなく、Image と同じ描画するバッファーのサイズになる（Shadertoy と同じ）。ほかの uniform も Image と同じ値
- 描く順番は Buffer A〜D → Cubemap A → Image。Image から読むと今のフレームの結果、バッファーと Cubemap A 自身から読むと前のフレームの結果になる（Shadertoy で確かめた。Buffer B〜D と Cubemap A の順番は確かめていない）
- 面のサイズは 1024、形式は RGBA16F（Shadertoy と同じ）。書いた値はアルファも含めてそのまま残り、0〜1 に丸められないが、16 ビットの浮動小数点数なので細かさは約 3 桁（例えば 2048 を超える整数は丸められる）
- 最初と、壁紙を読み直したとき（`iFrame` が 0 に戻る）は (0, 0, 0, 0) から始まる。出力のサイズや `--scale` が変わっても、中身を残す（Shadertoy と同じ）
- 読む側の `iChannelResolution` は (1024, 1024, 1)、`textureSize(iChannelN, 0)` は 1024
- オプションは `filter`（`nearest` / `linear` / `mipmap`、既定 `linear`。Shadertoy と同じ）だけ。`wrap` は面の境目が常につながるので意味がなく（Shadertoy でも clamp しか選べない）、`vflip` はキューブマップにない。どちらも書くとエラーになる
- `filter=mipmap` で読むときは、描くたびにミップマップを作る。その分 GPU 時間が増える
- 負荷: 変わらないパス（上の「変わらないパス」を参照）でなければ、毎フレーム 1024 × 1024 × 6 面（約 630 万画素。1920×1080 の約 3 倍）を描く。1 フレームの GPU 時間の制限（0.25 秒）には Cubemap A を描く時間も含む
- VRAM: 計算では、1 つの出力あたり、1024 × 1024 × 6 面 × 8 バイトのキューブマップを 2 枚（前のフレームの結果と、今描いている方）で 96MiB。`filter=mipmap` で読むと、さらに約 1/3 増える（どちらも測っていない）
- Lua の壁紙では使えない

## 3D ノイズ

`@iChannel0`〜`@iChannel3` に `noise3d-grey` か `noise3d-rgba` と書くと、moonshade が作る 32×32×32 のノイズを `sampler3D` で読める。Shadertoy の組み込みの 3D ノイズ（グレーと RGBA の 2 種類）の代わりに使う。例は `examples/clouds.glsl`。

```glsl
// @iChannel0 noise3d-grey
// @iChannel1 noise3d-rgba filter=nearest
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec3 p = vec3(fragCoord / iResolution.y, iTime * 0.1);
    fragColor = vec4(vec3(texture(iChannel0, p).r), 1.0);
}
```

| 名前 | 形式 | 中身 |
|---|---|---|
| `noise3d-grey` | R8（`.r` だけが値で、`.gba` は (0, 0, 1)） | `noise3d-rgba` のバイト列の先頭 32³ バイト |
| `noise3d-rgba` | RGBA8 | ボクセルごと・チャンネルごとに 0〜1 の一様な乱数 |

- 中身は Shadertoy のファイルとは違う。どちらも、隣り合うボクセルやチャンネルの間に相関のない一様な乱数（#70）
- 乱数の種は固定なので、起動ごと・出力ごと・読み直すごとに同じノイズになる
- オプションは `filter`（`nearest` / `linear` / `mipmap`、既定 `mipmap`）と `wrap`（`clamp` / `repeat`、既定 `repeat`）。`wrap` は 3 軸（s・t・r）すべてにかかる。`vflip` は書けない（エラーになる）
- 名前は大文字・小文字も含めて正確に書く。`noise3d` で始まるほかの名前（`noise3d-gray`・`Noise3D-rgba` など）はエラーになる。`noise3d` で始まる名前の画像のファイルは `./noise3d-rgba.png` のように書く
- 3D ノイズを指定したチャンネルは `sampler3D` になるので、`texture(iChannelN, vec3)` で読む。`vec2` で読むとコンパイルエラーになる
- ノイズは最初に使うときに 1 回だけ作る（#70 の計測で、作るのに約 35µs、GPU に送るのに 1 枚あたり約 2ms 以下）

## キーボード

`@iChannel0 keyboard` のように、チャンネルに `keyboard` と書くと、Shadertoy のキーボードと同じテクスチャーを読める。例は `examples/keylight.glsl`。

```glsl
// @iChannel0 keyboard
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    float space = texelFetch(iChannel0, ivec2(32, 0), 0).x;
    fragColor = vec4(vec3(space), 1.0);
}
```

- テクスチャーは 256×3 で、値は赤のチャンネルの 0 か 1。x はブラウザーの `keyCode`（`A`〜`Z` は 65〜90、`0`〜`9` は 48〜57、Space は 32、矢印キーは 37〜40）
- y = 0 は押している間、y = 1 は押したフレームだけ、y = 2 は押すたびに切り替わる
- キーはキーボードの配列に従う（キーに書かれた文字の番号になる）。Shift などを押していても同じ番号になる。左右の Shift・Ctrl・Alt は同じ番号（16・17・18）
- US 配列にない記号のキー（JIS 配列の `@` など）や、日本語の入力のキー（変換など）は、番号がないので出ない
- `filter` などの設定は書けない（nearest・clamp で読む）。`keyboard` という名前の画像のファイルは `./keyboard` と書く
- バッファーのファイルにも書ける。Common のファイルには書けない

キーが届くのは、壁紙にキーボードのフォーカスがあるときだけ。`keyboard` を指定した壁紙を読み込むと、壁紙の layer surface を `keyboard_interactivity` の `on_demand` にして、フォーカスを受け取れるようにする。フォーカスがいつ来るか（壁紙をクリックしたときなど）はコンポジター次第。ウィンドウがフォーカスを持っている間は、キーは壁紙に届かない。

- キーが届くのは、フォーカスを持っている出力の壁紙だけ（マウスと同じ）。ほかの出力の壁紙では、キーを押していない扱いになる
- フォーカスが外れたら、押しているキーをすべて離した扱いにする
- キーボードを使わない壁紙では、今までどおり `none` のままにし、フォーカスを受け取らない
- コンポジターの wlr-layer-shell がバージョン 4 より古く `on_demand` を使えなければ、警告を出してキーを使えないままにする

## 音

`@iChannel0 audio` のように、チャンネルに `audio` と書くと、PC で鳴っている音（既定の出力のモニター）のスペクトルと波形を、Shadertoy の音声の入力と同じ形のテクスチャーで読める。例は `examples/spectrum.glsl`。

```glsl
// @iChannel0 audio
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    float level = texture(iChannel0, vec2(uv.x, 0.25)).x; // スペクトル
    float wave = texture(iChannel0, vec2(uv.x, 0.75)).x;  // 波形
    fragColor = vec4(vec3(step(uv.y, level)), 1.0);
}
```

- テクスチャーは 512×2 で、値は赤のチャンネルの 0〜1（8 ビット）。linear・clamp で読む（ミップマップはない）
- y = 0 の行はスペクトル。x = 0〜511 が 0Hz〜12kHz（1 本あたり約 23.4Hz）
- y = 1 の行は波形。直近の 512 サンプル（約 10.7 ms）を古い順に並べる。0.5（正確には 128/255）が振幅 0
- 値の計算は、Shadertoy が使っている Web Audio の `AnalyserNode` の既定と同じ:
  - 48kHz の直近の 2048 サンプルを左右で平均し、Blackman 窓を掛けて FFT する。振幅は 2048 で割る
  - スペクトルは、振幅をフレームごとに平滑化（前の値 × 0.8 + 今の値 × 0.2）してから dB にし、-100dB〜-30dB を 0〜1 に写す
  - 波形は、-1〜1 のサンプルを 0〜1 に写す
- `filter` などの設定は書けない。`audio` という名前の画像のファイルは `./audio` と書く
- バッファーと Cubemap A のファイルにも書ける。Common のファイルには書けない

音は、`audio` を指定した壁紙を読み込んだときだけ取り込む。音を使わない壁紙では取り込まない。

- 取り込みには PulseAudio のライブラリー `libpulse-simple.so.0` を、実行するときに読み込んで使う。PulseAudio と PipeWire（pipewire-pulse）のどちらでも動く。moonshade のビルドとリンクには要らない
- 取り込んでいる間は、ミキサー（`pactl list source-outputs` など）に、アプリ名 `moonshade` の録音として出る
- 選べる入力は、既定の出力のモニター（`@DEFAULT_MONITOR@`）だけ。マイクは選べない
- ライブラリーがない・サーバーにつなげない・取り込みの途中で接続が切れたときは、警告を 1 回出して無音（スペクトルは 0、波形は 0.5）にし、壁紙は止めない。ライブラリーがないときはそのまま無音で続ける。サーバーにつなげない・接続が切れたときは 3 秒おきにつなぎ直し、つながったら `moonshade: audio: connected again` と出す
- 取り込みは別のスレッドで行い、描くときは最新のサンプルを読むだけにする。同じ時刻に描く出力は、同じ値を読む

## Lua の絵

Lua で動かして描いた絵を、テクスチャーとして読める（#174）。Lua のファイルを、Image のファイルの先頭のコメントで `@lua` と宣言し、`@iChannel` に `lua` と書く。例は `examples/petals/`（`main.glsl` が Image のファイル）。

```glsl
// main.glsl（Image）
// @lua petals.lua
// @iChannel0 lua
void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = fragCoord / iResolution.xy;
    vec3 bg = vec3(0.1, 0.1, 0.2) + 0.1 * uv.y;
    vec4 lua = texture(iChannel0, uv);
    fragColor = vec4(lua.rgb + bg * (1.0 - lua.a), 1.0);
}
```

```lua
-- petals.lua。clear を呼ばなければ、描いていないところは透明になる
local t = 0
function update(dt) t = t + dt end
function draw()
  color(1, 0.7, 0.8, 0.9)
  ellipse(screen.w / 2 + math.cos(t) * 200, screen.h / 2, 20, 10, t)
end
```

- `@lua` は Image のファイルに 1 回だけ書ける。パスの書き方は画像・バッファーと同じ（Image のファイルがあるディレクトリから）
- `@iChannel0 lua` のように、チャンネルに `lua` と書く。Image・バッファー・Cubemap A のどのファイルでも書ける。宣言していなければエラーになる。`lua` という名前の画像のファイルは `./lua` と書く
- Lua のファイルは [Lua の壁紙](lua.md)と同じように書く。コールバック・描画関数・`@image`・マウス・キーボード・音・サンドボックス・制限は、どれも Lua の壁紙と同じ。`@image` のパスは、Lua のファイルがあるディレクトリから探す。マウス・キーボード・音は、Lua と GLSL の両方で使える
- 毎フレーム、どのパスよりも先に描く。どのパスから読んでも、今のフレームの絵になる
- 毎フレーム、透明（0, 0, 0, 0）から描く。`clear` を呼ぶと、その色の不透明になる
- 色は、アルファを掛けた形（premultiplied）で入っている。背景との合成は `lua.rgb + bg * (1.0 - lua.a)` と書く。`mix(bg, lua.rgb, lua.a)` ではアルファが二重に掛かり、暗くなる
- `blend("add")` で描いた図形と画像は、色だけを足し、アルファを変えない。上の式で合成すると、背景の上に光を足した色になる
- `-- @keep` を書くと、前のフレームの絵の上に描く。最初と、壁紙を読み直したとき、描画するバッファーのピクセルサイズが変わったときは、透明から始まる。半透明の黒を重ねて前の絵を薄くする書き方では、透明ではなく不透明の黒に近づき、背景が隠れる
- テクスチャーのサイズは描画するバッファーのピクセル（`iResolution` と同じ）で、出力ごとに持つ。Lua の座標は、Lua の壁紙と同じく `--scale` によらず出力のピクセル。画面の上に描いた図形は、`fragCoord / iResolution.xy` で読むと画面の上に来る
- 形式は RGBA16F。1 を超えた明るさも残る。GPU が RGBA16F に描けなければ RGBA8 で作り、標準エラー出力にそう出す
- オプションは `filter`（`nearest` / `linear` / `mipmap`、既定 `linear`）と `wrap`（`clamp` / `repeat`、既定 `clamp`）。バッファーと同じ。`vflip` は書けない（エラーになる）。`filter=mipmap` で読むときは、描くたびにミップマップを作る
- Lua のファイルと、そこから指定した画像を保存すると、壁紙全体を読み直す。Lua の変数と乱数も、`iTime`・`iFrame` と一緒に最初からになる
- `// @lua` を書けるのは GLSL の壁紙だけ。Lua のファイルから GLSL の uniform に値を渡すことはできない
- VRAM: 計算では、1 つの出力あたり、横 × 縦 × 8 バイト（1920×1080 で約 16MiB、3840×2160 で約 63MiB）。`filter=mipmap` で読むと、さらに約 1/3 増える（どちらも測っていない）

## iMouse

Shadertoy と同じく、ボタンを押している間のドラッグを表す。座標は `fragCoord` と同じく、左下が原点の、描画するバッファーのピクセル（`scale=` を書いたバッファーの中では、そのバッファーのピクセル）。

- `xy`: ドラッグ中の今の位置。ボタンを離した後は、最後の位置のまま
- `zw`: ドラッグを始めた位置。`z` はボタンを押している間だけ正、`w` は押した最初のフレームだけ正。それ以外は負になる（絶対値は始めた位置のまま）
- どのボタン（左・右・中・サイドボタン）でも反応する。押すたびにその位置からドラッグを始め直し、どれかのボタンを離すとドラッグが切れる
- コンポジターからカーソルが壁紙を離れたと知らされたら（Wayland の `Leave`）、ボタンを離した扱いにする。ドラッグ中に壁紙の外の座標が届いたときは、その座標をそのまま渡す
- 一度も押していなければ、すべて 0

## 対応する版

Image のファイル（ディレクトリか zip ファイルを渡すときは、その中の `main.glsl` か `main.frag`）の先頭のコメントに `// @moonshade 1.2` のように書くと、壁紙が使う機能を持つ moonshade の版を示せる（#165）。

```glsl
// @moonshade 1.2

void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    fragColor = vec4(0.0);
}
```

- 書いた版より本体が古ければ（メジャーかマイナーのどちらかが新しい版を書いたとき）、`@moonshade: this wallpaper needs moonshade 1.2 or later (this is 1.0.0)` のエラーになる。ほかのエラーと同じく、直前のフレームを表示したまま止まり、ファイルを直して保存すれば再開する
- 書ける版は `1`（メジャーバージョン）か `1.2`（メジャー.マイナー）。`1` は `1.0` と同じ。パッチバージョン（`1.2.3`）や数字でないものは書けず、エラーになる
- 1 回だけ書く。同じ版でも 2 回書くとエラーになる。`@Moonshade`・`@moonshadeX` のように `moonshade` で始まる別の名前は、書き間違いとしてエラーになる
- 書かなければ、版を比べない（1 とみなす）
- 1.0.0 より前の本体（0.x）では、`@moonshade 1` もエラーになる
- `@moonshade` を知らない 0.3.0 以前の本体は、この行をただのコメントとして読み飛ばす
- バッファー・Common・Cubemap A のファイルには書けない。書くとエラーになる。`@lua` の Lua のファイルには、`-- @moonshade 1.2` の形で書ける（Lua の壁紙の[「対応する版」](lua.md#対応する版)と同じ）

## エラーと重すぎるシェーダー

- 起動時にファイルを読めなければ、Lua の壁紙と同じように終了コード 1 で終了する
- 画像の指定の書き間違いや、画像を読めない（ファイルがない・普通のファイルでない・壊れている・大きすぎる）ときは、コンパイルエラーと同じように止まる。画像を直して保存すれば再開する。指定した画像は、読めなかったものも見張っている（zip ファイルで渡したときは、zip ファイルを見張る）
- バッファー・Common・Cubemap A のファイルを読めないとき、宣言していないバッファーや Cubemap A を読もうとしたときも、同じように止まる。宣言したファイルは、読めなかったものも見張っている（zip ファイルで渡したときは、zip ファイルを見張る）
- `@lua` のファイルを読めないとき、Lua の読み込み・実行のエラーと、時間・図形の数・メモリーの制限を超えたとき（Lua の壁紙の[「エラーと無限ループ」](lua.md#エラーと無限ループ)と同じ）も、壁紙全体が同じように止まる
- バッファーを使う壁紙は、GPU が `GL_EXT_color_buffer_float`（RGBA32F のテクスチャーへの描画）に対応していなければ、エラーとして止まる。すべてのバッファーが `format=rgba16f` なら、`GL_EXT_color_buffer_half_float` だけに対応した GPU でも動く。VRAM が足りずにバッファーを作れないときも、同じように止まる
- Cubemap A を使う壁紙は、GPU が `GL_EXT_color_buffer_float` か `GL_EXT_color_buffer_half_float`（RGBA16F のテクスチャーへの描画）に対応していなければ、エラーとして止まる。VRAM が足りずに作れないときも、同じように止まる
- コンパイルエラーは標準エラー出力に出して、直前のフレームを表示したまま止まる。ファイルを直して保存すれば再開する
- 1 フレームの GPU 時間（バッファーや Cubemap A、`@lua` を使う壁紙では、すべてのパスと Lua の絵の描画、ミップマップの作成を合わせた時間）が 0.25 秒を超えたら、エラーとして同じように止める。GPU 時間は `GL_EXT_disjoint_timer_query` で測るので、止まるのは超えたフレームの数フレーム後になる。この拡張機能がない環境では、起動時に警告を出し、時間を見張らずに描く
- 終わらないループ（`while (true)` など）は止められない。描画が戻らなくなり、最後は GPU ドライバーが GPU をリセットする。そのあいだ、画面全体が固まることがある
