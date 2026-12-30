# ttf2woff2

TTF/OTF を WOFF2 に変換する Windows 用ドラッグ＆ドロップアプリ。

## 使い方

`.ttf` / `.otf` ファイルを `ttf2woff2.exe` のアイコンにドラッグ＆ドロップするだけ。
複数ファイルの同時ドロップに対応。出力は元ファイルと同じフォルダに同名 `.woff2`。
既存の `.woff2` がある場合は上書きせず `名前 (1).woff2` のように連番を付ける。
引数なしで起動すると使い方を表示する。TTC は未対応。

## 実装

Rust 製。変換には純 Rust クレート
[ttf2woff2](https://github.com/0x6b/ttf2woff2) 0.14.1 (MIT OR Apache-2.0) を使用。
TrueType (glyf) と CFF-flavored OpenType (OTTO) の両方に対応し、
WOFF2 仕様の glyf/loca 変換と Brotli 圧縮を行う。

ビルド (Windows 向けクロスコンパイル):

```sh
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --release --target x86_64-pc-windows-gnu
```

## ライセンス
GPL-3.0-only (LICENSE参照)。依存クレート ttf2woff2 は MIT OR Apache-2.0。
