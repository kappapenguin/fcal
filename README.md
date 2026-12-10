# fcal

Windows / Android 向けの科学技術計算アプリ。Rust 製で、ネットワークを使わずローカルで動作します。
Windows 版は GPU を使わないネイティブ Win32 + GDI、Android 版は同じ計算エンジンに egui UI を載せています。

![fcal](docs/screenshot.png)

## 機能

- 有理数による正確な計算と、縦積み分数の表示（`1/3 + 1/6 = 1/2`）
- 記号微分 `d/dx(f)` と、指定点での値 `d/dx(f, a)`
- グラフ表示（ドラッグで移動、ホイール／ピンチでズーム）
- 履歴 100 件のローカル保存・復元
- 5×8 キー配列、`DEG/RAD`、`S⇔D`、`Ans`、暗黙の積 `2(3+4)`
- Windows はキーボード入力に対応（Enter で計算、Esc で AC）

## 性能（Windows / release）

| 指標 | 実測 |
| --- | --- |
| 起動（cold / warm） | 33〜42ms / 19〜24ms |
| メモリ（Working Set / Private） | 1.64MB / 1.8MB |
| 実行ファイルサイズ | 378KB |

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

### テスト

```powershell
cargo test
cargo clippy --all-targets
```

## ライセンス

MIT

## 組版入力・タップ編集

入力式は `mathfmt` で組版され、分数は縦積み、累乗は上付き、`√` は上線付きで描画されます。
式ブロックはタップ/ドラッグで任意のキャレット位置へ移動できます（キャレットは常に可視）。

- キーボード: `Text` / `Backspace` / `Delete` / `←` / `→` / `Home` / `End` / `Enter`（計算）/ `Escape`（AC）
- キーパッド: `Insert` / `Backspace` / `Ans` はキャレット挿入
- Android: キー最小高さ 42pt 以上、status bar 用 safe-area 上余白、display 高さは小画面で自動縮小