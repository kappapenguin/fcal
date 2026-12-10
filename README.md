# fcal

Windows / Android 向けの科学技術計算アプリ。計算エンジンから UI まで Rust で実装し、
ネットワークを使わずローカルだけで動作します。

Windows 版は GPU を使わないネイティブ Win32 + GDI の軽量 UI です。
Android 版は同じ計算エンジンに egui ベースの UI を載せています。

![fcal](docs/screenshot.png)

![graph](docs/graph.png)

## 主な機能

- **正確な分数**: 有理数演算で `1/3 + 1/6 = 1/2` のような結果を縦積み分数で表示
- **微分**: `d/dx(f)` の記号微分と、`d/dx(f, a)` の指定点での値
- **グラフ**: `x` を含む式をプロット。ドラッグで移動、ホイール／ピンチでズーム
- **履歴**: 最新 100 件をローカル JSON に保存し、クリックで復元・再計算
- **5×8 キー配列**: `MODE` / `d/dx` / `GRAPH` / `HIST` / `S⇔D` 行 + 数字ブロック
- `S⇔D` で分数 ⇔ 小数を切替、`DEG/RAD` 切替、`Ans`、暗黙の積 `2(3+4)`
- キーボード入力（Windows）: 数字・演算子を直接入力、Enter で計算、Esc で AC

## 性能（Windows / release）

計測スクリプト: `powershell -ExecutionPolicy Bypass -File scripts\measure.ps1`

起動時間は「アプリのエントリから初回フレームを提示するまで」と定義します。
OS のプロセス生成・初回スキャンはアプリ外のコストとして別に記載します。

| 指標 | 実測値 |
| --- | --- |
| 起動（アプリ内部・warm） | **19〜24ms** |
| 起動（アプリ内部・cold） | **33〜42ms** |
| プロセス生成 → 初回フレーム（warm、参考） | 25〜52ms（マシン負荷で変動） |
| Working Set | **1.64MB** |
| Private Bytes | **1.8MB** |
| 実行ファイルサイズ | **378KB** |

- 計測方法: `GetProcessTimes` のプロセス生成時刻と、初回フレーム描画時にアプリが書き出す
  タイムスタンプの差（プロセス値）。アプリ内部値はアプリのエントリからの経過時間です。
- **ビルド直後の初回起動だけ**はプロセス値が 50〜70ms になることがあります。Windows が新しい
  exe をスキャンし、コードページを初回ロードするためです（アプリ内部時間は 33〜42ms）。
- GPU コンテキストを生成しないため、起動時間とメモリは GPU ドライバに依存しません。

### Android（参考値）

エミュレータ（API 35 / x86_64 / SwiftShader）で `scripts\measure_android.ps1` により実測。

| 対象 | `am start -W` TotalTime | TOTAL PSS |
| --- | --- | --- |
| fcal | 219〜302ms | 43.5MB |
| 最小 NativeActivity（単色塗りのみ） | 237〜296ms | 28.1MB |

Android は zygote / ART / SurfaceFlinger の固定コストを持ち、単色を塗るだけの
ネイティブアプリでも 50ms / 10MB を満たしません。そのため 50ms / 10MB の数値目標は
Windows 版に対して定義しています。Android 版は同じ計算エンジンで機能を提供します。

## ビルド

### Windows

```powershell
cargo build --release
# target\release\fcal.exe
```

Rust 1.81 以降。Windows 10/11 の標準 API（user32 / gdi32）のみを使用します。

### Android

前提: Android SDK（platform 35 / build-tools 35）、NDK 27、`cargo-apk`、Rust の Android ターゲット。

```bash
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --locked

export ANDROID_HOME="$HOME/Android/Sdk"          # Windows: %LOCALAPPDATA%\Android\Sdk
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
cargo apk build --lib
# target/debug/apk/fcal.apk （debug 署名でインストール可能）
```

- デスクトップ用 `bin` と Android 用 `cdylib` を併存させているため `--lib` が必要です。
- release APK は `[package.metadata.android.signing.release]` に自分の keystore を設定し、
  `cargo apk build --lib --release` で作成します（keystore はコミットしないこと）。
- パッケージ名 `com.kappapenguin.fcal`、minSdk 24 / targetSdk 35、`android.app.NativeActivity`。

### テスト

```powershell
cargo test
cargo clippy --all-targets
```

## 構成

```
src/
├─ calc/          計算エンジン（UI 非依存）
│  ├─ rational.rs   有理数
│  ├─ parser.rs     再帰下降パーサ（暗黙積・括弧の自動補完）
│  ├─ eval.rs       評価（DEG/RAD、領域エラー）
│  ├─ diff.rs       記号微分 + 簡約
│  ├─ graph.rs      サンプリング / Y 範囲フィット
│  └─ history.rs    履歴の JSON 永続化
├─ keys.rs        5×8 キー配列の共通定義
├─ ui_lite/       Windows ネイティブ UI（Win32 + GDI）
│  ├─ canvas.rs     描画プリミティブ
│  ├─ app.rs        レイアウト・入力・状態
│  └─ win32.rs      ウィンドウ、GDI バックバッファ
├─ ui/            Android UI（eframe/egui）
├─ lib.rs / main.rs
```

## ライセンス

MIT
