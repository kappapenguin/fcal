# fcal

Windows / Android 向けの科学技術計算アプリ。Rust 製で、ネットワークを使わずローカルで動作します。
Windows 版は GPU を使わないネイティブ Win32 + GDI、Android 版は同じ計算エンジンに egui UI を載せています。

![fcal](docs/screenshot.png)

## 機能

- 有理数による正確な計算と、入力式・結果の両方での縦積み分数・上付き累乗・`√` 表示（`1/3 + 1/6 = 1/2`）
- 式ブロックのタップ／ドラッグによるキャレット指定と途中挿入・削除
- 記号微分 `d/dx(f)` と、指定点での値 `d/dx(f, a)`
- グラフ表示（ドラッグで移動、ホイール／ピンチでズーム）
- 履歴 100 件のローカル保存・復元
- 関数電卓レイアウトのキー配列（6 列の関数パネル＋5 列の数値パッド、分数キーは縦積み表示）、`DEG/RAD`、`S⇔D`、`Ans`、暗黙の積 `2(3+4)`
- キーボード入力対応（文字・矢印・Home・End・Backspace・Delete・Enter で計算・Esc で AC）

## 性能（Windows / release）

| 指標 | 実測 |
| --- | --- |
| 起動（初回 / 2 回目以降の中央値） | 51.9ms / 50.9ms |
| メモリ（Working Set / Private） | 1.68MB / 2.0MB |
| 実行ファイルサイズ | 418KB |

計測: `powershell -ExecutionPolicy Bypass -File scripts\measure.ps1`。
Android（API 35 エミュレータ）は 219〜302ms / PSS 43.5MB で、OS 固定費のため
50ms / 10MB の数値目標は Windows 版に適用しています。

## ビルド

### Windows

```powershell
cargo build --release
# target\release\fcal.exe
```

### Android

Android SDK（platform 35 / build-tools 35）、NDK 27、`cargo-apk` が必要です。

```bash
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --locked

export ANDROID_HOME="$HOME/Android/Sdk"
export ANDROID_NDK_HOME="$ANDROID_HOME/ndk/27.3.13750724"
cargo apk build --lib
# target/debug/apk/fcal.apk
```

`bin` と `cdylib` を併存させているため `--lib` が必要です。release APK は
`[package.metadata.android.signing.release]` に自分の keystore を設定して作成します。

### 配布物のステージング

ビルド済みバイナリを `dist/` にまとめ、SHA-256 を記録します。

```powershell
powershell -ExecutionPolicy Bypass -File scripts\package.ps1
# dist\fcal-<version>-windows-x64.exe
# dist\fcal-<version>-android-debug.apk
# dist\SHA256SUMS.txt
```

`-SkipBuild` でビルドを省略、`-SkipAndroid` で Android を含めずに実行できます。
Android の成果物は debug 署名です（配布用 keystore を設定した release APK は別途作成）。

### テスト

```powershell
cargo test
cargo clippy --all-targets
```

## ライセンス

MIT
